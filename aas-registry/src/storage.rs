use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, SqlitePool, Row};
use crate::error::RegistryError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AasDescriptor {
    pub id: String,
    pub id_short: Option<String>,
    pub endpoints: Vec<Endpoint>,
    pub asset_kind: Option<String>,
    pub global_asset_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub interface: String,
    pub protocol_information: ProtocolInformation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolInformation {
    pub href: String,
    pub endpoint_protocol: String,
    pub endpoint_protocol_version: Option<String>,
    pub subprotocol: Option<String>,
    pub subprotocol_body: Option<String>,
    pub subprotocol_body_encoding: Option<String>,
    pub security_attributes: Option<serde_json::Value>,
}

#[async_trait]
pub trait AasStorage: Send + Sync {
    async fn create_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError>;
    async fn get_aas(&self, aas_id: &str) -> Result<AasDescriptor, RegistryError>;
    async fn list_aas(&self) -> Result<Vec<AasDescriptor>, RegistryError>;
    async fn update_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError>;
    async fn delete_aas(&self, aas_id: &str) -> Result<(), RegistryError>;
    async fn search_aas(&self, query: &str) -> Result<Vec<AasDescriptor>, RegistryError>;
}

pub struct SqliteAasStorage {
    pool: SqlitePool,
}

impl SqliteAasStorage {
    pub async fn new(database_url: &str) -> Result<Self, RegistryError> {
        let pool = SqlitePool::connect(database_url).await?;
        
        // 테이블 생성
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS aas_registry (
                id TEXT PRIMARY KEY,
                id_short TEXT,
                descriptor_json TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await?;
        
        // 인덱스 생성
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_id_short ON aas_registry(id_short)
            "#,
        )
        .execute(&pool)
        .await?;
        
        Ok(Self { pool })
    }
    
    pub async fn init_schema(&self) -> Result<(), RegistryError> {
        // 이미 new()에서 생성하지만 명시적으로 호출 가능
        Ok(())
    }
}

#[async_trait]
impl AasStorage for SqliteAasStorage {
    async fn create_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError> {
        let descriptor_json = serde_json::to_string(descriptor)?;
        
        sqlx::query(
            r#"
            INSERT INTO aas_registry (id, id_short, descriptor_json)
            VALUES (?1, ?2, ?3)
            "#,
        )
        .bind(&descriptor.id)
        .bind(&descriptor.id_short)
        .bind(&descriptor_json)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    async fn get_aas(&self, aas_id: &str) -> Result<AasDescriptor, RegistryError> {
        let row = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry WHERE id = ?1
            "#,
        )
        .bind(aas_id)
        .fetch_optional(&self.pool)
        .await?;
        
        match row {
            Some(row) => {
                let json_str: String = row.get(0);
                let descriptor: AasDescriptor = serde_json::from_str(&json_str)?;
                Ok(descriptor)
            }
            None => Err(RegistryError::NotFound(aas_id.to_string())),
        }
    }
    
    async fn list_aas(&self) -> Result<Vec<AasDescriptor>, RegistryError> {
        let rows = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        
        let mut descriptors = Vec::new();
        for row in rows {
            let json_str: String = row.get(0);
            let descriptor: AasDescriptor = serde_json::from_str(&json_str)?;
            descriptors.push(descriptor);
        }
        
        Ok(descriptors)
    }
    
    async fn update_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError> {
        let descriptor_json = serde_json::to_string(descriptor)?;
        
        let result = sqlx::query(
            r#"
            UPDATE aas_registry 
            SET id_short = ?1, descriptor_json = ?2, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?3
            "#,
        )
        .bind(&descriptor.id_short)
        .bind(&descriptor_json)
        .bind(&descriptor.id)
        .execute(&self.pool)
        .await?;
        
        if result.rows_affected() == 0 {
            return Err(RegistryError::NotFound(descriptor.id.clone()));
        }
        
        Ok(())
    }
    
    async fn delete_aas(&self, aas_id: &str) -> Result<(), RegistryError> {
        let result = sqlx::query(
            r#"
            DELETE FROM aas_registry WHERE id = ?1
            "#,
        )
        .bind(aas_id)
        .execute(&self.pool)
        .await?;
        
        if result.rows_affected() == 0 {
            return Err(RegistryError::NotFound(aas_id.to_string()));
        }
        
        Ok(())
    }
    
    async fn search_aas(&self, query: &str) -> Result<Vec<AasDescriptor>, RegistryError> {
        let search_pattern = format!("%{}%", query);
        let rows = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry
            WHERE id LIKE ?1 OR id_short LIKE ?1 OR descriptor_json LIKE ?1
            ORDER BY created_at DESC
            "#,
        )
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await?;
        
        let mut descriptors = Vec::new();
        for row in rows {
            let json_str: String = row.get(0);
            let descriptor: AasDescriptor = serde_json::from_str(&json_str)?;
            descriptors.push(descriptor);
        }
        
        Ok(descriptors)
    }
}

