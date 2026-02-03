use thiserror::Error;

#[derive(Error, Debug)]
pub enum OpcuaServerError {
    #[error("OPC UA server error: {0}")]
    Opcua(String),

    #[error("AAS server error: {0}")]
    AasServer(#[from] aas_server::ServerError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Node not found: {0}")]
    NodeNotFound(String),

    #[error("Mapping error: {0}")]
    Mapping(String),

    #[error("Server not running")]
    ServerNotRunning,

    #[error("AAS not exposed: {0}")]
    AasNotExposed(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, OpcuaServerError>;