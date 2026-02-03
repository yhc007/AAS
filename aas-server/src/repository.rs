use async_trait::async_trait;
use aas_core::{AssetAdministrationShell, Submodel, SubmodelElement};
use crate::error::ServerError;
use sqlx::{PgPool, Row};

#[async_trait]
pub trait AasRepository: Send + Sync {
    async fn get_aas(&self, aas_id: &str) -> Result<AssetAdministrationShell, ServerError>;
    async fn create_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError>;
    async fn update_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError>;
    async fn delete_aas(&self, aas_id: &str) -> Result<(), ServerError>;
    
    async fn get_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<Submodel, ServerError>;
    async fn create_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError>;
    async fn update_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError>;
    async fn delete_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<(), ServerError>;
    
    async fn get_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<SubmodelElement, ServerError>;
    
    async fn create_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError>;
    
    async fn update_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError>;
    
    async fn delete_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<(), ServerError>;
}

pub struct InMemoryAasRepository {
    aas_store: tokio::sync::RwLock<std::collections::HashMap<String, AssetAdministrationShell>>,
    submodel_store: tokio::sync::RwLock<std::collections::HashMap<(String, String), Submodel>>,
}

impl InMemoryAasRepository {
    pub fn new() -> Self {
        Self {
            aas_store: tokio::sync::RwLock::new(std::collections::HashMap::new()),
            submodel_store: tokio::sync::RwLock::new(std::collections::HashMap::new()),
        }
    }
}

#[async_trait]
impl AasRepository for InMemoryAasRepository {
    async fn get_aas(&self, aas_id: &str) -> Result<AssetAdministrationShell, ServerError> {
        let store = self.aas_store.read().await;
        store
            .get(aas_id)
            .cloned()
            .ok_or_else(|| ServerError::NotFound(aas_id.to_string()))
    }
    
    async fn create_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        let aas_id = aas.identifiable.identification.id.clone();
        let mut store = self.aas_store.write().await;
        if store.contains_key(&aas_id) {
            return Err(ServerError::InvalidData(format!(
                "AAS {} already exists",
                aas_id
            )));
        }
        store.insert(aas_id, aas);
        Ok(())
    }
    
    async fn update_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        let aas_id = aas.identifiable.identification.id.clone();
        let mut store = self.aas_store.write().await;
        if !store.contains_key(&aas_id) {
            return Err(ServerError::NotFound(aas_id));
        }
        store.insert(aas_id, aas);
        Ok(())
    }
    
    async fn delete_aas(&self, aas_id: &str) -> Result<(), ServerError> {
        let mut store = self.aas_store.write().await;
        store
            .remove(aas_id)
            .ok_or_else(|| ServerError::NotFound(aas_id.to_string()))?;
        
        // 관련 Submodel도 삭제
        let mut submodel_store = self.submodel_store.write().await;
        let keys_to_remove: Vec<_> = submodel_store
            .keys()
            .filter(|(aas, _)| aas == aas_id)
            .cloned()
            .collect();
        for key in keys_to_remove {
            submodel_store.remove(&key);
        }
        
        Ok(())
    }
    
    async fn get_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<Submodel, ServerError> {
        let store = self.submodel_store.read().await;
        store
            .get(&(aas_id.to_string(), submodel_id.to_string()))
            .cloned()
            .ok_or_else(|| ServerError::SubmodelNotFound(submodel_id.to_string()))
    }
    
    async fn create_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        // AAS가 존재하는지 확인
        self.get_aas(aas_id).await?;
        
        let submodel_id = submodel.identifiable.identification.id.clone();
        let mut store = self.submodel_store.write().await;
        let key = (aas_id.to_string(), submodel_id.clone());
        if store.contains_key(&key) {
            return Err(ServerError::InvalidData(format!(
                "Submodel {} already exists",
                submodel_id
            )));
        }
        store.insert(key, submodel);
        Ok(())
    }
    
    async fn update_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        let submodel_id = submodel.identifiable.identification.id.clone();
        let mut store = self.submodel_store.write().await;
        let key = (aas_id.to_string(), submodel_id.clone());
        if !store.contains_key(&key) {
            return Err(ServerError::SubmodelNotFound(submodel_id));
        }
        store.insert(key, submodel);
        Ok(())
    }
    
    async fn delete_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<(), ServerError> {
        let mut store = self.submodel_store.write().await;
        store
            .remove(&(aas_id.to_string(), submodel_id.to_string()))
            .ok_or_else(|| ServerError::SubmodelNotFound(submodel_id.to_string()))?;
        Ok(())
    }
    
    async fn get_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<SubmodelElement, ServerError> {
        let submodel = self.get_submodel(aas_id, submodel_id).await?;
        
        if let Some(elements) = submodel.submodel_elements {
            for element in elements {
                let id_short = match &element {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };
                
                if id_short == Some(element_id_short) {
                    return Ok(element);
                }
            }
        }
        
        Err(ServerError::SubmodelElementNotFound(element_id_short.to_string()))
    }
    
    async fn create_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;
        submodel.add_element(element);
        self.update_submodel(aas_id, submodel).await
    }
    
    async fn update_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;
        
        if let Some(elements) = &mut submodel.submodel_elements {
            for (idx, e) in elements.iter().enumerate() {
                let id_short = match e {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };
                
                if id_short == Some(element_id_short) {
                    elements[idx] = element;
                    return self.update_submodel(aas_id, submodel).await;
                }
            }
        }
        
        Err(ServerError::SubmodelElementNotFound(element_id_short.to_string()))
    }
    
    async fn delete_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;
        
        if let Some(elements) = &mut submodel.submodel_elements {
            elements.retain(|e| {
                let id_short = match e {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };
                id_short != Some(element_id_short)
            });
        }
        
        self.update_submodel(aas_id, submodel).await
    }
}

