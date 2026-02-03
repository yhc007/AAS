use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error("AAS not found: {0}")]
    NotFound(String),
    
    #[error("Submodel not found: {0}")]
    SubmodelNotFound(String),
    
    #[error("SubmodelElement not found: {0}")]
    SubmodelElementNotFound(String),
    
    #[error("Invalid data: {0}")]
    InvalidData(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Registry error: {0}")]
    Registry(#[from] aas_registry::RegistryError),
    
    #[error("Storage error: {0}")]
    Storage(String),
}

