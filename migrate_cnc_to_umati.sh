#!/bin/bash

# focas_db의 cnc_machines를 umati로 마이그레이션
# CSV를 통한 간단한 방법

echo "================================================================"
echo "focas_db cnc_machines → umati 마이그레이션"
echo "================================================================"
echo ""

export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"

# 1. focas_db에서 CSV로 export
echo "1. focas_db에서 데이터 추출 중..."
psql -U focas_user -h localhost -d focas_db -c "\COPY (
    SELECT 
        id,
        machine_name,
        type,
        machine_code,
        nc_id
    FROM cnc_machines 
    WHERE is_active = true
    ORDER BY id
) TO '/tmp/cnc_machines_export.csv' WITH CSV HEADER"

if [ $? -eq 0 ]; then
    MACHINE_COUNT=$(wc -l < /tmp/cnc_machines_export.csv)
    MACHINE_COUNT=$((MACHINE_COUNT - 1))  # 헤더 제외
    echo "   ✓ $MACHINE_COUNT개의 기계 데이터 추출 완료"
else
    echo "   ✗ 데이터 추출 실패"
    exit 1
fi

echo ""
echo "2. umati로 데이터 가져오는 중..."

# 2. umati에 임시 테이블 생성 및 데이터 import
psql -U focas_user -h localhost -d umati << 'EOSQL'
-- 임시 테이블 생성
CREATE TEMP TABLE temp_import (
    id varchar,
    machine_name varchar,
    type varchar,
    machine_code varchar,
    nc_id varchar
);

-- CSV에서 데이터 읽기
\COPY temp_import FROM '/tmp/cnc_machines_export.csv' WITH CSV HEADER

-- umati_machines에 삽입/업데이트
INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
SELECT 
    id,
    machine_name,
    type,
    'FANUC',
    machine_code,
    nc_id
FROM temp_import
ON CONFLICT (id) DO UPDATE
SET name = EXCLUDED.name,
    machine_type = EXCLUDED.machine_type,
    serial_number = EXCLUDED.serial_number,
    model = EXCLUDED.model,
    updated_at = CURRENT_TIMESTAMP;

-- 결과
SELECT '   ✓ ' || COUNT(*) || '개의 기계가 umati에 추가되었습니다.' as result
FROM umati_machines;

EOSQL

# 임시 파일 삭제
rm -f /tmp/cnc_machines_export.csv

echo ""
echo "3. 가져온 기계 목록:"
echo ""
psql -U focas_user -h localhost -d umati -c "
    SELECT 
        id,
        name,
        machine_type,
        model
    FROM umati_machines 
    ORDER BY id
    LIMIT 10;
"

TOTAL=$(psql -U focas_user -h localhost -d umati -t -c "SELECT COUNT(*) FROM umati_machines;")
echo ""
echo "   총 $TOTAL개의 기계"
echo ""

unset PGPASSWORD

echo "================================================================"
echo "✓ 마이그레이션 완료!"
echo "================================================================"
echo ""
echo "다음 단계:"
echo ""
echo "  1. 웹 브라우저에서 접속:"
echo "     http://192.168.10.30:8080"
echo ""
echo "  2. 'umati' 탭 클릭"
echo "     → CNC 기계 목록 확인"
echo ""
echo "  3. 'Sync umati' 버튼 클릭"
echo "     → umati 데이터를 AAS 형식으로 자동 변환"
echo ""
echo "  4. 'focas_db' 탭 클릭"
echo "     → 변환된 AAS 데이터 확인"
echo ""
