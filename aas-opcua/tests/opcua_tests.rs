use aas_opcua::*;
use aas_core::*;
use opcua::types::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcua_mapping_creation() {
        let mapping = OpcuaMapping {
            id: "test-mapping".to_string(),
            aas_id: "test-aas-id".to_string(),
            submodel_id: "test-submodel-id".to_string(),
            opcua_node_id: "ns=1;s=Temperature".to_string(),
            submodel_element_id_short: "temperature".to_string(),
            enabled: true,
        };

        assert_eq!(mapping.id, "test-mapping");
        assert_eq!(mapping.aas_id, "test-aas-id");
        assert_eq!(mapping.submodel_id, "test-submodel-id");
        assert_eq!(mapping.opcua_node_id, "ns=1;s=Temperature");
        assert_eq!(mapping.submodel_element_id_short, "temperature");
        assert_eq!(mapping.enabled, true);
    }

    #[test]
    fn test_opcua_connector_creation() {
        let _connector = OpcuaConnector::new();
        // Connector should be created successfully
        assert!(true); // Basic smoke test
    }

    #[test]
    fn test_variant_types() {
        // Test that we can create different variant types
        let boolean_variant = Variant::Boolean(true);
        let int32_variant = Variant::Int32(42);
        let double_variant = Variant::Double(3.14159);
        let string_variant = Variant::String(UAString::from("Hello World"));
        let empty_variant = Variant::Empty;

        // Test that variants can be created successfully
        assert!(matches!(boolean_variant, Variant::Boolean(_)));
        assert!(matches!(int32_variant, Variant::Int32(_)));
        assert!(matches!(double_variant, Variant::Double(_)));
        assert!(matches!(string_variant, Variant::String(_)));
        assert!(matches!(empty_variant, Variant::Empty));
    }

    #[test]
    fn test_node_to_property_creation() {
        let result = OpcuaToAasMapper::node_to_property(
            "ns=1;s=Temperature",
            "Temperature",
            Some(Variant::Double(25.5)),
            None,
        );

        assert!(result.is_ok());
        let element = result.unwrap();

        match element {
            SubmodelElement::Property(property) => {
                assert_eq!(property.referable.id_short, Some("Temperature".to_string()));
                assert_eq!(property.value_type, ValueType::Double);
                assert_eq!(property.value, Some("25.5".to_string()));
            }
            _ => panic!("Expected Property"),
        }
    }

    #[test]
    fn test_node_to_property_empty_value() {
        let result = OpcuaToAasMapper::node_to_property(
            "ns=1;s=EmptyNode",
            "EmptyNode",
            None,
            None,
        );

        assert!(result.is_ok());
        let element = result.unwrap();

        match element {
            SubmodelElement::Property(property) => {
                assert_eq!(property.referable.id_short, Some("EmptyNode".to_string()));
                assert_eq!(property.value_type, ValueType::String);
                assert_eq!(property.value, None);
            }
            _ => panic!("Expected Property"),
        }
    }

    #[test]
    fn test_map_node_to_submodel() {
        let result = OpcuaToAasMapper::map_node_to_submodel(
            "ns=1;s=Pressure",
            "Pressure",
            Some(Variant::Int32(1013)),
        );

        assert!(result.is_ok());
        let element = result.unwrap();

        match element {
            SubmodelElement::Property(property) => {
                assert_eq!(property.referable.id_short, Some("Pressure".to_string()));
                assert_eq!(property.value_type, ValueType::Integer);
                assert_eq!(property.value, Some("1013".to_string()));
            }
            _ => panic!("Expected Property"),
        }
    }

    #[test]
    fn test_opcua_types() {
        // Test that we can create various OPC UA types
        let guid = Guid::new();
        let datetime = DateTime::now();
        let ua_string = UAString::from("test");

        // Test that types can be created (just check they exist)
        assert!(true); // Types created successfully
        let _ = (guid, datetime, ua_string); // Use the variables to avoid warnings
    }
}
