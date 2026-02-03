use aas_core::{
    AssetAdministrationShell, AssetInformation, AssetKind, Identifier, IdentifierType,
    Referable, Property, Submodel, SubmodelElement, ValueType,
    Reference, Key,
};
use crate::connector::{UmatiMachine, UmatiSensor, UmatiMeasurement};
use crate::error::Result;

pub struct UmatiToAasMapper;

impl UmatiToAasMapper {
    pub fn new() -> Self {
        Self
    }

    /// umati Machine을 AAS AssetAdministrationShell로 변환
    pub fn machine_to_aas(&self, machine: &UmatiMachine) -> Result<AssetAdministrationShell> {
        let aas_id = format!("umati.machine.{}", machine.id);
        let id_short = Some(machine.name.clone());

        let asset_info = AssetInformation {
            asset_kind: AssetKind::Instance,
            global_asset_id: Some(machine.serial_number.clone().unwrap_or_else(|| machine.id.clone())),
            specific_asset_ids: None,
            default_thumbnail: None,
        };

        let mut aas = AssetAdministrationShell::new(
            Identifier {
                id: aas_id,
                id_type: IdentifierType::IRI,
            },
            id_short,
            asset_info,
        );

        // Description 추가
        if let Some(ref mtype) = machine.machine_type {
            aas.identifiable.referable.description = Some(vec![
                aas_core::LangString {
                    language: "en".to_string(),
                    text: format!("{} - Type: {}", machine.name, mtype),
                }
            ]);
        }

        Ok(aas)
    }

    /// umati Sensor를 AAS Submodel로 변환
    pub fn sensor_to_submodel(&self, sensor: &UmatiSensor, measurements: &[UmatiMeasurement]) -> Result<Submodel> {
        let submodel_id = format!("umati.sensor.{}", sensor.id);
        let id_short = Some(format!("Sensor_{}", sensor.name));

        let mut submodel = Submodel::new(
            Identifier {
                id: submodel_id,
                id_type: IdentifierType::IRI,
            },
            id_short,
        );

        // Sensor 메타데이터를 Property로 추가
        let sensor_name_prop = SubmodelElement::Property(Property {
            referable: Referable {
                id_short: Some("SensorName".to_string()),
                category: Some("PARAMETER".to_string()),
                description: None,
                display_name: Some(vec![aas_core::LangString {
                    language: "en".to_string(),
                    text: "Sensor Name".to_string(),
                }]),
                model_type: Some("Property".to_string()),
            },
            semantics: None,
            value_type: ValueType::String,
            value: Some(sensor.name.clone()),
            value_id: None,
        });

        submodel.add_element(sensor_name_prop);

        if let Some(ref sensor_type) = sensor.sensor_type {
            let type_prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("SensorType".to_string()),
                    category: Some("PARAMETER".to_string()),
                    description: None,
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(sensor_type.clone()),
                value_id: None,
            });
            submodel.add_element(type_prop);
        }

        if let Some(ref unit) = sensor.unit {
            let unit_prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("Unit".to_string()),
                    category: Some("PARAMETER".to_string()),
                    description: None,
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(unit.clone()),
                value_id: None,
            });
            submodel.add_element(unit_prop);
        }

        // 최근 측정값 추가
        if let Some(latest_measurement) = measurements.first() {
            let value_prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("CurrentValue".to_string()),
                    category: Some("VARIABLE".to_string()),
                    description: Some(vec![aas_core::LangString {
                        language: "en".to_string(),
                        text: "Latest measured value".to_string(),
                    }]),
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(latest_measurement.value.clone()),
                value_id: None,
            });
            submodel.add_element(value_prop);

            if let Some(ref timestamp) = latest_measurement.timestamp {
                let timestamp_prop = SubmodelElement::Property(Property {
                    referable: Referable {
                        id_short: Some("Timestamp".to_string()),
                        category: Some("VARIABLE".to_string()),
                        description: None,
                        display_name: None,
                        model_type: Some("Property".to_string()),
                    },
                    semantics: None,
                    value_type: ValueType::DateTime,
                    value: Some(timestamp.clone()),
                    value_id: None,
                });
                submodel.add_element(timestamp_prop);
            }
        }

        Ok(submodel)
    }

    /// Submodel Reference 생성
    pub fn create_submodel_reference(&self, submodel_id: &str) -> Reference {
        Reference::new(
            "ModelReference",
            vec![Key {
                key_type: "Submodel".to_string(),
                value: submodel_id.to_string(),
            }],
        )
    }

    /// Machine을 Nameplate Submodel로 변환
    pub fn machine_to_nameplate_submodel(&self, machine: &UmatiMachine) -> Result<Submodel> {
        let submodel_id = format!("umati.nameplate.{}", machine.id);
        let id_short = Some("Nameplate".to_string());

        let mut submodel = Submodel::new(
            Identifier {
                id: submodel_id,
                id_type: IdentifierType::IRI,
            },
            id_short,
        );

        // ManufacturerName
        if let Some(ref manufacturer) = machine.manufacturer {
            let prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("ManufacturerName".to_string()),
                    category: Some("PARAMETER".to_string()),
                    description: None,
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(manufacturer.clone()),
                value_id: None,
            });
            submodel.add_element(prop);
        }

        // ProductDesignation (name)
        let name_prop = SubmodelElement::Property(Property {
            referable: Referable {
                id_short: Some("ManufacturerProductDesignation".to_string()),
                category: Some("PARAMETER".to_string()),
                description: None,
                display_name: None,
                model_type: Some("Property".to_string()),
            },
            semantics: None,
            value_type: ValueType::String,
            value: Some(machine.name.clone()),
            value_id: None,
        });
        submodel.add_element(name_prop);

        // SerialNumber
        if let Some(ref serial) = machine.serial_number {
            let prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("SerialNumber".to_string()),
                    category: Some("PARAMETER".to_string()),
                    description: None,
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(serial.clone()),
                value_id: None,
            });
            submodel.add_element(prop);
        }

        // ProductType
        if let Some(ref mtype) = machine.machine_type {
            let prop = SubmodelElement::Property(Property {
                referable: Referable {
                    id_short: Some("ProductType".to_string()),
                    category: Some("PARAMETER".to_string()),
                    description: None,
                    display_name: None,
                    model_type: Some("Property".to_string()),
                },
                semantics: None,
                value_type: ValueType::String,
                value: Some(mtype.clone()),
                value_id: None,
            });
            submodel.add_element(prop);
        }

        Ok(submodel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine_to_aas() {
        let machine = UmatiMachine {
            id: "machine001".to_string(),
            name: "CNC Machine 1".to_string(),
            machine_type: Some("CNC".to_string()),
            manufacturer: Some("FANUC".to_string()),
            serial_number: Some("SN12345".to_string()),
            model: Some("Model X".to_string()),
        };

        let mapper = UmatiToAasMapper::new();
        let aas = mapper.machine_to_aas(&machine).unwrap();

        assert_eq!(aas.identifiable.identification.id, "umati.machine.machine001");
        assert_eq!(aas.identifiable.referable.id_short, Some("CNC Machine 1".to_string()));
    }
}

