use thiserror::Error;

#[derive(Error, Debug)]
pub enum RegistryError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("AAS not found: {0}")]
    NotFound(String),
    
    #[error("AAS already exists: {0}")]
    AlreadyExists(String),
    
    #[error("Invalid data: {0}")]
    InvalidData(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

