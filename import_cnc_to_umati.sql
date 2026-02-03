-- focas_db의 cnc_machines를 umati로 가져오는 SQL 스크립트
--
-- 사용법:
--   export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"
--   psql -U focas_user -h localhost -d umati -f import_cnc_to_umati.sql
--

-- 1. cnc_machines 데이터를 umati_machines로 복사
INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
SELECT 
    id,                  -- id
    machine_name,        -- name
    type,                -- machine_type
    'FANUC',             -- manufacturer (기본값)
    machine_code,        -- serial_number
    nc_id                -- model
FROM dblink(
    'dbname=focas_db user=focas_user password=${FOCAS_DB_PASSWORD} host=localhost',
    'SELECT id, machine_name, type, machine_code, nc_id FROM cnc_machines WHERE is_active = true'
) AS cnc(
    id varchar,
    machine_name varchar,
    type varchar,
    machine_code varchar,
    nc_id varchar
)
ON CONFLICT (id) DO UPDATE
SET name = EXCLUDED.name,
    machine_type = EXCLUDED.machine_type,
    manufacturer = EXCLUDED.manufacturer,
    serial_number = EXCLUDED.serial_number,
    model = EXCLUDED.model,
    updated_at = CURRENT_TIMESTAMP;

-- 2. 결과 확인
SELECT COUNT(*) as imported_machines FROM umati_machines;

-- 3. 가져온 기계 목록 표시
SELECT id, name, machine_type, model 
FROM umati_machines 
ORDER BY id;
