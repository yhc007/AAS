use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use aas_core::AssetAdministrationShell;
use aas_server::AasServer;
use crate::mapper::{AasToOpcuaMapper, OpcuaNodeInfo};
use crate::error::{OpcuaServerError, Result};

#[derive(Clone)]
pub struct ExposedAas {
    pub aas_id: String,
    pub node_id: String,
    pub last_sync: std::time::Instant,
}

pub struct AasOpcuaServer {
    aas_server: Arc<AasServer<aas_server::InMemoryAasRepository, aas_registry::PostgresAasStorage>>,
    mapper: AasToOpcuaMapper,
    exposed_aas: Arc<RwLock<HashMap<String, ExposedAas>>>,
    running: Arc<RwLock<bool>>,
}

impl AasOpcuaServer {
    pub fn new(aas_server: Arc<AasServer<aas_server::InMemoryAasRepository, aas_registry::PostgresAasStorage>>) -> Self {
        let mapper = AasToOpcuaMapper::new();

        Self {
            aas_server,
            mapper,
            exposed_aas: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(false)),
        }
    }

    pub async fn initialize(&mut self) -> Result<()> {
        log::info!("AAS OPC UA Server initialized (simulated)");
        Ok(())
    }

    pub async fn start(&mut self) -> Result<()> {
        *self.running.write().await = true;
        log::info!("AAS OPC UA Server started (simulated) on opc.tcp://localhost:4840/");

        // 실시간 동기화 태스크 시작
        self.start_sync_task().await;

        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        *self.running.write().await = false;
        self.exposed_aas.write().await.clear();
        log::info!("AAS OPC UA Server stopped");
        Ok(())
    }

    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }

    pub async fn expose_aas(&mut self, aas_id: &str) -> Result<()> {
        // AAS 데이터 가져오기
        let aas = self.aas_server.get_aas(aas_id).await
            .map_err(OpcuaServerError::AasServer)?;

        // AAS를 OPC UA 노드로 변환 (시뮬레이션)
        let opcua_nodes = self.mapper.aas_to_opcua_nodes(&aas)?;

        // 첫 번째 노드를 루트로 사용
        let root_node = opcua_nodes.first()
            .ok_or(OpcuaServerError::Mapping("No root node generated".to_string()))?;

        // 노출된 AAS 기록
        let exposed_aas = ExposedAas {
            aas_id: aas_id.to_string(),
            node_id: root_node.node_id.clone(),
            last_sync: std::time::Instant::now(),
        };

        self.exposed_aas.write().await.insert(aas_id.to_string(), exposed_aas);

        log::info!("AAS {} exposed to OPC UA server (simulated)", aas_id);
        Ok(())
    }

    pub async fn unexpose_aas(&mut self, aas_id: &str) -> Result<()> {
        let was_exposed = self.exposed_aas.write().await.remove(aas_id).is_some();

        if was_exposed {
            log::info!("AAS {} unexposed from OPC UA server", aas_id);
            Ok(())
        } else {
            Err(OpcuaServerError::AasNotExposed(aas_id.to_string()))
        }
    }

    pub async fn list_exposed_aas(&self) -> Vec<String> {
        self.exposed_aas.read().await.keys().cloned().collect()
    }

    pub async fn get_exposed_aas_info(&self, aas_id: &str) -> Option<ExposedAas> {
        self.exposed_aas.read().await.get(aas_id).cloned()
    }

    pub async fn sync_aas(&mut self, aas_id: &str) -> Result<()> {
        let exposed_aas = self.exposed_aas.read().await;
        let aas_info = exposed_aas.get(aas_id)
            .ok_or(OpcuaServerError::AasNotExposed(aas_id.to_string()))?;

        // 최신 AAS 데이터 확인 (시뮬레이션)
        let _current_aas = self.aas_server.get_aas(aas_id).await
            .map_err(OpcuaServerError::AasServer)?;

        // 마지막 동기화 시간 업데이트
        drop(exposed_aas);
        if let Some(aas_info) = self.exposed_aas.write().await.get_mut(aas_id) {
            aas_info.last_sync = std::time::Instant::now();
        }

        log::debug!("AAS {} synced with OPC UA server", aas_id);
        Ok(())
    }

    async fn start_sync_task(&self) {
        let exposed_aas = self.exposed_aas.clone();
        let running = self.running.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));

            while *running.read().await {
                interval.tick().await;

                // 노출된 모든 AAS 동기화
                let aas_ids: Vec<String> = exposed_aas.read().await.keys().cloned().collect();

                for aas_id in aas_ids {
                    log::debug!("Auto-syncing AAS: {}", aas_id);
                }
            }
        });
    }

    pub fn get_server_info(&self) -> Option<String> {
        Some("AAS OPC UA Server (simulated)".to_string())
    }
}