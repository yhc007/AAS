use aas_server::AasServer;
use aas_registry::{AasRegistry, SqliteAasStorage};

pub type AasServerType = AasServer<aas_server::InMemoryAasRepository, SqliteAasStorage>;

pub struct AppState {
    pub server: AasServerType,
}

