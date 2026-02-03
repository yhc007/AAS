use async_trait::async_trait;
use sqlx::{PgPool, Row};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::error::{UmatiError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UmatiMachine {
    pub id: String,
    pub name: String,
    pub machine_type: Option<String>,
    pub manufacturer: Option<String>,
    pub serial_number: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UmatiSensor {
    pub id: String,
    pub machine_id: String,
    pub name: String,
    pub sensor_type: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UmatiMeasurement {
    pub id: String,
    pub sensor_id: String,
    pub value: String,
    pub timestamp: Option<String>,
}

/// Machine status derived from sensor values
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MachineStatus {
    Running,
    Warning,
    Stopped,
    Unknown,
}

impl MachineStatus {
    /// Parse status from sensor value string
    pub fn from_sensor_value(value: &str) -> Self {
        let value_lower = value.to_lowercase();
        if value_lower.contains("running") || value_lower.contains("active") || value_lower.contains("online") {
            MachineStatus::Running
        } else if value_lower.contains("warning") || value_lower.contains("alarm") {
            MachineStatus::Warning
        } else if value_lower.contains("stopped") || value_lower.contains("offline")
            || value_lower.contains("error") || value_lower.contains("disconnected") {
            MachineStatus::Stopped
        } else {
            MachineStatus::Unknown
        }
    }
}

/// Status counts for dashboard summary
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatusCounts {
    pub total: i64,
    pub running: i64,
    pub warning: i64,
    pub stopped: i64,
    pub unknown: i64,
}

/// Machine with its current status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineWithStatus {
    pub id: String,
    pub name: String,
    pub status: MachineStatus,
    pub last_updated: Option<DateTime<Utc>>,
}

/// Alert information for dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineAlert {
    pub id: String,
    pub machine_id: String,
    pub machine_name: String,
    pub alert_type: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

#[async_trait]
pub trait UmatiConnector: Send + Sync {
    async fn list_machines(&self) -> Result<Vec<UmatiMachine>>;
    async fn get_machine(&self, machine_id: &str) -> Result<UmatiMachine>;
    async fn list_sensors(&self, machine_id: &str) -> Result<Vec<UmatiSensor>>;
    async fn get_sensor(&self, sensor_id: &str) -> Result<UmatiSensor>;
    async fn list_measurements(&self, sensor_id: &str) -> Result<Vec<UmatiMeasurement>>;
}

#[derive(Clone)]
pub struct PostgresUmatiConnector {
    pool: PgPool,
}

impl PostgresUmatiConnector {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    pub async fn init_schema(&self) -> Result<()> {
        // umati 테이블이 없는 경우 기본 스키마 생성
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS umati_machines (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                machine_type TEXT,
                manufacturer TEXT,
                serial_number TEXT,
                model TEXT,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS umati_sensors (
                id TEXT PRIMARY KEY,
                machine_id TEXT NOT NULL REFERENCES umati_machines(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                sensor_type TEXT,
                unit TEXT,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS umati_measurements (
                id TEXT PRIMARY KEY,
                sensor_id TEXT NOT NULL REFERENCES umati_sensors(id) ON DELETE CASCADE,
                value TEXT NOT NULL,
                timestamp TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // 인덱스 생성
        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_umati_sensors_machine_id ON umati_sensors(machine_id)
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_umati_measurements_sensor_id ON umati_measurements(sensor_id)
            "#,
        )
        .execute(&self.pool)
        .await?;

        log::info!("umati schema initialized successfully");
        Ok(())
    }

    /// Get status counts for all machines (for dashboard summary)
    pub async fn get_status_counts(&self) -> Result<StatusCounts> {
        // Get all machines and their latest status sensor value
        let rows = sqlx::query(
            r#"
            SELECT
                m.id as machine_id,
                m.name as machine_name,
                (
                    SELECT ms.value
                    FROM umati_sensors s
                    JOIN umati_measurements ms ON s.id = ms.sensor_id
                    WHERE s.machine_id = m.id
                    AND (s.name ILIKE '%status%' OR s.sensor_type ILIKE '%status%')
                    ORDER BY ms.timestamp DESC NULLS LAST
                    LIMIT 1
                ) as status_value
            FROM umati_machines m
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let mut counts = StatusCounts {
            total: rows.len() as i64,
            ..Default::default()
        };

        for row in rows {
            let status_value: Option<String> = row.get("status_value");
            let status = match status_value {
                Some(v) => MachineStatus::from_sensor_value(&v),
                None => MachineStatus::Unknown,
            };

            match status {
                MachineStatus::Running => counts.running += 1,
                MachineStatus::Warning => counts.warning += 1,
                MachineStatus::Stopped => counts.stopped += 1,
                MachineStatus::Unknown => counts.unknown += 1,
            }
        }

        Ok(counts)
    }

    /// Get all machines with their current status
    pub async fn get_machine_statuses(&self) -> Result<Vec<MachineWithStatus>> {
        let rows = sqlx::query(
            r#"
            SELECT
                m.id as machine_id,
                m.name as machine_name,
                (
                    SELECT ms.value
                    FROM umati_sensors s
                    JOIN umati_measurements ms ON s.id = ms.sensor_id
                    WHERE s.machine_id = m.id
                    AND (s.name ILIKE '%status%' OR s.sensor_type ILIKE '%status%')
                    ORDER BY ms.timestamp DESC NULLS LAST
                    LIMIT 1
                ) as status_value,
                (
                    SELECT ms.timestamp
                    FROM umati_sensors s
                    JOIN umati_measurements ms ON s.id = ms.sensor_id
                    WHERE s.machine_id = m.id
                    AND (s.name ILIKE '%status%' OR s.sensor_type ILIKE '%status%')
                    ORDER BY ms.timestamp DESC NULLS LAST
                    LIMIT 1
                ) as last_updated
            FROM umati_machines m
            ORDER BY m.name
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let machines = rows
            .into_iter()
            .map(|row| {
                let status_value: Option<String> = row.get("status_value");
                let last_updated: Option<DateTime<Utc>> = row.get("last_updated");
                let status = match &status_value {
                    Some(v) => MachineStatus::from_sensor_value(v),
                    None => MachineStatus::Unknown,
                };

                MachineWithStatus {
                    id: row.get("machine_id"),
                    name: row.get("machine_name"),
                    status,
                    last_updated,
                }
            })
            .collect();

        Ok(machines)
    }

    /// Get recent alerts (status changes to warning/stopped)
    pub async fn get_recent_alerts(&self, limit: i64) -> Result<Vec<MachineAlert>> {
        // Get recent measurements where status indicates warning or stopped
        let rows = sqlx::query(
            r#"
            SELECT
                ms.id as alert_id,
                m.id as machine_id,
                m.name as machine_name,
                ms.value as status_value,
                ms.timestamp as alert_timestamp
            FROM umati_measurements ms
            JOIN umati_sensors s ON ms.sensor_id = s.id
            JOIN umati_machines m ON s.machine_id = m.id
            WHERE (s.name ILIKE '%status%' OR s.sensor_type ILIKE '%status%')
            AND (
                LOWER(ms.value) LIKE '%warning%'
                OR LOWER(ms.value) LIKE '%alarm%'
                OR LOWER(ms.value) LIKE '%stopped%'
                OR LOWER(ms.value) LIKE '%offline%'
                OR LOWER(ms.value) LIKE '%error%'
                OR LOWER(ms.value) LIKE '%disconnected%'
            )
            ORDER BY ms.timestamp DESC NULLS LAST
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        let alerts = rows
            .into_iter()
            .map(|row| {
                let status_value: String = row.get("status_value");
                let status = MachineStatus::from_sensor_value(&status_value);
                let alert_type = match status {
                    MachineStatus::Warning => "warning",
                    MachineStatus::Stopped => "error",
                    _ => "info",
                }.to_string();

                MachineAlert {
                    id: row.get("alert_id"),
                    machine_id: row.get("machine_id"),
                    machine_name: row.get("machine_name"),
                    alert_type,
                    message: format!("Machine status changed to: {}", status_value),
                    timestamp: row.get::<Option<DateTime<Utc>>, _>("alert_timestamp")
                        .unwrap_or_else(Utc::now),
                }
            })
            .collect();

        Ok(alerts)
    }
}

#[async_trait]
impl UmatiConnector for PostgresUmatiConnector {
    async fn list_machines(&self) -> Result<Vec<UmatiMachine>> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, machine_type, manufacturer, serial_number, model
            FROM umati_machines
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        let machines = rows
            .into_iter()
            .map(|row| UmatiMachine {
                id: row.get("id"),
                name: row.get("name"),
                machine_type: row.get("machine_type"),
                manufacturer: row.get("manufacturer"),
                serial_number: row.get("serial_number"),
                model: row.get("model"),
            })
            .collect();

        Ok(machines)
    }

    async fn get_machine(&self, machine_id: &str) -> Result<UmatiMachine> {
        let row = sqlx::query(
            r#"
            SELECT id, name, machine_type, manufacturer, serial_number, model
            FROM umati_machines
            WHERE id = $1
            "#,
        )
        .bind(machine_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(UmatiMachine {
                id: row.get("id"),
                name: row.get("name"),
                machine_type: row.get("machine_type"),
                manufacturer: row.get("manufacturer"),
                serial_number: row.get("serial_number"),
                model: row.get("model"),
            }),
            None => Err(UmatiError::NotFound(format!("Machine {} not found", machine_id))),
        }
    }

    async fn list_sensors(&self, machine_id: &str) -> Result<Vec<UmatiSensor>> {
        let rows = sqlx::query(
            r#"
            SELECT id, machine_id, name, sensor_type, unit
            FROM umati_sensors
            WHERE machine_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(machine_id)
        .fetch_all(&self.pool)
        .await?;

        let sensors = rows
            .into_iter()
            .map(|row| UmatiSensor {
                id: row.get("id"),
                machine_id: row.get("machine_id"),
                name: row.get("name"),
                sensor_type: row.get("sensor_type"),
                unit: row.get("unit"),
            })
            .collect();

        Ok(sensors)
    }

    async fn get_sensor(&self, sensor_id: &str) -> Result<UmatiSensor> {
        let row = sqlx::query(
            r#"
            SELECT id, machine_id, name, sensor_type, unit
            FROM umati_sensors
            WHERE id = $1
            "#,
        )
        .bind(sensor_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(UmatiSensor {
                id: row.get("id"),
                machine_id: row.get("machine_id"),
                name: row.get("name"),
                sensor_type: row.get("sensor_type"),
                unit: row.get("unit"),
            }),
            None => Err(UmatiError::NotFound(format!("Sensor {} not found", sensor_id))),
        }
    }

    async fn list_measurements(&self, sensor_id: &str) -> Result<Vec<UmatiMeasurement>> {
        let rows = sqlx::query(
            r#"
            SELECT id, sensor_id, value, timestamp::TEXT as timestamp
            FROM umati_measurements
            WHERE sensor_id = $1
            ORDER BY timestamp DESC
            LIMIT 100
            "#,
        )
        .bind(sensor_id)
        .fetch_all(&self.pool)
        .await?;

        let measurements = rows
            .into_iter()
            .map(|row| UmatiMeasurement {
                id: row.get("id"),
                sensor_id: row.get("sensor_id"),
                value: row.get("value"),
                timestamp: row.get("timestamp"),
            })
            .collect();

        Ok(measurements)
    }
}