pub struct PostgresAasStorage {
    pool: PgPool,
}

impl PostgresAasStorage {
    pub async fn new(database_url: &str) -> Result<Self, RegistryError> {
        let pool = PgPool::connect(database_url).await?;

        // 테이블 생성
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS aas_registry (
                id TEXT PRIMARY KEY,
                id_short TEXT,
                descriptor_json JSONB NOT NULL,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await?;

        // 인덱스 생성
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_id_short ON aas_registry(id_short)
            "#,
        )
        .execute(&pool)
        .await?;

        Ok(Self { pool })
    }

    pub async fn init_schema(&self) -> Result<(), RegistryError> {
        // 이미 new()에서 생성하지만 명시적으로 호출 가능
        Ok(())
    }

    pub async fn cleanup_test_data(&self) -> Result<(), RegistryError> {
        sqlx::query("DELETE FROM aas_registry")
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[async_trait]
impl AasStorage for PostgresAasStorage {
    async fn create_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError> {
        let descriptor_json = serde_json::to_value(descriptor)?;

        sqlx::query(
            r#"
            INSERT INTO aas_registry (id, id_short, descriptor_json)
            VALUES ($1, $2, $3)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(&descriptor.id)
        .bind(&descriptor.id_short)
        .bind(&descriptor_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_aas(&self, aas_id: &str) -> Result<AasDescriptor, RegistryError> {
        let row = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry WHERE id = $1
            "#,
        )
        .bind(aas_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let descriptor_json: serde_json::Value = row.get(0);
                let descriptor: AasDescriptor = serde_json::from_value(descriptor_json)?;
                Ok(descriptor)
            }
            None => Err(RegistryError::NotFound(aas_id.to_string())),
        }
    }

    async fn list_aas(&self) -> Result<Vec<AasDescriptor>, RegistryError> {
        let rows = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry ORDER BY created_at
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut descriptors = Vec::new();
        for row in rows {
            let descriptor_json: serde_json::Value = row.get(0);
            let descriptor: AasDescriptor = serde_json::from_value(descriptor_json)?;
            descriptors.push(descriptor);
        }

        Ok(descriptors)
    }

    async fn update_aas(&self, descriptor: &AasDescriptor) -> Result<(), RegistryError> {
        let descriptor_json = serde_json::to_value(descriptor)?;

        let result = sqlx::query(
            r#"
            UPDATE aas_registry
            SET id_short = $2, descriptor_json = $3, updated_at = CURRENT_TIMESTAMP
            WHERE id = $1
            "#,
        )
        .bind(&descriptor.id)
        .bind(&descriptor.id_short)
        .bind(&descriptor_json)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RegistryError::NotFound(descriptor.id.clone()));
        }

        Ok(())
    }

    async fn delete_aas(&self, aas_id: &str) -> Result<(), RegistryError> {
        let result = sqlx::query(
            r#"
            DELETE FROM aas_registry WHERE id = $1
            "#,
        )
        .bind(aas_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(RegistryError::NotFound(aas_id.to_string()));
        }

        Ok(())
    }

    async fn search_aas(&self, query: &str) -> Result<Vec<AasDescriptor>, RegistryError> {
        let search_pattern = format!("%{}%", query);

        let rows = sqlx::query(
            r#"
            SELECT descriptor_json FROM aas_registry
            WHERE id ILIKE $1 OR id_short ILIKE $1
            ORDER BY created_at
            "#,
        )
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await?;

        let mut descriptors = Vec::new();
        for row in rows {
            let descriptor_json: serde_json::Value = row.get(0);
            let descriptor: AasDescriptor = serde_json::from_value(descriptor_json)?;
            descriptors.push(descriptor);
        }

        Ok(descriptors)
    }
}

