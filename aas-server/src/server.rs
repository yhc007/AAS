use aas_core::{AssetAdministrationShell, Submodel, SubmodelElement};
use aas_registry::{AasRegistry, AasStorage};
use crate::repository::AasRepository;
use crate::error::ServerError;

pub struct AasServer<R: AasRepository, S: AasStorage> {
    repository: R,
    pub registry: AasRegistry<S>,
}

impl<R: AasRepository, S: AasStorage> AasServer<R, S> {
    pub fn new(repository: R, registry: AasRegistry<S>) -> Self {
        Self { repository, registry }
    }
    
    pub async fn get_aas(&self, aas_id: &str) -> Result<AssetAdministrationShell, ServerError> {
        self.repository.get_aas(aas_id).await
    }
    
    pub async fn create_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        self.create_aas_with_endpoints(aas, vec![]).await
    }

    /// Registry + Repository 모두에 멱등(idempotent)으로 셸을 저장.
    /// 이미 등록된 descriptor는 무시하고, 이미 있는 shell은 update로 폴백.
    pub async fn create_aas_with_endpoints(
        &self,
        aas: AssetAdministrationShell,
        endpoints: Vec<aas_registry::Endpoint>,
    ) -> Result<(), ServerError> {
        let aas_id = aas.identifiable.identification.id.clone();
        let id_short = aas.identifiable.referable.id_short.clone();

        // Registry에 등록 (이미 있으면 통과)
        match self
            .registry
            .register_aas(
                aas_id.clone(),
                id_short,
                endpoints,
                Some(format!("{:?}", aas.asset_information.asset_kind)),
                aas.asset_information.global_asset_id.clone(),
            )
            .await
        {
            Ok(()) => {}
            Err(aas_registry::RegistryError::AlreadyExists(_)) => {}
            Err(e) => return Err(ServerError::Registry(e)),
        }

        // Repository에 저장 (이미 있으면 update로 폴백)
        match self.repository.create_aas(aas.clone()).await {
            Ok(()) => Ok(()),
            Err(ServerError::InvalidData(msg)) if msg.contains("already exists") => {
                self.repository.update_aas(aas).await
            }
            Err(e) => Err(e),
        }
    }
    
    pub async fn update_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        self.repository.update_aas(aas).await
    }
    
    pub async fn delete_aas(&self, aas_id: &str) -> Result<(), ServerError> {
        // Registry에서 삭제
        self.registry
            .unregister_aas(aas_id)
            .await
            .map_err(|e| ServerError::Registry(e))?;
        
        // Repository에서 삭제
        self.repository.delete_aas(aas_id).await
    }
    
    pub async fn get_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<Submodel, ServerError> {
        self.repository.get_submodel(aas_id, submodel_id).await
    }
    
    pub async fn create_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        let submodel_id = submodel.identifiable.identification.id.clone();

        // AAS에 Submodel 참조 추가 (이미 있으면 중복 방지)
        let mut aas = self.repository.get_aas(aas_id).await?;
        let already_referenced = aas.submodels.as_ref().map_or(false, |refs| {
            refs.iter().any(|r| {
                r.keys.iter().any(|k| k.value == submodel_id && k.key_type == "Submodel")
            })
        });
        if !already_referenced {
            let submodel_ref = aas_core::Reference::submodel_reference(&submodel_id);
            aas.add_submodel(submodel_ref);
            self.repository.update_aas(aas).await?;
        }

        // Submodel 저장 (이미 있으면 update로 폴백)
        match self.repository.create_submodel(aas_id, submodel.clone()).await {
            Ok(()) => Ok(()),
            Err(ServerError::InvalidData(msg)) if msg.contains("already exists") => {
                self.repository.update_submodel(aas_id, submodel).await
            }
            Err(e) => Err(e),
        }
    }
    
    pub async fn update_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        self.repository.update_submodel(aas_id, submodel).await
    }
    
    pub async fn delete_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<(), ServerError> {
        // AAS에서 Submodel 참조 제거
        let mut aas = self.repository.get_aas(aas_id).await?;
        if let Some(ref mut submodels) = aas.submodels {
            submodels.retain(|r| {
                !r.keys.iter().any(|k| k.value == submodel_id && k.key_type == "Submodel")
            });
        }
        self.repository.update_aas(aas).await?;
        
        // Submodel 삭제
        self.repository.delete_submodel(aas_id, submodel_id).await
    }
    
    pub async fn get_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<SubmodelElement, ServerError> {
        self.repository
            .get_submodel_element(aas_id, submodel_id, element_id_short)
            .await
    }
    
    pub async fn create_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        // 멱등: 같은 id_short 요소가 있으면 update로 폴백 (Property 등 기본 변형만 지원)
        let id_short = match &element {
            SubmodelElement::Property(p) => p.referable.id_short.clone(),
            SubmodelElement::MultiLanguageProperty(e) => e.referable.id_short.clone(),
            SubmodelElement::Range(e) => e.referable.id_short.clone(),
            SubmodelElement::Blob(e) => e.referable.id_short.clone(),
            SubmodelElement::File(e) => e.referable.id_short.clone(),
            SubmodelElement::ReferenceElement(e) => e.referable.id_short.clone(),
            SubmodelElement::RelationshipElement(e) => e.referable.id_short.clone(),
            SubmodelElement::SubmodelElementCollection(e) => e.referable.id_short.clone(),
            SubmodelElement::SubmodelElementList(e) => e.referable.id_short.clone(),
            _ => None,
        };
        match self
            .repository
            .create_submodel_element(aas_id, submodel_id, element.clone())
            .await
        {
            Ok(()) => Ok(()),
            Err(ServerError::InvalidData(msg)) if msg.contains("already exists") => {
                if let Some(ids) = id_short {
                    self.repository
                        .update_submodel_element(aas_id, submodel_id, &ids, element)
                        .await
                } else {
                    Err(ServerError::InvalidData(msg))
                }
            }
            Err(e) => Err(e),
        }
    }
    
    pub async fn update_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        self.repository
            .update_submodel_element(aas_id, submodel_id, element_id_short, element)
            .await
    }
    
    pub async fn delete_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<(), ServerError> {
        self.repository
            .delete_submodel_element(aas_id, submodel_id, element_id_short)
            .await
    }
}

