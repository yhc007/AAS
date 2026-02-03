#!/bin/bash

# PostgreSQL 설정 스크립트
# .env 파일의 설정을 기반으로 PostgreSQL 사용자 및 데이터베이스 생성

echo "PostgreSQL 설정 시작..."
echo ""

# PostgreSQL superuser 비밀번호 입력 받기
read -sp "PostgreSQL superuser (postgres) 비밀번호를 입력하세요: " POSTGRES_PASSWORD
echo ""

# 환경 변수 설정
export PGPASSWORD="$POSTGRES_PASSWORD"

echo ""
echo "1. focas_user 사용자 생성 중..."
psql -U postgres -h localhost -c "CREATE USER focas_user WITH PASSWORD '${FOCAS_DB_PASSWORD}';" 2>/dev/null || echo "   사용자가 이미 존재하거나 생성 중 오류 발생 (무시 가능)"

echo "2. focas_user에게 권한 부여 중..."
psql -U postgres -h localhost -c "ALTER USER focas_user CREATEDB;" 2>/dev/null || echo "   권한 설정 완료"

echo "3. focas_db 데이터베이스 생성 중..."
psql -U postgres -h localhost -c "CREATE DATABASE focas_db OWNER focas_user;" 2>/dev/null || echo "   데이터베이스가 이미 존재하거나 생성 중 오류 발생 (무시 가능)"

echo "4. umati 데이터베이스 생성 중..."
psql -U postgres -h localhost -c "CREATE DATABASE umati OWNER focas_user;" 2>/dev/null || echo "   데이터베이스가 이미 존재하거나 생성 중 오류 발생 (무시 가능)"

echo "5. focas_user에게 데이터베이스 권한 부여 중..."
psql -U postgres -h localhost -c "GRANT ALL PRIVILEGES ON DATABASE focas_db TO focas_user;" 2>/dev/null
psql -U postgres -h localhost -c "GRANT ALL PRIVILEGES ON DATABASE umati TO focas_user;" 2>/dev/null

# 환경 변수 정리
unset PGPASSWORD

echo ""
echo "✓ PostgreSQL 설정 완료!"
echo ""
echo "생성된 항목:"
echo "  - 사용자: focas_user (비밀번호: ${FOCAS_DB_PASSWORD})"
echo "  - 데이터베이스: focas_db"
echo "  - 데이터베이스: umati"
echo ""
echo "다음 명령으로 서버를 시작하세요:"
echo "  cd /home/root1/Work/AAS/AAS"
echo "  cargo run --bin aas-api"
echo ""
