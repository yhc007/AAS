use aas_server::*;
use aas_core::*;

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to clean up test data
    async fn cleanup_test_data(storage: &aas_registry::PostgresAasStorage) {
        storage.cleanup_test_data().await
            .expect("Failed to cleanup test data");
    }

    #[tokio::test]
    async fn test_in_memory_repository_creation() {
        let repo = InMemoryAasRepository::new();
        assert!(repo.get_aas("nonexistent").await.is_err());
    }

    #[tokio::test]
    async fn test_in_memory_repository_aas_operations() {
        let repo = InMemoryAasRepository::new();

        // Create a test AAS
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
            identification: identification.clone(),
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

        // Test create AAS
        repo.create_aas(aas.clone()).await.unwrap();

        // Test get AAS
        let retrieved = repo.get_aas(&identification.id).await.unwrap();
        assert_eq!(retrieved.identifiable.identification.id, identification.id);

        // Test update AAS
        let mut updated_aas = aas.clone();
        updated_aas.identifiable.referable.id_short = Some("UpdatedAAS".to_string());
        repo.update_aas(updated_aas).await.unwrap();

        let retrieved = repo.get_aas(&identification.id).await.unwrap();
        assert_eq!(retrieved.identifiable.referable.id_short, Some("UpdatedAAS".to_string()));

        // Test delete AAS
        repo.delete_aas(&identification.id).await.unwrap();
        assert!(repo.get_aas(&identification.id).await.is_err());
    }

    #[tokio::test]
    async fn test_in_memory_repository_submodel_operations() {
        let repo = InMemoryAasRepository::new();

        // Create AAS first
        let aas_identification = Identifier {
            id: "test-aas-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let aas_referable = Referable {
            id_short: Some("TestAAS".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("AssetAdministrationShell".to_string()),
        };

        let aas_identifiable = Identifiable {
            referable: aas_referable,
            identification: aas_identification.clone(),
            administration: None,
        };

        let asset_info = AssetInformation {
            asset_kind: AssetKind::Instance,
            global_asset_id: Some("urn:test:aas:001".to_string()),
            specific_asset_ids: None,
            default_thumbnail: None,
        };

        let aas = AssetAdministrationShell {
            identifiable: aas_identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            asset_information: asset_info,
            derived_from: None,
            submodels: None,
        };

        repo.create_aas(aas).await.unwrap();

        // Create Submodel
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

        let submodel_identifiable = Identifiable {
            referable: submodel_referable,
            identification: submodel_identification.clone(),
            administration: None,
        };

        let submodel = Submodel {
            identifiable: submodel_identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            submodel_elements: None,
        };

        // Test create submodel
        repo.create_submodel(&aas_identification.id, submodel.clone()).await.unwrap();

        // Test get submodel
        let retrieved = repo.get_submodel(&aas_identification.id, &submodel_identification.id).await.unwrap();
        assert_eq!(retrieved.identifiable.identification.id, submodel_identification.id);

        // Test update submodel
        let mut updated_submodel = submodel.clone();
        updated_submodel.identifiable.referable.id_short = Some("UpdatedSubmodel".to_string());
        repo.update_submodel(&aas_identification.id, updated_submodel).await.unwrap();

        let retrieved = repo.get_submodel(&aas_identification.id, &submodel_identification.id).await.unwrap();
        assert_eq!(retrieved.identifiable.referable.id_short, Some("UpdatedSubmodel".to_string()));

        // Test delete submodel
        repo.delete_submodel(&aas_identification.id, &submodel_identification.id).await.unwrap();
        assert!(repo.get_submodel(&aas_identification.id, &submodel_identification.id).await.is_err());
    }

    #[tokio::test]
    async fn test_in_memory_repository_submodel_element_operations() {
        let repo = InMemoryAasRepository::new();

        // Create AAS
        let aas_identification = Identifier {
            id: "test-aas-id".to_string(),
            id_type: IdentifierType::IRI,
        };

        let aas_referable = Referable {
            id_short: Some("TestAAS".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("AssetAdministrationShell".to_string()),
        };

        let aas_identifiable = Identifiable {
            referable: aas_referable,
            identification: aas_identification.clone(),
            administration: None,
        };

        let asset_info = AssetInformation {
            asset_kind: AssetKind::Instance,
            global_asset_id: Some("urn:test:aas:001".to_string()),
            specific_asset_ids: None,
            default_thumbnail: None,
        };

        let aas = AssetAdministrationShell {
            identifiable: aas_identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            asset_information: asset_info,
            derived_from: None,
            submodels: None,
        };

        repo.create_aas(aas).await.unwrap();

        // Create Submodel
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

        let submodel_identifiable = Identifiable {
            referable: submodel_referable,
            identification: submodel_identification.clone(),
            administration: None,
        };

        let mut submodel = Submodel {
            identifiable: submodel_identifiable,
            kind: HasKind { kind: ModelingKind::Instance },
            semantics: None,
            submodel_elements: Some(vec![]),
        };

        repo.create_submodel(&aas_identification.id, submodel.clone()).await.unwrap();

        // Create Property element
        let property_referable = Referable {
            id_short: Some("temperature".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Property".to_string()),
        };

        let property = Property {
            referable: property_referable,
            semantics: None,
            value_type: ValueType::Double,
            value: Some("25.5".to_string()),
            value_id: None,
        };

        let element = SubmodelElement::Property(property);

        // Test create submodel element
        repo.create_submodel_element(&aas_identification.id, &submodel_identification.id, element.clone()).await.unwrap();

        // Test get submodel element
        let retrieved = repo.get_submodel_element(&aas_identification.id, &submodel_identification.id, "temperature").await.unwrap();
        match retrieved {
            SubmodelElement::Property(p) => {
                assert_eq!(p.referable.id_short, Some("temperature".to_string()));
                assert_eq!(p.value, Some("25.5".to_string()));
            }
            _ => panic!("Expected Property"),
        }

        // Test update submodel element
        let updated_property_referable = Referable {
            id_short: Some("temperature".to_string()),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Property".to_string()),
        };

        let updated_property = Property {
            referable: updated_property_referable,
            semantics: None,
            value_type: ValueType::Double,
            value: Some("30.0".to_string()),
            value_id: None,
        };

        let updated_element = SubmodelElement::Property(updated_property);
        repo.update_submodel_element(&aas_identification.id, &submodel_identification.id, "temperature", updated_element).await.unwrap();

        let retrieved = repo.get_submodel_element(&aas_identification.id, &submodel_identification.id, "temperature").await.unwrap();
        match retrieved {
            SubmodelElement::Property(p) => {
                assert_eq!(p.value, Some("30.0".to_string()));
            }
            _ => panic!("Expected Property"),
        }

        // Test delete submodel element
        repo.delete_submodel_element(&aas_identification.id, &submodel_identification.id, "temperature").await.unwrap();
        assert!(repo.get_submodel_element(&aas_identification.id, &submodel_identification.id, "temperature").await.is_err());
    }

    #[tokio::test]
    async fn test_aas_server_creation() {
        let repo = InMemoryAasRepository::new();
        let storage = aas_registry::PostgresAasStorage::new(&std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/aas_test".to_string())).await.unwrap();
        cleanup_test_data(&storage).await;
        let registry = aas_registry::AasRegistry::new(storage);

        let server = AasServer::new(repo, registry);
        assert!(server.get_aas("nonexistent").await.is_err());
    }

    #[tokio::test]
    async fn test_aas_server_operations() {
        let repo = InMemoryAasRepository::new();
        let storage = aas_registry::PostgresAasStorage::new(&std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/aas_test".to_string())).await.unwrap();
        cleanup_test_data(&storage).await;
        let registry = aas_registry::AasRegistry::new(storage);

        let server = AasServer::new(repo, registry);

        // Create AAS
        let identification = Identifier {
            id: "test-aas-id-server-ops".to_string(),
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
            identification: identification.clone(),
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

        server.create_aas(aas.clone()).await.unwrap();
        let retrieved = server.get_aas(&identification.id).await.unwrap();
        assert_eq!(retrieved.identifiable.identification.id, identification.id);
    }
}
