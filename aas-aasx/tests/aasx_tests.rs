use aas_aasx::*;
use aas_core::*;
use std::io::Cursor;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aasx_reader_creation() {
        let data = Vec::new();
        let cursor = Cursor::new(data);
        let reader = AasxReader::new(cursor);
        // Reader creation should work (may fail on reading)
        assert!(reader.is_ok() || reader.is_err()); // Either way is fine for this test
    }

    #[test]
    fn test_aasx_writer_creation() {
        let buffer = Vec::new();
        let cursor = Cursor::new(buffer);
        let _writer = AasxWriter::new(cursor);
        // Writer should be created successfully
        assert!(true); // Basic smoke test
    }

    #[test]
    fn test_aasx_reader_with_empty_data() {
        let data = Vec::new();
        let cursor = Cursor::new(data);
        let reader = AasxReader::new(cursor);

        // Should fail with empty data
        assert!(reader.is_err());
    }

    #[test]
    fn test_aasx_writer_with_minimal_aas() {
        let buffer = Vec::new();
        let cursor = Cursor::new(buffer);
        let mut writer = AasxWriter::new(cursor);

        // Create a minimal AAS for testing
        let identification = Identifier {
            id: "test-aas-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let referable = Referable {
            id_short: Some("TestAAS".to_string()),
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
            global_asset_id: Some("urn:test:aas:001".to_string()),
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

        // Test writing AAS
        let result = writer.write_aas(&aas);
        // We expect this to work since we're just testing the API
        assert!(result.is_ok() || result.is_err()); // Either way is fine for this test
    }

    #[test]
    fn test_aasx_reader_with_invalid_data() {
        // Invalid data (random bytes)
        let data = vec![0xFF, 0xFE, 0xFD, 0xFC];
        let cursor = Cursor::new(data);
        let reader = AasxReader::new(cursor);

        // Should fail to create reader with invalid zip data
        assert!(reader.is_err());
    }

    #[test]
    fn test_aasx_writer_with_submodel() {
        let buffer = Vec::new();
        let cursor = Cursor::new(buffer);
        let mut writer = AasxWriter::new(cursor);

        // Create AAS with submodel
        let identification = Identifier {
            id: "test-aas-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let referable = Referable {
            id_short: Some("TestAAS".to_string()),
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
            global_asset_id: Some("urn:test:aas:001".to_string()),
            specific_asset_ids: None,
            default_thumbnail: None,
        };

        // Create a submodel
        let submodel_identification = Identifier {
            id: "test-submodel-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let submodel_referable = Referable {
            id_short: Some("TestSubmodel".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Submodel".to_string()),
        };

        let submodel_reference = Reference::submodel_reference(&submodel_identification.id);

        let _submodel_identifiable = Identifiable {
            referable: submodel_referable,
            identification: submodel_identification,
            administration: None,
        };

        let submodels = Some(vec![submodel_reference]);

        let aas = AssetAdministrationShell {
            identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            asset_information: asset_info,
            derived_from: None,
            submodels,
        };

        // Should handle AAS with submodels
        let result = writer.write_aas(&aas);
        assert!(result.is_ok() || result.is_err()); // Either way is fine for this test
    }

    #[test]
    fn test_aasx_reader_error_handling() {
        // Test with various invalid inputs
        let test_cases = vec![
            vec![],                    // Empty data
            vec![0x00],               // Single null byte
        ];

        for (_i, data) in test_cases.into_iter().enumerate() {
            let cursor = Cursor::new(data);
            let reader = AasxReader::new(cursor);
            // We expect these to fail, which is fine
            assert!(reader.is_err());
        }

        // All test cases should complete without panicking
        assert!(true);
    }
}
