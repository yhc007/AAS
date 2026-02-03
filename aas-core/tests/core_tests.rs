use aas_core::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identifier_creation() {
        let id = Identifier {
            id: "test-id".to_string(),
            id_type: IdentifierType::IRI,
        };
        assert_eq!(id.id, "test-id");
        assert_eq!(id.id_type, IdentifierType::IRI);
    }

    #[test]
    fn test_referable_creation() {
        let referable = Referable {
            id_short: Some("test-short".to_string()),
            category: Some("test-category".to_string()),
            description: None,
            display_name: None,
            model_type: Some("Property".to_string()),
        };
        assert_eq!(referable.id_short, Some("test-short".to_string()));
        assert_eq!(referable.category, Some("test-category".to_string()));
        assert_eq!(referable.model_type, Some("Property".to_string()));
    }

    #[test]
    fn test_identifiable_creation() {
        let identification = Identifier {
            id: "test-aas-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let referable = Referable {
            id_short: Some("AAS-001".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("AssetAdministrationShell".to_string()),
        };

        let identifiable = Identifiable {
            referable,
            identification,
            administration: None,
        };

        assert_eq!(identifiable.identification.id, "test-aas-id");
        assert_eq!(identifiable.referable.id_short, Some("AAS-001".to_string()));
    }

    #[test]
    fn test_property_creation() {
        let referable = Referable {
            id_short: Some("temperature".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Property".to_string()),
        };

        let property = Property {
            referable,
            semantics: None,
            value_type: ValueType::Double,
            value: Some("25.5".to_string()),
            value_id: None,
        };

        assert_eq!(property.referable.id_short, Some("temperature".to_string()));
        assert_eq!(property.value_type, ValueType::Double);
        assert_eq!(property.value, Some("25.5".to_string()));
    }

    #[test]
    fn test_submodel_creation() {
        let identification = Identifier {
            id: "submodel-001".to_string(),
            id_type: IdentifierType::IRI,
        };

        let referable = Referable {
            id_short: Some("TemperatureSensor".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Submodel".to_string()),
        };

        let identifiable = Identifiable {
            referable,
            identification,
            administration: None,
        };

        let submodel = Submodel {
            identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            submodel_elements: None,
        };

        assert_eq!(submodel.identifiable.identification.id, "submodel-001");
        assert_eq!(submodel.identifiable.referable.id_short, Some("TemperatureSensor".to_string()));
        assert_eq!(submodel.kind.kind, ModelingKind::Instance);
    }

    #[test]
    fn test_asset_administration_shell_creation() {
        let identification = Identifier {
            id: "aas-001".to_string(),
            id_type: IdentifierType::IRI,
        };

        let referable = Referable {
            id_short: Some("RobotArm".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("AssetAdministrationShell".to_string()),
        };

        let identifiable = Identifiable {
            referable,
            identification,
            administration: None,
        };

        let asset_info = AssetInformation {
            asset_kind: AssetKind::Instance,
            global_asset_id: Some("urn:example:robot:001".to_string()),
            specific_asset_ids: None,
            default_thumbnail: None,
        };

        let aas = AssetAdministrationShell {
            identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            asset_information: asset_info,
            derived_from: None,
            submodels: None,
        };

        assert_eq!(aas.identifiable.identification.id, "aas-001");
        assert_eq!(aas.identifiable.referable.id_short, Some("RobotArm".to_string()));
        assert_eq!(aas.asset_information.asset_kind, AssetKind::Instance);
        assert_eq!(aas.asset_information.global_asset_id, Some("urn:example:robot:001".to_string()));
    }

    #[test]
    fn test_value_types() {
        // Test that ValueType enums can be created
        let string_type = ValueType::String;
        let boolean_type = ValueType::Boolean;
        let integer_type = ValueType::Integer;
        let double_type = ValueType::Double;

        // Test enum discriminants (they start from 0)
        assert_eq!(boolean_type as u8, 1); // Boolean is second (index 1)
        assert_eq!(integer_type as u8, 2); // Integer is third (index 2)
        assert_eq!(double_type as u8, 3);  // Double is fourth (index 3)
        assert_eq!(string_type as u8, 0);  // String is first (index 0)
    }

    #[test]
    fn test_modeling_kinds() {
        assert_eq!(ModelingKind::Template as u8, 0);
        assert_eq!(ModelingKind::Instance as u8, 1);
    }

    #[test]
    fn test_asset_kinds() {
        assert_eq!(AssetKind::Type as u8, 0);
        assert_eq!(AssetKind::Instance as u8, 1);
        assert_eq!(AssetKind::NotApplicable as u8, 2);
    }

    #[test]
    fn test_lang_string_creation() {
        let lang_string = LangString {
            language: "en".to_string(),
            text: "Hello World".to_string(),
        };
        assert_eq!(lang_string.language, "en");
        assert_eq!(lang_string.text, "Hello World");
    }

    #[test]
    fn test_reference_creation() {
        let reference = Reference {
            ref_type: "ModelReference".to_string(),
            keys: vec![],
        };
        assert_eq!(reference.ref_type, "ModelReference");
        assert!(reference.keys.is_empty());
    }

    #[test]
    fn test_key_creation() {
        let key = Key {
            key_type: "AssetAdministrationShell".to_string(),
            value: "test-value".to_string(),
        };
        assert_eq!(key.key_type, "AssetAdministrationShell");
        assert_eq!(key.value, "test-value");
    }
}
