use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IdentifierType {
    IRI,
    IRIE,
    Custom,
    IdShort,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModelingKind {
    Template,
    Instance,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AssetKind {
    Type,
    Instance,
    NotApplicable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ValueType {
    String,
    Boolean,
    Integer,
    Double,
    Float,
    Date,
    DateTime,
    Duration,
    Long,
    Short,
    Byte,
    UnsignedInteger,
    UnsignedLong,
    UnsignedShort,
    UnsignedByte,
    PositiveInteger,
    NonNegativeInteger,
    NegativeInteger,
    NonPositiveInteger,
    Decimal,
    AnyUri,
    Base64Binary,
    HexBinary,
    NotApplicable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identifier {
    pub id: String,
    pub id_type: IdentifierType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reference {
    #[serde(rename = "type")]
    pub ref_type: String,
    pub keys: Vec<Key>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key {
    #[serde(rename = "type")]
    pub key_type: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LangString {
    pub language: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiLanguageProperty {
    pub value: Vec<LangString>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdministrativeInformation {
    pub version: Option<String>,
    pub revision: Option<String>,
    pub creator: Option<Reference>,
    pub template_id: Option<String>,
}

impl Reference {
    pub fn new(ref_type: &str, keys: Vec<Key>) -> Self {
        Self {
            ref_type: ref_type.to_string(),
            keys,
        }
    }
    
    pub fn submodel_reference(submodel_id: &str) -> Self {
        Self::new(
            "ModelReference",
            vec![Key {
                key_type: "Submodel".to_string(),
                value: submodel_id.to_string(),
            }],
        )
    }
    
    pub fn asset_reference(asset_id: &str) -> Self {
        Self::new(
            "ModelReference",
            vec![Key {
                key_type: "Asset".to_string(),
                value: asset_id.to_string(),
            }],
        )
    }
}

