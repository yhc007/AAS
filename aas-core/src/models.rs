use serde::{Deserialize, Serialize};
use crate::types::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Referable {
    pub id_short: Option<String>,
    pub category: Option<String>,
    pub description: Option<Vec<LangString>>,
    pub display_name: Option<Vec<LangString>>,
    #[serde(rename = "modelType")]
    pub model_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identifiable {
    #[serde(flatten)]
    pub referable: Referable,
    pub identification: Identifier,
    pub administration: Option<AdministrativeInformation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HasKind {
    pub kind: ModelingKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HasSemantics {
    pub semantic_id: Option<Reference>,
    pub supplemental_semantic_ids: Option<Vec<Reference>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetInformation {
    pub asset_kind: AssetKind,
    pub global_asset_id: Option<String>,
    pub specific_asset_ids: Option<Vec<SpecificAssetId>>,
    pub default_thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecificAssetId {
    pub name: String,
    pub value: String,
    pub external_subject_id: Option<Reference>,
    pub semantic_id: Option<Reference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "modelType")]
pub enum SubmodelElement {
    Property(Property),
    MultiLanguageProperty(MultiLanguagePropertyElement),
    Range(RangeElement),
    Blob(BlobElement),
    File(FileElement),
    ReferenceElement(ReferenceElement),
    RelationshipElement(RelationshipElement),
    SubmodelElementCollection(SubmodelElementCollection),
    SubmodelElementList(SubmodelElementList),
    Entity(Entity),
    Event(EventElement),
    BasicEventElement(BasicEventElement),
    Operation(Operation),
    Capability(Capability),
    AnnotatedRelationshipElement(AnnotatedRelationshipElement),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub value_type: ValueType,
    pub value: Option<String>,
    pub value_id: Option<Reference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiLanguagePropertyElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub value: Option<Vec<LangString>>,
    pub value_id: Option<Reference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RangeElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub value_type: ValueType,
    pub min: Option<String>,
    pub max: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlobElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub content_type: String,
    pub value: Option<String>, // Base64 encoded
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub content_type: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub value: Option<Reference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub first: Reference,
    pub second: Reference,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmodelElementCollection {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub value: Option<Vec<SubmodelElement>>,
    pub ordered: Option<bool>,
    pub allow_duplicates: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmodelElementList {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub order_relevant: Option<bool>,
    pub semantic_id_list_element: Option<Reference>,
    pub value_type_list_element: Option<ValueType>,
    pub value: Option<Vec<SubmodelElement>>,
    pub type_value_list_element: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub statements: Option<Vec<SubmodelElement>>,
    pub entity_type: EntityType,
    pub global_asset_id: Option<String>,
    pub specific_asset_ids: Option<Vec<SpecificAssetId>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EntityType {
    CoManagedEntity,
    SelfManagedEntity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub observed: Reference,
    pub direction: Direction,
    pub state: StateOfEvent,
    pub message_topic: Option<String>,
    pub message_broker: Option<Reference>,
    pub last_update: Option<String>,
    pub min_interval: Option<String>,
    pub max_interval: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StateOfEvent {
    On,
    Off,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicEventElement {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub observed: Reference,
    pub direction: Direction,
    pub state: StateOfEvent,
    pub message_topic: Option<String>,
    pub message_broker: Option<Reference>,
    pub last_update: Option<String>,
    pub min_interval: Option<String>,
    pub max_interval: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub input_variables: Option<Vec<OperationVariable>>,
    pub output_variables: Option<Vec<OperationVariable>>,
    pub inoutput_variables: Option<Vec<OperationVariable>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationVariable {
    pub value: SubmodelElement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    #[serde(flatten)]
    pub referable: Referable,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnotatedRelationshipElement {
    #[serde(flatten)]
    pub relationship: RelationshipElement,
    pub annotations: Option<Vec<SubmodelElement>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    #[serde(flatten)]
    pub identifiable: Identifiable,
    #[serde(flatten)]
    pub kind: HasKind,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub asset_information: AssetInformation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Submodel {
    #[serde(flatten)]
    pub identifiable: Identifiable,
    #[serde(flatten)]
    pub kind: HasKind,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub submodel_elements: Option<Vec<SubmodelElement>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetAdministrationShell {
    #[serde(flatten)]
    pub identifiable: Identifiable,
    #[serde(flatten)]
    pub kind: HasKind,
    #[serde(flatten)]
    pub semantics: Option<HasSemantics>,
    pub asset_information: AssetInformation,
    pub derived_from: Option<Reference>,
    pub submodels: Option<Vec<Reference>>,
}

impl AssetAdministrationShell {
    pub fn new(
        id: Identifier,
        id_short: Option<String>,
        asset_information: AssetInformation,
    ) -> Self {
        Self {
            identifiable: Identifiable {
                referable: Referable {
                    id_short,
                    category: None,
                    description: None,
                    display_name: None,
                    model_type: Some("AssetAdministrationShell".to_string()),
                },
                identification: id,
                administration: None,
            },
            kind: HasKind {
                kind: ModelingKind::Instance,
            },
            semantics: None,
            asset_information,
            derived_from: None,
            submodels: None,
        }
    }
    
    pub fn add_submodel(&mut self, submodel_ref: Reference) {
        if let Some(ref mut submodels) = self.submodels {
            submodels.push(submodel_ref);
        } else {
            self.submodels = Some(vec![submodel_ref]);
        }
    }
}

impl Submodel {
    pub fn new(
        id: Identifier,
        id_short: Option<String>,
    ) -> Self {
        Self {
            identifiable: Identifiable {
                referable: Referable {
                    id_short,
                    category: None,
                    description: None,
                    display_name: None,
                    model_type: Some("Submodel".to_string()),
                },
                identification: id,
                administration: None,
            },
            kind: HasKind {
                kind: ModelingKind::Instance,
            },
            semantics: None,
            submodel_elements: None,
        }
    }
    
    pub fn add_element(&mut self, element: SubmodelElement) {
        if let Some(ref mut elements) = self.submodel_elements {
            elements.push(element);
        } else {
            self.submodel_elements = Some(vec![element]);
        }
    }
}

