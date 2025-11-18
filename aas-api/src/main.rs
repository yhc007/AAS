mod handlers;
mod state;
mod error;

use actix_web::{web, App, HttpServer, middleware::Logger};
use std::sync::Arc;
use aas_registry::{AasRegistry, SqliteAasStorage};
use aas_server::{AasServer, InMemoryAasRepository};
use state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    // 데이터베이스 초기화
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:aas_registry.db".to_string());
    
    let storage = SqliteAasStorage::new(&database_url)
        .await
        .expect("Failed to initialize database");
    
    let registry = AasRegistry::new(storage);
    let repository = InMemoryAasRepository::new();
    let server = AasServer::new(repository, registry);
    
    let app_state = Arc::new(AppState { server });
    
    log::info!("Starting AAS API server on http://0.0.0.0:8080");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(app_state.clone()))
            .wrap(Logger::default())
            .service(
                web::scope("/registry")
                    .route("/aas", web::get().to(handlers::list_aas))
                    .route("/aas", web::post().to(handlers::register_aas))
                    .route("/aas/{aas_id}", web::get().to(handlers::get_aas_descriptor))
                    .route("/aas/{aas_id}", web::put().to(handlers::update_aas_descriptor))
                    .route("/aas/{aas_id}", web::delete().to(handlers::unregister_aas))
                    .route("/aas/search", web::get().to(handlers::search_aas)),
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
                    ),
            )
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
