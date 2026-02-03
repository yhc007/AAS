#!/bin/bash

# CNC 기계에 센서 데이터 추가
# 각 기계에 기본 센서 추가: 상태, NC 연결 정보

echo "================================================================"
echo "CNC 기계에 센서 데이터 추가"
echo "================================================================"
echo ""

export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"

echo "1. 기계 목록 확인 중..."
MACHINE_COUNT=$(psql -U focas_user -h localhost -d umati -t -c "SELECT COUNT(*) FROM umati_machines;")
echo "   → umati에 $MACHINE_COUNT개의 기계 존재"
echo ""

echo "2. 각 기계에 센서 추가 중..."

psql -U focas_user -h localhost -d umati << 'EOSQL'
-- 각 기계에 센서 추가
INSERT INTO umati_sensors (id, machine_id, name, sensor_type, unit)
SELECT 
    m.id || '_status' as id,
    m.id as machine_id,
    'Machine Status' as name,
    'Status' as sensor_type,
    'status' as unit
FROM umati_machines m
ON CONFLICT (id) DO NOTHING;

INSERT INTO umati_sensors (id, machine_id, name, sensor_type, unit)
SELECT 
    m.id || '_connection' as id,
    m.id as machine_id,
    'Connection Status' as name,
    'Connection' as sensor_type,
    'status' as unit
FROM umati_machines m
ON CONFLICT (id) DO NOTHING;

-- 결과 확인
SELECT '   ✓ ' || COUNT(*) || '개의 센서가 추가되었습니다.' as result
FROM umati_sensors;

EOSQL

echo ""
echo "3. 각 센서에 측정값 추가 중..."

psql -U focas_user -h localhost -d umati << 'EOSQL'
-- 상태 센서에 측정값 추가
INSERT INTO umati_measurements (id, sensor_id, value, timestamp)
SELECT 
    s.id || '_' || to_char(CURRENT_TIMESTAMP, 'YYYYMMDDHH24MISS') as id,
    s.id as sensor_id,
    'active' as value,
    CURRENT_TIMESTAMP as timestamp
FROM umati_sensors s
WHERE s.sensor_type = 'Status'
ON CONFLICT (id) DO NOTHING;

-- 연결 센서에 측정값 추가
INSERT INTO umati_measurements (id, sensor_id, value, timestamp)
SELECT 
    s.id || '_' || to_char(CURRENT_TIMESTAMP, 'YYYYMMDDHH24MISS') as id,
    s.id as sensor_id,
    'connected' as value,
    CURRENT_TIMESTAMP as timestamp
FROM umati_sensors s
WHERE s.sensor_type = 'Connection'
ON CONFLICT (id) DO NOTHING;

-- 결과 확인
SELECT '   ✓ ' || COUNT(*) || '개의 측정값이 추가되었습니다.' as result
FROM umati_measurements;

EOSQL

echo ""
echo "4. 최종 통계:"
echo ""

psql -U focas_user -h localhost -d umati << 'EOSQL'
SELECT 
    '기계' as 항목,
    COUNT(*) as 개수
FROM umati_machines
UNION ALL
SELECT 
    '센서' as 항목,
    COUNT(*) as 개수
FROM umati_sensors
UNION ALL
SELECT 
    '측정값' as 항목,
    COUNT(*) as 개수
FROM umati_measurements;

EOSQL

unset PGPASSWORD

echo ""
echo "================================================================"
echo "✓ 센서 데이터 추가 완료!"
echo "================================================================"
echo ""
echo "다음 단계:"
echo "  1. 웹 브라우저에서 http://192.168.10.30:8080 접속"
echo "  2. umati 탭에서 센서 데이터 확인"
echo "  3. 'Sync umati' 버튼 클릭 → AAS + Submodel 생성"
echo "  4. focas_db 탭에서 Submodel 확인"
echo ""