impl Default for InMemoryAasRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// PostgreSQL 기반 AAS Repository (focas_db 전용)
pub struct PostgresAasRepository {
    pool: PgPool,
}

impl PostgresAasRepository {
    pub async fn new(database_url: &str) -> Result<Self, ServerError> {
        let pool = PgPool::connect(database_url)
            .await
            .map_err(|e| ServerError::Storage(format!("Failed to connect to database: {}", e)))?;

        Ok(Self { pool })
    }

    pub async fn init_schema(&self) -> Result<(), ServerError> {
        // AAS Shells 테이블
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS aas_shells (
                id TEXT PRIMARY KEY,
                id_short TEXT,
                shell_json JSONB NOT NULL,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(format!("Failed to create aas_shells table: {}", e)))?;

        // Submodels 테이블
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS aas_submodels (
                id TEXT PRIMARY KEY,
                aas_id TEXT NOT NULL REFERENCES aas_shells(id) ON DELETE CASCADE,
                id_short TEXT,
                submodel_json JSONB NOT NULL,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(format!("Failed to create aas_submodels table: {}", e)))?;

        // 인덱스 생성
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_shells_id_short ON aas_shells(id_short)
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(format!("Failed to create index: {}", e)))?;

        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_submodels_aas_id ON aas_submodels(aas_id)
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(format!("Failed to create index: {}", e)))?;

        log::info!("focas_db AAS schema initialized successfully");
        Ok(())
    }
}

#[async_trait]
impl AasRepository for PostgresAasRepository {
    async fn get_aas(&self, aas_id: &str) -> Result<AssetAdministrationShell, ServerError> {
        let row = sqlx::query(
            r#"
            SELECT shell_json FROM aas_shells WHERE id = $1
            "#,
        )
        .bind(aas_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        match row {
            Some(row) => {
                let shell_json: serde_json::Value = row.try_get("shell_json")
                    .map_err(|e| ServerError::Storage(e.to_string()))?;
                let shell: AssetAdministrationShell = serde_json::from_value(shell_json)?;
                Ok(shell)
            }
            None => Err(ServerError::NotFound(aas_id.to_string())),
        }
    }

    async fn create_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        let aas_id = aas.identifiable.identification.id.clone();
        let id_short = aas.identifiable.referable.id_short.clone();
        let shell_json = serde_json::to_value(&aas)?;

        sqlx::query(
            r#"
            INSERT INTO aas_shells (id, id_short, shell_json)
            VALUES ($1, $2, $3)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(&aas_id)
        .bind(&id_short)
        .bind(&shell_json)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        log::info!("Created AAS: {}", aas_id);
        Ok(())
    }

    async fn update_aas(&self, aas: AssetAdministrationShell) -> Result<(), ServerError> {
        let aas_id = aas.identifiable.identification.id.clone();
        let id_short = aas.identifiable.referable.id_short.clone();
        let shell_json = serde_json::to_value(&aas)?;

        let result = sqlx::query(
            r#"
            UPDATE aas_shells
            SET id_short = $2, shell_json = $3, updated_at = CURRENT_TIMESTAMP
            WHERE id = $1
            "#,
        )
        .bind(&aas_id)
        .bind(&id_short)
        .bind(&shell_json)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(ServerError::NotFound(aas_id));
        }

        log::info!("Updated AAS: {}", aas_id);
        Ok(())
    }

    async fn delete_aas(&self, aas_id: &str) -> Result<(), ServerError> {
        let result = sqlx::query(
            r#"
            DELETE FROM aas_shells WHERE id = $1
            "#,
        )
        .bind(aas_id)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(ServerError::NotFound(aas_id.to_string()));
        }

