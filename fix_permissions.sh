#!/bin/bash

echo "================================================================"
echo "umati 데이터베이스 권한 설정"
echo "================================================================"
echo ""
echo "PostgreSQL superuser (postgres) 비밀번호가 필요합니다."
echo ""

read -sp "postgres 비밀번호를 입력하세요: " POSTGRES_PASSWORD
echo ""
echo ""

export PGPASSWORD="$POSTGRES_PASSWORD"

echo "권한 설정 중..."

psql -U postgres -h localhost << 'EOSQL'
-- umati 데이터베이스 권한
GRANT ALL PRIVILEGES ON DATABASE umati TO focas_user;

\c umati

-- 모든 테이블 소유자 변경
ALTER TABLE IF EXISTS umati_machines OWNER TO focas_user;
ALTER TABLE IF EXISTS umati_sensors OWNER TO focas_user;
ALTER TABLE IF EXISTS umati_measurements OWNER TO focas_user;

-- 스키마 권한
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO focas_user;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO focas_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TABLES TO focas_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON SEQUENCES TO focas_user;

SELECT '✓ 권한 설정 완료' as status;
EOSQL

if [ $? -eq 0 ]; then
    echo ""
    echo "================================================================"
    echo "✓ 권한 설정 성공!"
    echo "================================================================"
    echo ""
    echo "이제 다음 명령을 실행하세요:"
    echo "  ./migrate_cnc_to_umati.sh"
    echo ""
else
    echo ""
    echo "✗ 권한 설정 실패"
    echo ""
    echo "비밀번호가 올바른지 확인하세요."
    echo ""
fi

unset PGPASSWORD
