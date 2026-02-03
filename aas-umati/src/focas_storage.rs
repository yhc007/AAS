use crate::error::{UmatiError, Result};
use crate::sync::AasStorage;
use aas_core::{AssetAdministrationShell, Submodel};
use async_trait::async_trait;
use sqlx::{PgPool, Row};

/// focas_db용 AAS 저장소 어댑터
#[derive(Clone)]
pub struct FocasAasStorage {
    pool: PgPool,
}

impl FocasAasStorage {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    pub async fn init_schema(&self) -> Result<()> {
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
        .await?;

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
        .await?;

        // 인덱스 생성
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_shells_id_short ON aas_shells(id_short)
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_aas_submodels_aas_id ON aas_submodels(aas_id)
            "#,
        )
        .execute(&self.pool)
        .await?;

        log::info!("focas_db AAS schema initialized successfully");
        Ok(())
    }

    pub async fn list_aas(&self) -> Result<Vec<AssetAdministrationShell>> {
        let rows = sqlx::query(
            r#"
            SELECT shell_json FROM aas_shells
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut shells = Vec::new();
        for row in rows {
            let shell_json: serde_json::Value = row.try_get("shell_json")
                .map_err(|e| UmatiError::InvalidData(e.to_string()))?;
            let shell: AssetAdministrationShell = serde_json::from_value(shell_json)?;
            shells.push(shell);
        }

        Ok(shells)
    }

    pub async fn get_aas(&self, aas_id: &str) -> Result<AssetAdministrationShell> {
        let row = sqlx::query(
            r#"
            SELECT shell_json FROM aas_shells WHERE id = $1
            "#,
        )
        .bind(aas_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let shell_json: serde_json::Value = row.try_get("shell_json")
                    .map_err(|e| UmatiError::InvalidData(e.to_string()))?;
                let shell: AssetAdministrationShell = serde_json::from_value(shell_json)?;
                Ok(shell)
            }
            None => Err(UmatiError::NotFound(format!("AAS {} not found", aas_id))),
        }
    }

    pub async fn list_submodels(&self, aas_id: &str) -> Result<Vec<Submodel>> {
        let rows = sqlx::query(
            r#"
            SELECT submodel_json FROM aas_submodels
            WHERE aas_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(aas_id)
        .fetch_all(&self.pool)
        .await?;

        let mut submodels = Vec::new();
        for row in rows {
            let submodel_json: serde_json::Value = row.try_get("submodel_json")
                .map_err(|e| UmatiError::InvalidData(e.to_string()))?;
            let submodel: Submodel = serde_json::from_value(submodel_json)?;
            submodels.push(submodel);
        }

        Ok(submodels)
    }
}

#[async_trait]
impl AasStorage for FocasAasStorage {
    async fn save_aas(&self, aas: &AssetAdministrationShell) -> Result<()> {
        let aas_id = &aas.identifiable.identification.id;
        let id_short = aas.identifiable.referable.id_short.as_ref();
        let shell_json = serde_json::to_value(aas)?;

        sqlx::query(
            r#"
            INSERT INTO aas_shells (id, id_short, shell_json)
            VALUES ($1, $2, $3)
            ON CONFLICT (id) DO UPDATE
            SET id_short = EXCLUDED.id_short,
                shell_json = EXCLUDED.shell_json,
                updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(aas_id)
        .bind(id_short)
        .bind(&shell_json)
        .execute(&self.pool)
        .await?;

        log::debug!("Saved AAS: {}", aas_id);
        Ok(())
    }

    async fn save_submodel(&self, aas_id: &str, submodel: &Submodel) -> Result<()> {
        let submodel_id = &submodel.identifiable.identification.id;
        let id_short = submodel.identifiable.referable.id_short.as_ref();
        let submodel_json = serde_json::to_value(submodel)?;

        sqlx::query(
            r#"
            INSERT INTO aas_submodels (id, aas_id, id_short, submodel_json)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (id) DO UPDATE
            SET id_short = EXCLUDED.id_short,
                submodel_json = EXCLUDED.submodel_json,
                updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(submodel_id)
        .bind(aas_id)
        .bind(id_short)
        .bind(&submodel_json)
        .execute(&self.pool)
        .await?;

        log::debug!("Saved Submodel: {} for AAS: {}", submodel_id, aas_id);
        Ok(())
    }
}
