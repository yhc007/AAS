use thiserror::Error;

#[derive(Error, Debug)]
pub enum OpcuaError {
    #[error("OPC UA error: {0}")]
    Opcua(String),
    
    #[error("Connection error: {0}")]
    Connection(String),
    
    #[error("Node not found: {0}")]
    NodeNotFound(String),
    
    #[error("Mapping error: {0}")]
    Mapping(String),
    
    #[error("Server error: {0}")]
    Server(#[from] aas_server::ServerError),
}

