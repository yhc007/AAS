#!/bin/bash

# focas_db의 cnc_machines를 umati로 간단하게 가져오는 스크립트

echo "================================================================"
echo "focas_db의 cnc_machines를 umati로 가져오기"
echo "================================================================"
echo ""

export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"

# 활성 기계 개수 확인
echo "1. focas_db의 활성 기계 확인 중..."
ACTIVE_COUNT=$(psql -U focas_user -h localhost -d focas_db -t -c "SELECT COUNT(*) FROM cnc_machines WHERE is_active = true;")
echo "   ✓ 활성 기계: $ACTIVE_COUNT개"
echo ""

# umati 데이터베이스로 데이터 복사
echo "2. umati로 데이터 복사 중..."

psql -U focas_user -h localhost -d umati << 'EOSQL'
-- cnc_machines 데이터를 임시 테이블로 복사
CREATE TEMP TABLE temp_cnc_machines AS
SELECT 
    id,
    machine_name,
    type,
    machine_code,
    nc_id,
    nc_host,
    nc_port,
    is_active
FROM dblink(
    'dbname=focas_db user=focas_user password=${FOCAS_DB_PASSWORD} host=localhost',
    'SELECT id, machine_name, type, machine_code, nc_id, nc_host, nc_port, is_active 
     FROM cnc_machines 
     WHERE is_active = true 
     ORDER BY id'
) AS cnc(
    id varchar,
    machine_name varchar,
    type varchar,
    machine_code varchar,
    nc_id varchar,
    nc_host varchar,
    nc_port integer,
    is_active boolean
);

-- umati_machines에 삽입
INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
SELECT 
    id,
    machine_name,
    type,
    'FANUC',
    machine_code,
    nc_id
FROM temp_cnc_machines
ON CONFLICT (id) DO UPDATE
SET name = EXCLUDED.name,
    machine_type = EXCLUDED.machine_type,
    manufacturer = EXCLUDED.manufacturer,
    serial_number = EXCLUDED.serial_number,
    model = EXCLUDED.model,
    updated_at = CURRENT_TIMESTAMP;

-- 결과 표시
SELECT '   ✓ ' || COUNT(*) || '개의 기계를 umati로 가져왔습니다.' as result
FROM umati_machines;

EOSQL

echo ""
echo "3. 가져온 기계 목록:"
psql -U focas_user -h localhost -d umati -c "
    SELECT id, name, machine_type, model 
    FROM umati_machines 
    ORDER BY id;
"

unset PGPASSWORD

echo ""
echo "================================================================"
echo "완료!"
echo "================================================================"
echo ""
echo "다음 단계:"
echo "  1. 웹 브라우저에서 http://192.168.10.30:8080 접속"
echo "  2. umati 탭 클릭 → 가져온 기계 확인"
echo "  3. 'Sync umati' 버튼 클릭 → AAS로 자동 변환"
echo "  4. focas_db 탭 클릭 → 변환된 AAS 확인"
echo ""
