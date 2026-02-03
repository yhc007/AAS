use aas_server::AasServer;
use aas_registry::PostgresAasStorage;
use aas_opcua::OpcuaConnector;
use aas_opcua_server::AasOpcuaServer;
use aas_umati::{PostgresUmatiConnector, FocasAasStorage};
use std::sync::Arc;
use tokio::sync::RwLock;

pub type AasServerType = AasServer<aas_server::InMemoryAasRepository, PostgresAasStorage>;

pub struct AppState {
    pub server: Arc<AasServerType>,
    pub opcua_connector: Arc<RwLock<OpcuaConnector>>,
    pub opcua_server: Arc<RwLock<AasOpcuaServer>>,
    pub umati_connector: Option<Arc<PostgresUmatiConnector>>,
    pub focas_storage: Option<Arc<FocasAasStorage>>,
}

