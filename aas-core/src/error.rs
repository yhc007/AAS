use thiserror::Error;

#[derive(Error, Debug)]
pub enum AasError {
    #[error("Invalid identifier: {0}")]
    InvalidIdentifier(String),
    
    #[error("Invalid reference: {0}")]
    InvalidReference(String),
    
    #[error("Missing required field: {0}")]
    MissingField(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

