# AAS 시스템 설정 가이드

이 가이드는 .env 파일의 설정을 기반으로 시스템을 설정하는 방법을 설명합니다.

## 현재 .env 설정

```bash
DATABASE_URL=postgres://focas_user:${FOCAS_DB_PASSWORD}@localhost/focas_db
UMATI_DATABASE_URL=postgres://focas_user:${FOCAS_DB_PASSWORD}@localhost/umati
FOCAS_DATABASE_URL=postgres://focas_user:${FOCAS_DB_PASSWORD}@localhost/focas_db
RUST_LOG=info
```

## 빠른 설정 (권장)

### 1단계: PostgreSQL 설정 스크립트 실행

```bash
cd /home/root1/Work/AAS/AAS
./setup_postgres.sh
```

스크립트가 자동으로:
- `focas_user` 사용자 생성 (비밀번호: `${FOCAS_DB_PASSWORD}`)
- `focas_db` 데이터베이스 생성
- `umati` 데이터베이스 생성
- 필요한 권한 부여

### 2단계: AAS 서버 시작

```bash
cargo run --bin aas-api
```

.env 파일이 자동으로 로드되어 설정이 적용됩니다.

### 3단계: 테스트 데이터 추가 (선택사항)

```bash
# PostgreSQL에 focas_user로 접속
export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"
psql -U focas_user -h localhost -d umati -f setup_test_data.sql
unset PGPASSWORD
```

### 4단계: 웹 브라우저로 접속

`http://192.168.10.30:8080` 또는 `http://localhost:8080`

## 수동 설정

PostgreSQL superuser 비밀번호를 알고 있다면:

```bash
# PostgreSQL superuser로 접속
psql -U postgres -h localhost

# 다음 명령 실행:
CREATE USER focas_user WITH PASSWORD '${FOCAS_DB_PASSWORD}';
ALTER USER focas_user CREATEDB;
CREATE DATABASE focas_db OWNER focas_user;
CREATE DATABASE umati OWNER focas_user;
GRANT ALL PRIVILEGES ON DATABASE focas_db TO focas_user;
GRANT ALL PRIVILEGES ON DATABASE umati TO focas_user;
\q
```

## 다른 PostgreSQL 설정을 사용하는 경우

.env 파일을 수정하세요:

```bash
# 예: 다른 사용자/비밀번호/호스트를 사용하는 경우
DATABASE_URL=postgres://YOUR_USER:YOUR_PASSWORD@YOUR_HOST/focas_db
UMATI_DATABASE_URL=postgres://YOUR_USER:YOUR_PASSWORD@YOUR_HOST/umati
FOCAS_DATABASE_URL=postgres://YOUR_USER:YOUR_PASSWORD@YOUR_HOST/focas_db
```

## 문제 해결

### PostgreSQL 접속 오류

```bash
psql: error: FATAL: password authentication failed
```

**해결책**: PostgreSQL 비밀번호가 올바른지 확인하거나 `~/.pgpass` 파일 설정

### umati 데이터베이스가 없음

```bash
Failed to connect to umati database: database "umati" does not exist
```

**해결책**: `setup_postgres.sh` 스크립트를 실행하거나 수동으로 생성

### 권한 오류

```bash
ERROR: permission denied for database
```

**해결책**: focas_user에게 권한 부여
```sql
GRANT ALL PRIVILEGES ON DATABASE focas_db TO focas_user;
GRANT ALL PRIVILEGES ON DATABASE umati TO focas_user;
```

## 웹 UI 사용법

1. **Registry 탭**: AAS Registry의 기본 AAS 목록
2. **umati 탭**: umati 데이터베이스의 기계 목록
3. **focas_db 탭**: focas_db에 저장된 AAS 목록

### 데이터 동기화

1. umati 탭에서 기계 목록 확인
2. "Sync umati" 버튼 클릭
3. focas_db 탭에서 변환된 AAS 확인

## API 엔드포인트

- `GET /api/aas` - AAS 목록
- `GET /umati/machines` - umati 기계 목록
- `POST /umati/sync` - umati → focas_db 동기화
- `GET /focas/aas` - focas_db AAS 목록

더 자세한 내용은 README.md를 참조하세요.
