use crate::storage::{AasDescriptor, AasStorage, Endpoint};
use crate::error::RegistryError;

pub struct AasRegistry<S: AasStorage> {
    pub storage: S,
}

impl<S: AasStorage> AasRegistry<S> {
    pub fn new(storage: S) -> Self {
        Self { storage }
    }
    
    pub async fn register_aas(
        &self,
        aas_id: String,
        id_short: Option<String>,
        endpoints: Vec<Endpoint>,
        asset_kind: Option<String>,
        global_asset_id: Option<String>,
    ) -> Result<(), RegistryError> {
        let descriptor = AasDescriptor {
            id: aas_id.clone(),
            id_short,
            endpoints,
            asset_kind,
            global_asset_id,
        };
        
        // 기존에 존재하는지 확인
        match self.storage.get_aas(&aas_id).await {
            Ok(_) => Err(RegistryError::AlreadyExists(aas_id)),
            Err(RegistryError::NotFound(_)) => {
                self.storage.create_aas(&descriptor).await
            }
            Err(e) => Err(e),
        }
    }
    
    pub async fn get_aas(&self, aas_id: &str) -> Result<AasDescriptor, RegistryError> {
        self.storage.get_aas(aas_id).await
    }
    
    pub async fn list_aas(&self) -> Result<Vec<AasDescriptor>, RegistryError> {
        self.storage.list_aas().await
    }
    
    pub async fn update_aas(&self, descriptor: AasDescriptor) -> Result<(), RegistryError> {
        self.storage.update_aas(&descriptor).await
    }
    
    pub async fn unregister_aas(&self, aas_id: &str) -> Result<(), RegistryError> {
        self.storage.delete_aas(aas_id).await
    }
    
    pub async fn search_aas(&self, query: &str) -> Result<Vec<AasDescriptor>, RegistryError> {
        self.storage.search_aas(query).await
    }
}

