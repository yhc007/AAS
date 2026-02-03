use opcua::client::prelude::*;
use aas_server::AasServer;
use crate::mapper::{OpcuaToAasMapper, OpcuaMapping};
use crate::error::OpcuaError;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use std::str::FromStr;

type SessionType = Arc<opcua::sync::RwLock<Session>>;

pub struct OpcuaConnector {
    client: Arc<RwLock<Option<Client>>>,
    session: Arc<RwLock<Option<SessionType>>>,
    mappings: Arc<RwLock<HashMap<String, OpcuaMapping>>>,
}

impl OpcuaConnector {
    pub fn new() -> Self {
        Self {
            client: Arc::new(RwLock::new(None)),
            session: Arc::new(RwLock::new(None)),
            mappings: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn connect(&self, endpoint_url: &str) -> Result<(), OpcuaError> {
        let mut client_config = ClientConfig::default();
        client_config.application_name = "AAS OPC UA Connector".to_string();
        client_config.application_uri = "urn:AAS:OPCUA:Connector".to_string();

        let mut client = Client::new(client_config);

        // 특정 엔드포인트 URL로 직접 연결 시도
        // opc.tcp://hostname:port 형식의 URL 파싱
        let endpoint: opcua::types::EndpointDescription = (
            endpoint_url,
            "http://opcfoundation.org/UA/SecurityPolicy#None",
            opcua::types::MessageSecurityMode::None,
        ).into();

        // 세션 생성 및 직접 연결
        let session = client.connect_to_endpoint(
                endpoint,
                IdentityToken::Anonymous,
            )
            .map_err(|e| OpcuaError::Connection(format!("Failed to connect to {}: {:?}", endpoint_url, e)))?;

        let mut client_guard = self.client.write().await;
        *client_guard = Some(client);

        let mut session_guard = self.session.write().await;
        *session_guard = Some(session);

        log::info!("Successfully connected to OPC UA server: {}", endpoint_url);
        Ok(())
    }
    
    pub async fn disconnect(&self) -> Result<(), OpcuaError> {
        let mut session_guard = self.session.write().await;
        session_guard.take();
        
        let mut client_guard = self.client.write().await;
        client_guard.take();
        
        Ok(())
    }
    
    pub async fn read_node(
        &self,
        node_id: &str,
    ) -> Result<(String, Option<opcua::types::Variant>), OpcuaError> {
        let session_guard = self.session.read().await;
        let session = session_guard.as_ref()
            .ok_or_else(|| OpcuaError::Connection("Not connected".to_string()))?;
        
        let node_id = NodeId::from_str(node_id)
            .map_err(|e| OpcuaError::Opcua(format!("Invalid node ID: {:?}", e)))?;
        
        // 노드 읽기 - AttributeService trait의 read 메서드 사용
        let session_guard = session.read();
        
        // Value 속성 읽기
        let read_value_id = opcua::types::ReadValueId {
            node_id: node_id.clone(),
            attribute_id: opcua::types::AttributeId::Value as u32,
            index_range: opcua::types::UAString::null(),
            data_encoding: opcua::types::QualifiedName::null(),
        };
        
        let data_values = (*session_guard).read(
            &[read_value_id],
            opcua::types::TimestampsToReturn::Both,
            0.0,
        )
        .map_err(|e| OpcuaError::Opcua(format!("Failed to read node: {:?}", e)))?;
        
        let data_value = data_values.get(0)
            .ok_or_else(|| OpcuaError::Opcua("No data value returned".to_string()))?;
        
        // DisplayName 속성 읽기
        let read_display_name_id = opcua::types::ReadValueId {
            node_id: node_id.clone(),
            attribute_id: opcua::types::AttributeId::DisplayName as u32,
            index_range: opcua::types::UAString::null(),
            data_encoding: opcua::types::QualifiedName::null(),
        };
        
        let display_name_values = (*session_guard).read(
            &[read_display_name_id],
            opcua::types::TimestampsToReturn::Both,
            0.0,
        )
        .ok();
        
        let display_name = display_name_values
            .and_then(|values| values.get(0).cloned())
            .and_then(|dv| {
                dv.value.and_then(|v| {
                    if let opcua::types::Variant::LocalizedText(lt) = v {
                        Some(lt.text.to_string())
                    } else {
                        None
                    }
                })
            })
            .unwrap_or_else(|| format!("{}", node_id));
        
        // Variant가 null인지 확인 (opcua 0.12에서는 Option<Variant>로 반환됨)
        let value = data_value.value.clone();
        
        Ok((display_name, value))
    }
    
    pub async fn browse_node(&self, node_id: &str) -> Result<Vec<String>, OpcuaError> {
        let session_guard = self.session.read().await;
        let session = session_guard.as_ref()
            .ok_or_else(|| OpcuaError::Connection("Not connected".to_string()))?;
        
        let node_id = NodeId::from_str(node_id)
            .map_err(|e| OpcuaError::Opcua(format!("Invalid node ID: {:?}", e)))?;
        
        // 노드 브라우징 - BrowseDescription 배열을 만들어야 합니다
        let browse_description = opcua::types::BrowseDescription {
            node_id: node_id.clone(),
            browse_direction: opcua::types::BrowseDirection::Forward,
            reference_type_id: opcua::types::NodeId::null(),
            include_subtypes: true,
            node_class_mask: 0,
            result_mask: 0,
        };
        
        let browse_descriptions = vec![browse_description];
        let session_guard = session.read();
        let browse_results = (*session_guard).browse(&browse_descriptions)
            .map_err(|e| OpcuaError::Opcua(format!("Failed to browse: {:?}", e)))?;
        
        let mut node_ids = Vec::new();
        if let Some(results) = browse_results {
            for result in results {
                if let Some(references) = result.references {
                    for reference in references {
                        node_ids.push(format!("{}", reference.node_id));
                    }
                }
            }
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

