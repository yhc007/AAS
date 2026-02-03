use aas_core::{SubmodelElement, Property, Referable, ValueType};
use serde::{Deserialize, Serialize};
use crate::error::OpcuaError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpcuaMapping {
    pub id: String,
    pub aas_id: String,
    pub submodel_id: String,
    pub opcua_node_id: String,
    pub submodel_element_id_short: String,
    pub enabled: bool,
}

pub struct OpcuaToAasMapper;

impl OpcuaToAasMapper {
    pub fn node_to_property(
        _node_id: &str,
        node_name: &str,
        value: Option<opcua::types::Variant>,
        value_type: Option<&str>,
    ) -> Result<SubmodelElement, OpcuaError> {
        let id_short = node_name.to_string();
        
        // Variant에서 값 추출
        let (value_str, val_type) = if let Some(variant) = value {
            Self::variant_to_value(&variant, value_type)?
        } else {
            (None, ValueType::String)
        };
        
        let property = Property {
            referable: Referable {
                id_short: Some(id_short),
                category: None,
                description: None,
                display_name: None,
                model_type: Some("Property".to_string()),
            },
            semantics: None,
            value_type: val_type,
            value: value_str,
            value_id: None,
        };
        
        Ok(SubmodelElement::Property(property))
    }
    
    fn variant_to_value(
        variant: &opcua::types::Variant,
        _hint_type: Option<&str>,
    ) -> Result<(Option<String>, ValueType), OpcuaError> {
        use opcua::types::*;
        
        match variant {
            Variant::Boolean(v) => Ok((Some(v.to_string()), ValueType::Boolean)),
            Variant::Byte(v) => Ok((Some(v.to_string()), ValueType::Byte)),
            Variant::SByte(v) => Ok((Some(v.to_string()), ValueType::Byte)),
            Variant::Int16(v) => Ok((Some(v.to_string()), ValueType::Short)),
            Variant::UInt16(v) => Ok((Some(v.to_string()), ValueType::UnsignedShort)),
            Variant::Int32(v) => Ok((Some(v.to_string()), ValueType::Integer)),
            Variant::UInt32(v) => Ok((Some(v.to_string()), ValueType::UnsignedInteger)),
            Variant::Int64(v) => Ok((Some(v.to_string()), ValueType::Long)),
            Variant::UInt64(v) => Ok((Some(v.to_string()), ValueType::UnsignedLong)),
            Variant::Float(v) => Ok((Some(v.to_string()), ValueType::Float)),
            Variant::Double(v) => Ok((Some(v.to_string()), ValueType::Double)),
            Variant::String(v) => Ok((Some(v.to_string()), ValueType::String)),
            Variant::DateTime(v) => {
                // DateTime을 문자열로 변환
                Ok((
                    Some(format!("{:?}", v)),
                    ValueType::DateTime,
                ))
            }
            Variant::Guid(v) => Ok((Some(format!("{:?}", v)), ValueType::String)),
            Variant::ByteString(v) => {
                // Base64 인코딩
                use base64::{Engine as _, engine::general_purpose};
                Ok((
                    Some(general_purpose::STANDARD.encode(v)),
                    ValueType::Base64Binary,
                ))
            }
            Variant::XmlElement(v) => Ok((Some(v.to_string()), ValueType::String)),
            Variant::NodeId(v) => Ok((Some(format!("{}", v)), ValueType::String)),
            Variant::ExpandedNodeId(v) => Ok((Some(format!("{}", v)), ValueType::String)),
            Variant::StatusCode(v) => Ok((Some(format!("{:?}", v)), ValueType::String)),
            Variant::QualifiedName(v) => Ok((Some(format!("{}:{}", v.namespace_index, v.name.to_string())), ValueType::String)),
            Variant::LocalizedText(v) => Ok((Some(v.text.to_string()), ValueType::String)),
            Variant::ExtensionObject(_) => {
                Ok((Some("ExtensionObject".to_string()), ValueType::String))
            }
            Variant::DataValue(_) => Ok((Some("DataValue".to_string()), ValueType::String)),
            Variant::Variant(_) => Ok((Some("Variant".to_string()), ValueType::String)),
            Variant::DiagnosticInfo(_) => {
                Ok((Some("DiagnosticInfo".to_string()), ValueType::String))
            }
            Variant::Empty => Ok((None, ValueType::String)),
            _ => Ok((Some("Unknown".to_string()), ValueType::String)),
        }
    }
    
    pub fn map_node_to_submodel(
        node_id: &str,
        node_name: &str,
        value: Option<opcua::types::Variant>,
    ) -> Result<SubmodelElement, OpcuaError> {
        Self::node_to_property(node_id, node_name, value, None)
    }
}


