use opcua::client::prelude::*;
use aas_core::{Submodel, SubmodelElement, Identifier, IdentifierType};
use aas_server::AasServer;
use crate::mapper::{OpcuaToAasMapper, OpcuaMapping};
use crate::error::OpcuaError;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;

pub struct OpcuaConnector {
    client: Arc<RwLock<Option<Client>>>,
    mappings: Arc<RwLock<HashMap<String, OpcuaMapping>>>,
}

impl OpcuaConnector {
    pub fn new() -> Self {
        Self {
            client: Arc::new(RwLock::new(None)),
            mappings: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn connect(&self, endpoint_url: &str) -> Result<(), OpcuaError> {
        let mut client_config = ClientConfig::default();
        client_config.application_name = "AAS OPC UA Connector".to_string();
        client_config.application_uri = "urn:AAS:OPCUA:Connector".to_string();
        
        let client = Client::new(client_config);
        
        // 연결
        let session = client.connect_to_endpoint(
            (endpoint_url, SecurityPolicy::None.to_str(), MessageSecurityMode::None, UserTokenPolicy::anonymous()),
        ).await
        .map_err(|e| OpcuaError::Connection(format!("Failed to connect: {:?}", e)))?;
        
        let mut client_guard = self.client.write().await;
        *client_guard = Some(client);
        
        Ok(())
    }
    
    pub async fn disconnect(&self) -> Result<(), OpcuaError> {
        let mut client_guard = self.client.write().await;
        if let Some(client) = client_guard.take() {
            // 연결 종료는 클라이언트 drop 시 자동으로 처리됨
        }
        Ok(())
    }
    
    pub async fn read_node(
        &self,
        node_id: &str,
    ) -> Result<(String, Option<opcua::types::Variant>), OpcuaError> {
        let client_guard = self.client.read().await;
        let client = client_guard.as_ref()
            .ok_or_else(|| OpcuaError::Connection("Not connected".to_string()))?;
        
        let session = client.session().await
            .ok_or_else(|| OpcuaError::Connection("Session not available".to_string()))?;
        
        let node_id = opcua::types::NodeId::from_str(node_id)
            .map_err(|e| OpcuaError::Opcua(format!("Invalid node ID: {:?}", e)))?;
        
        // 노드 읽기
        let data_value = session.read_value(AttributeId::Value, &node_id)
            .map_err(|e| OpcuaError::Opcua(format!("Failed to read node: {:?}", e)))?;
        
        let display_name = session.read_value(AttributeId::DisplayName, &node_id)
            .and_then(|dv| {
                if let opcua::types::Variant::LocalizedText(lt) = dv.value {
                    Ok(lt.text)
                } else {
                    Err(opcua::sync::RpcError::from(opcua::types::StatusCode::BadAttributeIdInvalid))
                }
            })
            .unwrap_or_else(|_| node_id.to_string());
        
        let value = if data_value.value == opcua::types::Variant::Null {
            None
        } else {
            Some(data_value.value)
        };
        
        Ok((display_name, value))
    }
    
    pub async fn browse_node(&self, node_id: &str) -> Result<Vec<String>, OpcuaError> {
        let client_guard = self.client.read().await;
        let client = client_guard.as_ref()
            .ok_or_else(|| OpcuaError::Connection("Not connected".to_string()))?;
        
        let session = client.session().await
            .ok_or_else(|| OpcuaError::Connection("Session not available".to_string()))?;
        
        let node_id = opcua::types::NodeId::from_str(node_id)
            .map_err(|e| OpcuaError::Opcua(format!("Invalid node ID: {:?}", e)))?;
        
        // 노드 브라우징
        let browse_result = session.browse(Some(&node_id), BrowseDirection::Forward, None, None)
            .map_err(|e| OpcuaError::Opcua(format!("Failed to browse: {:?}", e)))?;
        
        let mut node_ids = Vec::new();
        for reference in browse_result.references {
            node_ids.push(reference.node_id.node_id.to_string());
        }
        
        Ok(node_ids)
    }
    
    pub async fn create_mapping(
        &self,
        mapping: OpcuaMapping,
    ) -> Result<(), OpcuaError> {
        let mut mappings_guard = self.mappings.write().await;
        mappings_guard.insert(mapping.id.clone(), mapping);
        Ok(())
    }
    
    pub async fn delete_mapping(&self, mapping_id: &str) -> Result<(), OpcuaError> {
        let mut mappings_guard = self.mappings.write().await;
        mappings_guard.remove(mapping_id)
            .ok_or_else(|| OpcuaError::Mapping(format!("Mapping not found: {}", mapping_id)))?;
        Ok(())
    }
    
    pub async fn list_mappings(&self) -> Result<Vec<OpcuaMapping>, OpcuaError> {
        let mappings_guard = self.mappings.read().await;
        Ok(mappings_guard.values().cloned().collect())
    }
    
    pub async fn sync_node_to_submodel<S: aas_registry::AasStorage>(
        &self,
        server: &AasServer<aas_server::InMemoryAasRepository, S>,
        mapping: &OpcuaMapping,
    ) -> Result<(), OpcuaError> {
        // OPC UA 노드 읽기
        let (node_name, value) = self.read_node(&mapping.opcua_node_id).await?;
        
        // AAS SubmodelElement로 변환
        let element = OpcuaToAasMapper::map_node_to_submodel(
            &mapping.opcua_node_id,
            &node_name,
            value,
        )?;
        
        // SubmodelElement 업데이트 또는 생성
        match server
            .get_submodel_element(
                &mapping.aas_id,
                &mapping.submodel_id,
                &mapping.submodel_element_id_short,
            )
            .await
        {
            Ok(_) => {
                // 기존 요소 업데이트
                server
                    .update_submodel_element(
                        &mapping.aas_id,
                        &mapping.submodel_id,
                        &mapping.submodel_element_id_short,
                        element,
                    )
                    .await
                    .map_err(OpcuaError::Server)?;
            }
            Err(aas_server::ServerError::SubmodelElementNotFound(_)) => {
                // 새 요소 생성
                server
                    .create_submodel_element(
                        &mapping.aas_id,
                        &mapping.submodel_id,
                        element,
                    )
                    .await
                    .map_err(OpcuaError::Server)?;
            }
            Err(e) => return Err(OpcuaError::Server(e)),
        }
        
        Ok(())
    }
    
    pub async fn sync_all_mappings<S: aas_registry::AasStorage>(
        &self,
        server: &AasServer<aas_server::InMemoryAasRepository, S>,
    ) -> Result<(), OpcuaError> {
        let mappings_guard = self.mappings.read().await;
        for mapping in mappings_guard.values() {
            if mapping.enabled {
                if let Err(e) = self.sync_node_to_submodel(server, mapping).await {
                    log::error!("Failed to sync mapping {}: {}", mapping.id, e);
                }
            }
        }
        Ok(())
    }
}

impl Default for OpcuaConnector {
    fn default() -> Self {
        Self::new()
    }
}

