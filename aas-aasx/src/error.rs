use thiserror::Error;

#[derive(Error, Debug)]
pub enum AasxError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    
    #[error("XML error: {0}")]
    Xml(String),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("AAS error: {0}")]
    Aas(String),
    
    #[error("Invalid AASX file: {0}")]
    InvalidFile(String),
}

