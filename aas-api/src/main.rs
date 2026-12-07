mod handlers;
mod state;
mod error;

use actix_web::{web, App, HttpServer, middleware::Logger};
use std::sync::Arc;
use aas_registry::{AasRegistry, PostgresAasStorage};
use aas_server::{AasServer, InMemoryAasRepository};
use aas_opcua::OpcuaConnector;
use aas_opcua_server::AasOpcuaServer;
use aas_umati::{PostgresUmatiConnector, FocasAasStorage};
use aas_core::config::AppConfig;
use state::{AppState, AasServerType};
use tokio::sync::RwLock;

// 컴파일 타임에 생성된 설정 포함
include!(concat!(env!("OUT_DIR"), "/config.rs"));

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 컴파일 타임에 생성된 설정 사용
    let mut config = (*COMPILED_CONFIG).clone();
    println!("✓ Configuration loaded from build-time .env");

    // 런타임 환경 변수로 오버라이드 (선택적)
    if let Ok(database_url) = std::env::var("DATABASE_URL") {
        config.database.url = database_url;
        println!("✓ Runtime DATABASE_URL override applied");
    }

    // 로그 레벨 설정
    env_logger::init_from_env(env_logger::Env::new().default_filter_or(&config.server.log_level));

    // 데이터베이스 초기화
    let database_url = config.database.url.clone();

    let storage = PostgresAasStorage::new(&database_url)
        .await
        .expect("Failed to initialize database");
    
    let registry = AasRegistry::new(storage);
    let repository = InMemoryAasRepository::new();
    let server = Arc::new(AasServer::new(repository, registry));

    // OPC UA Connector 초기화
    let opcua_connector = Arc::new(RwLock::new(OpcuaConnector::new()));

    // OPC UA Server 초기화
    let mut opcua_server = AasOpcuaServer::new(server.clone());
    opcua_server.initialize().await
        .expect("Failed to initialize OPC UA server");
    let opcua_server = Arc::new(RwLock::new(opcua_server));

    // umati Connector 초기화 (선택적)
    let umati_connector = if config.umati.enabled {
        if let Some(ref url) = config.umati.database_url {
            match PostgresUmatiConnector::new(url).await {
                Ok(connector) => {
                    if let Err(e) = connector.init_schema().await {
                        log::warn!("Failed to initialize umati schema: {}", e);
                    }
                    log::info!("umati connector initialized");
                    Some(Arc::new(connector))
                }
                Err(e) => {
                    log::warn!("Failed to connect to umati database: {}", e);
                    None
                }
            }
        } else {
            None
        }
    } else {
        None
    };

    // focas_db Storage 초기화 (선택적)
    let focas_storage = if config.focas.enabled {
        if let Some(ref url) = config.focas.database_url {
            match FocasAasStorage::new(url).await {
                Ok(storage) => {
                    if let Err(e) = storage.init_schema().await {
                        log::warn!("Failed to initialize focas_db schema: {}", e);
                    }
                    log::info!("focas_db storage initialized");
                    Some(Arc::new(storage))
                }
                Err(e) => {
                    log::warn!("Failed to connect to focas_db: {}", e);
                    None
                }
            }
        } else {
            None
        }
    } else {
        None
    };

    // OPC UA 서버 시작
    {
        let opcua_server_clone = opcua_server.clone();
        let mut opcua_server_guard = opcua_server_clone.write().await;
        if let Err(e) = opcua_server_guard.start().await {
            log::error!("Failed to start OPC UA server: {}", e);
        } else {
            log::info!("OPC UA server started on opc.tcp://localhost:4840/");
        }
    }

    let app_state = Arc::new(AppState {
        server,
        opcua_connector,
        opcua_server,
        umati_connector,
        focas_storage,
    });

    log::info!("Starting AAS API server on http://{}:{}", config.server.host, config.server.port);
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(app_state.clone()))
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    .route("/dashboard", web::get().to(handlers::get_dashboard))
                    .route("/aas", web::get().to(handlers::list_aas))
                    .route("/aas", web::post().to(handlers::register_aas))
                    .route("/aas/search", web::get().to(handlers::search_aas))
                    .route("/aas/{aas_id}", web::get().to(handlers::get_aas))
                    .route("/aas/{aas_id}", web::put().to(handlers::update_aas_descriptor))
                    .route("/aas/{aas_id}", web::delete().to(handlers::unregister_aas))
                    .route("/aas/{aas_id}/aasx", web::get().to(handlers::export_aas_aasx))
                    .route("/aas/{aas_id}/submodels", web::get().to(handlers::list_submodels))
                    .route("/aas/{aas_id}/submodels", web::post().to(handlers::create_submodel))
                    .route(
                        "/aas/{aas_id}/submodels/{submodel_id}",
                        web::get().to(handlers::get_submodel),
                    )
                    .route(
                        "/aas/{aas_id}/submodels/{submodel_id}",
                        web::put().to(handlers::update_submodel),
                    )
            )
            .service(
                web::scope("/shells")
                    .route("/{aas_id}", web::get().to(handlers::get_shell))
                    .route("/{aas_id}", web::put().to(handlers::update_shell))
                    .route("/{aas_id}", web::delete().to(handlers::delete_shell))
                    .route("/{aas_id}/submodels", web::get().to(handlers::list_submodels))
                    .route("/{aas_id}/submodels", web::post().to(handlers::create_submodel))
                    .route(
                        "/{aas_id}/submodels/{submodel_id}",
                        web::get().to(handlers::get_submodel),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}",
                        web::put().to(handlers::update_submodel),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}",
                        web::delete().to(handlers::delete_submodel),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}/submodel-elements",
                        web::get().to(handlers::list_submodel_elements),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}/submodel-elements",
                        web::post().to(handlers::create_submodel_element),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}",
                        web::get().to(handlers::get_submodel_element),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}",
                        web::put().to(handlers::update_submodel_element),
                    )
                    .route(
                        "/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}",
                        web::delete().to(handlers::delete_submodel_element),
                    ),
            )
            .service(
                web::scope("/opcua")
                    .route("/connect", web::post().to(handlers::opcua_connect))
                    .route("/mappings", web::get().to(handlers::list_opcua_mappings))
                    .route("/mappings", web::post().to(handlers::create_opcua_mapping))
                    .route(
                        "/mappings/{mapping_id}",
                        web::delete().to(handlers::delete_opcua_mapping),
                    )
                    .service(
                        web::scope("/server")
                            .route("/status", web::get().to(handlers::get_opcua_server_status))
                            .route("/start", web::post().to(handlers::start_opcua_server))
                            .route("/stop", web::post().to(handlers::stop_opcua_server))
                            .route("/expose/{aas_id}", web::post().to(handlers::expose_aas_to_opcua))
                            .route("/expose/{aas_id}", web::delete().to(handlers::unexpose_aas_from_opcua))
                            .route("/exposed", web::get().to(handlers::list_exposed_aas))
                            .route("/sync/{aas_id}", web::post().to(handlers::sync_aas_to_opcua)),
                    ),
            )
            .service(
                web::scope("/umati")
                    .route("/machines", web::get().to(handlers::list_umati_machines))
                    .route("/machines/{machine_id}", web::get().to(handlers::get_umati_machine))
                    .route("/sync", web::post().to(handlers::sync_umati_to_focas)),
            )
            .service(
                web::scope("/focas")
                    .route("/aas", web::get().to(handlers::list_focas_aas))
                    .route("/aas/{aas_id}", web::get().to(handlers::get_focas_aas))
                    .route("/aas/{aas_id}/aasx", web::get().to(handlers::export_focas_aas_aasx))
                    .route("/aas/{aas_id}/submodels", web::get().to(handlers::list_focas_submodels)),
            )
            .service(actix_files::Files::new("/", "static/").index_file("index.html"))
    })
    .bind(format!("{}:{}", config.server.host, config.server.port))?
    .run()
    .await
}
