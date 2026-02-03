use actix_web::{HttpResponse, ResponseError};
use aas_server::ServerError;
use aas_registry::RegistryError;
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Server error: {0}")]
    Server(#[from] ServerError),
    
    #[error("Registry error: {0}")]
    Registry(#[from] RegistryError),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Internal error: {0}")]
    InternalError(String),

    #[error("Not found: {0}")]
    NotFound(String),
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        let (status, error_message) = match self {
            ApiError::Server(ServerError::NotFound(id)) => {
                (actix_web::http::StatusCode::NOT_FOUND, format!("Not found: {}", id))
            }
            ApiError::Registry(RegistryError::NotFound(id)) => {
                (actix_web::http::StatusCode::NOT_FOUND, format!("Not found: {}", id))
            }
            ApiError::Server(ServerError::SubmodelNotFound(id)) => {
                (actix_web::http::StatusCode::NOT_FOUND, format!("Submodel not found: {}", id))
            }
            ApiError::Server(ServerError::SubmodelElementNotFound(id)) => {
                (actix_web::http::StatusCode::NOT_FOUND, format!("Element not found: {}", id))
            }
            ApiError::Registry(RegistryError::AlreadyExists(id)) => {
                (actix_web::http::StatusCode::CONFLICT, format!("Already exists: {}", id))
            }
            ApiError::InvalidRequest(msg) => {
                (actix_web::http::StatusCode::BAD_REQUEST, msg.clone())
            }
            ApiError::InternalError(msg) => {
                (actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, msg.clone())
            }
            ApiError::NotFound(msg) => {
                (actix_web::http::StatusCode::NOT_FOUND, msg.clone())
            }
            _ => (
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                self.to_string(),
            ),
        };
        
        HttpResponse::build(status).json(json!({
            "error": error_message
        }))
    }
}

