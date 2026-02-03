use aas_core::{AssetAdministrationShell, Submodel};
use crate::error::{OpcuaServerError, Result};

#[derive(Debug, Clone)]
pub struct OpcuaNodeInfo {
    pub node_id: String,
    pub name: String,
    pub value: String,
}

pub struct AasToOpcuaMapper;

impl AasToOpcuaMapper {
    pub fn new() -> Self {
        Self
    }

    pub fn aas_to_opcua_nodes(&self, aas: &AssetAdministrationShell) -> Result<Vec<OpcuaNodeInfo>> {
        let mut nodes = Vec::new();

        // AAS 기본 정보 노드
        let aas_node = OpcuaNodeInfo {
            node_id: format!("AAS_{}", aas.identifiable.identification.id),
            name: aas.identifiable.referable.id_short.as_deref().unwrap_or("AAS").to_string(),
            value: aas.identifiable.identification.id.clone(),
        };
        nodes.push(aas_node);

        Ok(nodes)
    }

}