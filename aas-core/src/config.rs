use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub log_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UmatiConfig {
    pub database_url: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocasConfig {
    pub database_url: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpcuaConfig {
    pub enabled: bool,
    pub server_port: u16,
    pub server_endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub umati: UmatiConfig,
    pub focas: FocasConfig,
    pub opcua: OpcuaConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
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
        }
    }
}

impl AppConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();

        // Database configuration
        if let Ok(url) = std::env::var("DATABASE_URL") {
            config.database.url = url;
        }

        // Server configuration
        config.server.log_level = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());

        // Umati configuration
        if let Ok(url) = std::env::var("UMATI_DATABASE_URL") {
            config.umati.database_url = Some(url);
            config.umati.enabled = true;
        }

        // Focas configuration
        if let Ok(url) = std::env::var("FOCAS_DATABASE_URL") {
            config.focas.database_url = Some(url);
            config.focas.enabled = true;
        }

        config
    }
}