        log::info!("Deleted AAS: {}", aas_id);
        Ok(())
    }

    async fn get_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<Submodel, ServerError> {
        let row = sqlx::query(
            r#"
            SELECT submodel_json FROM aas_submodels 
            WHERE id = $1 AND aas_id = $2
            "#,
        )
        .bind(submodel_id)
        .bind(aas_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        match row {
            Some(row) => {
                let submodel_json: serde_json::Value = row.try_get("submodel_json")
                    .map_err(|e| ServerError::Storage(e.to_string()))?;
                let submodel: Submodel = serde_json::from_value(submodel_json)?;
                Ok(submodel)
            }
            None => Err(ServerError::SubmodelNotFound(submodel_id.to_string())),
        }
    }

    async fn create_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        // AAS 존재 확인
        self.get_aas(aas_id).await?;

        let submodel_id = submodel.identifiable.identification.id.clone();
        let id_short = submodel.identifiable.referable.id_short.clone();
        let submodel_json = serde_json::to_value(&submodel)?;

        sqlx::query(
            r#"
            INSERT INTO aas_submodels (id, aas_id, id_short, submodel_json)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(&submodel_id)
        .bind(aas_id)
        .bind(&id_short)
        .bind(&submodel_json)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        log::info!("Created Submodel: {} for AAS: {}", submodel_id, aas_id);
        Ok(())
    }

    async fn update_submodel(&self, aas_id: &str, submodel: Submodel) -> Result<(), ServerError> {
        let submodel_id = submodel.identifiable.identification.id.clone();
        let id_short = submodel.identifiable.referable.id_short.clone();
        let submodel_json = serde_json::to_value(&submodel)?;

        let result = sqlx::query(
            r#"
            UPDATE aas_submodels
            SET id_short = $3, submodel_json = $4, updated_at = CURRENT_TIMESTAMP
            WHERE id = $1 AND aas_id = $2
            "#,
        )
        .bind(&submodel_id)
        .bind(aas_id)
        .bind(&id_short)
        .bind(&submodel_json)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(ServerError::SubmodelNotFound(submodel_id));
        }

        log::info!("Updated Submodel: {} for AAS: {}", submodel_id, aas_id);
        Ok(())
    }

    async fn delete_submodel(&self, aas_id: &str, submodel_id: &str) -> Result<(), ServerError> {
        let result = sqlx::query(
            r#"
            DELETE FROM aas_submodels WHERE id = $1 AND aas_id = $2
            "#,
        )
        .bind(submodel_id)
        .bind(aas_id)
        .execute(&self.pool)
        .await
        .map_err(|e| ServerError::Storage(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(ServerError::SubmodelNotFound(submodel_id.to_string()));
        }

        log::info!("Deleted Submodel: {} from AAS: {}", submodel_id, aas_id);
        Ok(())
    }

    async fn get_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<SubmodelElement, ServerError> {
        let submodel = self.get_submodel(aas_id, submodel_id).await?;

        if let Some(elements) = submodel.submodel_elements {
            for element in elements {
                let id_short = match &element {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };

                if id_short == Some(element_id_short) {
                    return Ok(element);
                }
            }
        }

        Err(ServerError::SubmodelElementNotFound(element_id_short.to_string()))
    }

    async fn create_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;
        submodel.add_element(element);
        self.update_submodel(aas_id, submodel).await
    }

    async fn update_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
        element: SubmodelElement,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;

        if let Some(elements) = &mut submodel.submodel_elements {
            for (idx, e) in elements.iter().enumerate() {
                let id_short = match e {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };

                if id_short == Some(element_id_short) {
                    elements[idx] = element;
                    return self.update_submodel(aas_id, submodel).await;
                }
            }
        }

        Err(ServerError::SubmodelElementNotFound(element_id_short.to_string()))
    }

    async fn delete_submodel_element(
        &self,
        aas_id: &str,
        submodel_id: &str,
        element_id_short: &str,
    ) -> Result<(), ServerError> {
        let mut submodel = self.get_submodel(aas_id, submodel_id).await?;

        if let Some(elements) = &mut submodel.submodel_elements {
            elements.retain(|e| {
                let id_short = match e {
                    SubmodelElement::Property(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::MultiLanguageProperty(p) => p.referable.id_short.as_deref(),
                    SubmodelElement::Range(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::Blob(b) => b.referable.id_short.as_deref(),
                    SubmodelElement::File(f) => f.referable.id_short.as_deref(),
                    SubmodelElement::ReferenceElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::RelationshipElement(r) => r.referable.id_short.as_deref(),
                    SubmodelElement::SubmodelElementCollection(c) => {
                        c.referable.id_short.as_deref()
                    }
                    SubmodelElement::SubmodelElementList(l) => l.referable.id_short.as_deref(),
                    SubmodelElement::Entity(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Event(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::BasicEventElement(e) => e.referable.id_short.as_deref(),
                    SubmodelElement::Operation(o) => o.referable.id_short.as_deref(),
                    SubmodelElement::Capability(c) => c.referable.id_short.as_deref(),
                    SubmodelElement::AnnotatedRelationshipElement(a) => {
                        a.relationship.referable.id_short.as_deref()
                    }
                };
                id_short != Some(element_id_short)
            });
        }

        self.update_submodel(aas_id, submodel).await
    }
}

