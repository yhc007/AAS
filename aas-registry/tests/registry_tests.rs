use aas_registry::*;

#[cfg(test)]
mod tests {
    use super::*;

    async fn create_test_storage() -> PostgresAasStorage {
        // Use PostgreSQL for testing - assume test database is available
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/aas_test".to_string());
        let storage = PostgresAasStorage::new(&database_url).await.unwrap();

        // Start a transaction for test isolation
        // Note: This is a simplified approach. In production, you'd want proper transaction management
        storage
    }

    async fn create_test_registry() -> AasRegistry<PostgresAasStorage> {
        let storage = create_test_storage().await;
        AasRegistry::new(storage)
    }

    // Helper function to clean up test data
    async fn cleanup_test_data(storage: &PostgresAasStorage) {
        storage.cleanup_test_data().await
            .unwrap_or_else(|_| panic!("Failed to cleanup test data"));
    }

    #[tokio::test]
    async fn test_postgres_storage_creation() {
        let storage = create_test_storage().await;
        cleanup_test_data(&storage).await;
        assert!(storage.list_aas().await.is_ok());
    }

    #[tokio::test]
    async fn test_postgres_storage_register_aas() {
        let storage = create_test_storage().await;
        cleanup_test_data(&storage).await;

        let descriptor = AasDescriptor {
            id: "test-aas-id-register".to_string(),
            id_short: Some("TestAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:test:aas:001".to_string()),
        };

        let result = storage.create_aas(&descriptor).await;
        assert!(result.is_ok());

        let descriptors = storage.list_aas().await.unwrap();
        assert_eq!(descriptors.len(), 1);
        assert_eq!(descriptors[0].id, "test-aas-id-register");
    }

    #[tokio::test]
    async fn test_postgres_storage_get_aas() {
        let storage = create_test_storage().await;
        cleanup_test_data(&storage).await;

        let descriptor = AasDescriptor {
            id: "test-aas-id-get".to_string(),
            id_short: Some("TestAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:test:aas:001".to_string()),
        };

        storage.create_aas(&descriptor).await.unwrap();

        let retrieved = storage.get_aas(&descriptor.id).await.unwrap();
        assert_eq!(retrieved.id, descriptor.id);
        assert_eq!(retrieved.id_short, descriptor.id_short);
    }

    #[tokio::test]
    async fn test_postgres_storage_delete_aas() {
        let storage = create_test_storage().await;
        cleanup_test_data(&storage).await;

        let descriptor = AasDescriptor {
            id: "test-aas-id-delete".to_string(),
            id_short: Some("TestAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:test:aas:001".to_string()),
        };

        storage.create_aas(&descriptor).await.unwrap();
        let result = storage.delete_aas(&descriptor.id).await;
        assert!(result.is_ok());

        let descriptors = storage.list_aas().await.unwrap();
        assert_eq!(descriptors.len(), 0);
    }

    #[tokio::test]
    async fn test_postgres_storage_search_aas() {
        let storage = create_test_storage().await;
        cleanup_test_data(&storage).await;

        let descriptor1 = AasDescriptor {
            id: "robot-aas-search".to_string(),
            id_short: Some("RobotAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:robot:001".to_string()),
        };

        let descriptor2 = AasDescriptor {
            id: "sensor-aas-search".to_string(),
            id_short: Some("SensorAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:sensor:001".to_string()),
        };

        storage.create_aas(&descriptor1).await.unwrap();
        storage.create_aas(&descriptor2).await.unwrap();

        let results = storage.search_aas("robot").await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "robot-aas-search");

        let results = storage.search_aas("AAS").await.unwrap();
        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_registry_creation() {
        let registry = create_test_registry().await;
        cleanup_test_data(&registry.storage).await;
        assert!(registry.list_aas().await.is_ok());
    }

    #[tokio::test]
    async fn test_registry_operations() {
        let registry = create_test_registry().await;
        cleanup_test_data(&registry.storage).await;

        let descriptor = AasDescriptor {
            id: "test-aas-id-registry-ops".to_string(),
            id_short: Some("TestAAS".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:test:aas:001".to_string()),
        };

        // Test register
        registry.register_aas(
            descriptor.id.clone(),
            descriptor.id_short.clone(),
            descriptor.endpoints.clone(),
            descriptor.asset_kind.clone(),
            descriptor.global_asset_id.clone(),
        ).await.unwrap();

        // Test list
        let descriptors = registry.list_aas().await.unwrap();
        assert_eq!(descriptors.len(), 1);

        // Test get
        let retrieved = registry.get_aas(&descriptor.id).await.unwrap();
        assert_eq!(retrieved.id, descriptor.id);

        // Test search
        let results = registry.search_aas("Test").await.unwrap();
        assert_eq!(results.len(), 1);

        // Test unregister
        registry.unregister_aas(&descriptor.id).await.unwrap();
        let descriptors = registry.list_aas().await.unwrap();
        assert_eq!(descriptors.len(), 0);
    }

    #[test]
    fn test_aas_descriptor_creation() {
        let descriptor = AasDescriptor {
            id: "test-id".to_string(),
            id_short: Some("Test".to_string()),
            endpoints: vec![],
            asset_kind: Some("Instance".to_string()),
            global_asset_id: Some("urn:test:001".to_string()),
        };

        assert_eq!(descriptor.id, "test-id");
        assert_eq!(descriptor.id_short, Some("Test".to_string()));
        assert_eq!(descriptor.endpoints.len(), 0);
        assert_eq!(descriptor.asset_kind, Some("Instance".to_string()));
        assert_eq!(descriptor.global_asset_id, Some("urn:test:001".to_string()));
    }

    #[test]
    fn test_endpoint_creation() {
        let endpoint = Endpoint {
            interface: "HTTP".to_string(),
            protocol_information: ProtocolInformation {
                href: "http://localhost:8080".to_string(),
                endpoint_protocol: "HTTP".to_string(),
                endpoint_protocol_version: Some("1.1".to_string()),
                subprotocol: None,
                subprotocol_body: None,
                subprotocol_body_encoding: None,
                security_attributes: None,
            },
        };

        assert_eq!(endpoint.interface, "HTTP");
        assert_eq!(endpoint.protocol_information.href, "http://localhost:8080");
        assert_eq!(endpoint.protocol_information.endpoint_protocol, "HTTP");
    }
}
