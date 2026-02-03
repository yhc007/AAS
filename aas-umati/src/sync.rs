use crate::connector::{UmatiConnector, UmatiMachine};
use crate::mapper::UmatiToAasMapper;
use crate::error::Result;
use aas_core::{AssetAdministrationShell, Submodel};
use async_trait::async_trait;

#[async_trait]
pub trait AasStorage: Send + Sync {
    async fn save_aas(&self, aas: &AssetAdministrationShell) -> Result<()>;
    async fn save_submodel(&self, aas_id: &str, submodel: &Submodel) -> Result<()>;
}

pub struct UmatiSyncService<C: UmatiConnector, S: AasStorage> {
    umati_connector: C,
    aas_storage: S,
    mapper: UmatiToAasMapper,
}

impl<C: UmatiConnector, S: AasStorage> UmatiSyncService<C, S> {
    pub fn new(umati_connector: C, aas_storage: S) -> Self {
        Self {
            umati_connector,
            aas_storage,
            mapper: UmatiToAasMapper::new(),
        }
    }

    /// umati의 모든 기계를 AAS로 변환하고 focas_db에 저장
    pub async fn sync_all_machines(&self) -> Result<Vec<(AssetAdministrationShell, Vec<Submodel>)>> {
        let machines = self.umati_connector.list_machines().await?;
        let mut results = Vec::new();

        for machine in machines {
            match self.sync_machine_and_save(&machine).await {
                Ok(aas_data) => results.push(aas_data),
                Err(e) => {
                    log::warn!("Failed to sync machine {}: {}", machine.id, e);
                    continue;
                }
            }
        }

        log::info!("Synced {} machines from umati to AAS", results.len());
        Ok(results)
    }

    /// 특정 기계를 AAS로 변환
    pub async fn sync_machine(
        &self,
        machine: &UmatiMachine,
    ) -> Result<(AssetAdministrationShell, Vec<Submodel>)> {
        // Machine을 AAS로 변환
        let mut aas = self.mapper.machine_to_aas(machine)?;

        // Sensors를 Submodel로 변환
        let sensors = self.umati_connector.list_sensors(&machine.id).await?;
        let mut submodels = Vec::new();


        // Nameplate Submodel 추가
        let nameplate = self.mapper.machine_to_nameplate_submodel(machine)?;
        let nameplate_ref = self.mapper.create_submodel_reference(&nameplate.identifiable.identification.id);
        aas.add_submodel(nameplate_ref);
        submodels.push(nameplate);

        for sensor in sensors {
            // 센서의 측정값 가져오기
            let measurements = self.umati_connector.list_measurements(&sensor.id).await?;
            
            // Sensor를 Submodel로 변환
            let submodel = self.mapper.sensor_to_submodel(&sensor, &measurements)?;
            
            // AAS에 Submodel Reference 추가
            let submodel_ref = self.mapper.create_submodel_reference(&submodel.identifiable.identification.id);
            aas.add_submodel(submodel_ref);
            
            submodels.push(submodel);
        }

        log::info!(
            "Converted machine {} to AAS with {} submodels",
            machine.id,
            submodels.len()
        );

        Ok((aas, submodels))
    }

    /// 특정 기계를 AAS로 변환하고 focas_db에 저장
    pub async fn sync_machine_and_save(
        &self,
        machine: &UmatiMachine,
    ) -> Result<(AssetAdministrationShell, Vec<Submodel>)> {
        let (aas, submodels) = self.sync_machine(machine).await?;

        // focas_db에 AAS 저장
        self.aas_storage.save_aas(&aas).await?;

        // focas_db에 Submodels 저장
        for submodel in &submodels {
            self.aas_storage
                .save_submodel(&aas.identifiable.identification.id, submodel)
                .await?;
        }

        log::info!(
            "Saved AAS {} with {} submodels to focas_db",
            aas.identifiable.identification.id,
            submodels.len()
        );

        Ok((aas, submodels))
    }

    /// 특정 기계 ID로 동기화하고 focas_db에 저장
    pub async fn sync_machine_by_id(
        &self,
        machine_id: &str,
    ) -> Result<(AssetAdministrationShell, Vec<Submodel>)> {
        let machine = self.umati_connector.get_machine(machine_id).await?;
        self.sync_machine_and_save(&machine).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connector::{UmatiSensor, UmatiMeasurement};
    use async_trait::async_trait;

    struct MockUmatiConnector;

    #[async_trait]
    impl UmatiConnector for MockUmatiConnector {
        async fn list_machines(&self) -> Result<Vec<UmatiMachine>> {
            Ok(vec![UmatiMachine {
                id: "test001".to_string(),
                name: "Test Machine".to_string(),
                machine_type: Some("CNC".to_string()),
                manufacturer: Some("Test Corp".to_string()),
                serial_number: Some("SN001".to_string()),
                model: Some("Model A".to_string()),
            }])
        }

        async fn get_machine(&self, _machine_id: &str) -> Result<UmatiMachine> {
            Ok(UmatiMachine {
                id: "test001".to_string(),
                name: "Test Machine".to_string(),
                machine_type: Some("CNC".to_string()),
                manufacturer: Some("Test Corp".to_string()),
                serial_number: Some("SN001".to_string()),
                model: Some("Model A".to_string()),
            })
        }

        async fn list_sensors(&self, _machine_id: &str) -> Result<Vec<UmatiSensor>> {
            Ok(vec![UmatiSensor {
                id: "sensor001".to_string(),
                machine_id: "test001".to_string(),
                name: "Temperature".to_string(),
                sensor_type: Some("Temperature".to_string()),
                unit: Some("Celsius".to_string()),
            }])
        }

        async fn get_sensor(&self, _sensor_id: &str) -> Result<UmatiSensor> {
            Ok(UmatiSensor {
                id: "sensor001".to_string(),
                machine_id: "test001".to_string(),
                name: "Temperature".to_string(),
                sensor_type: Some("Temperature".to_string()),
                unit: Some("Celsius".to_string()),
            })
        }

        async fn list_measurements(&self, _sensor_id: &str) -> Result<Vec<UmatiMeasurement>> {
            Ok(vec![UmatiMeasurement {
                id: "meas001".to_string(),
                sensor_id: "sensor001".to_string(),
                value: "25.5".to_string(),
                timestamp: Some("2024-01-01T00:00:00Z".to_string()),
            }])
        }
    }

    #[tokio::test]
    async fn test_sync_all_machines() {
        let connector = MockUmatiConnector;
        let sync_service = UmatiSyncService::new(connector);

        let results = sync_service.sync_all_machines().await.unwrap();
        assert_eq!(results.len(), 1);

        let (aas, submodels) = &results[0];
        assert_eq!(aas.identifiable.identification.id, "umati.machine.test001");
        assert_eq!(submodels.len(), 1);
    }
}
