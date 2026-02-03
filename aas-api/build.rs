use std::env;
use std::fs;
use std::path::Path;

fn main() {
    // .env 파일 경로 확인
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let env_path = Path::new(&manifest_dir).join(".env");

    println!("cargo:rerun-if-changed=.env");

    // .env 파일에서 환경 변수 읽기
    let config = if env_path.exists() {
        println!("cargo:warning=Loading configuration from .env file");

        // .env 파일 로드 시도
        match dotenvy::dotenv() {
            Ok(_) => {
                println!("cargo:warning=.env file loaded successfully");
            }
            Err(e) => {
                println!("cargo:warning=Could not load .env file: {}", e);
            }
        }

        // 환경 변수에서 설정 생성
        generate_config_from_env()
    } else {
        println!("cargo:warning=No .env file found, using default configuration");
        generate_default_config()
    };

    // 설정 파일 생성
    let out_dir = env::var("OUT_DIR").unwrap();
    let config_path = Path::new(&out_dir).join("config.rs");

    fs::write(&config_path, config).expect("Failed to write config.rs");

    println!("cargo:warning=Configuration generated at {:?}", config_path);
}

fn generate_config_from_env() -> String {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/postgres".to_string());
    let rust_log = env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    let umati_database_url = env::var("UMATI_DATABASE_URL").ok();
    let focas_database_url = env::var("FOCAS_DATABASE_URL").ok();

    let umati_enabled = umati_database_url.is_some();
    let focas_enabled = focas_database_url.is_some();

    let umati_url_str = if let Some(url) = &umati_database_url {
        format!("Some(\"{}\".to_string())", url)
    } else {
        "None".to_string()
    };

    let focas_url_str = if let Some(url) = &focas_database_url {
        format!("Some(\"{}\".to_string())", url)
    } else {
        "None".to_string()
    };

    let server_port = env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string());
    let server_host = env::var("SERVER_HOST")
        .unwrap_or_else(|_| "0.0.0.0".to_string());

    format!(
        r#"use aas_core::config::*;
use std::sync::LazyLock;

pub static COMPILED_CONFIG: LazyLock<AppConfig> = LazyLock::new(|| AppConfig {{
    database: DatabaseConfig {{
        url: "{}".to_string(),
        max_connections: 10,
    }},
    server: ServerConfig {{
        host: "{}".to_string(),
        port: {},
        log_level: "{}".to_string(),
    }},
    umati: UmatiConfig {{
        database_url: {},
        enabled: {},
    }},
    focas: FocasConfig {{
        database_url: {},
        enabled: {},
    }},
    opcua: OpcuaConfig {{
        enabled: true,
        server_port: 4840,
        server_endpoint: "opc.tcp://localhost:4840/".to_string(),
    }},
}});"#,
        database_url,
        server_host,
        server_port,
        rust_log,
        umati_url_str,
        umati_enabled,
        focas_url_str,
        focas_enabled
    )
}

fn generate_default_config() -> String {
    r#"use aas_core::config::*;
use std::sync::LazyLock;

pub static COMPILED_CONFIG: LazyLock<AppConfig> = LazyLock::new(|| AppConfig {
    database: DatabaseConfig {
        url: "postgresql://postgres:postgres@localhost/postgres".to_string(),
        max_connections: 10,
    },
    server: ServerConfig {
        host: "0.0.0.0".to_string(),
        port: 8080,
        log_level: "info".to_string(),
    },
    umati: UmatiConfig {
        database_url: None,
        enabled: false,
    },
    focas: FocasConfig {
        database_url: None,
        enabled: false,
    },
    opcua: OpcuaConfig {
        enabled: true,
        server_port: 4840,
        server_endpoint: "opc.tcp://localhost:4840/".to_string(),
    },
});"#.to_string()
}