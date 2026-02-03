# 환경 변수 설정 가이드

이 문서는 AAS 시스템의 환경 변수 설정 방법을 설명합니다.

## 필수 환경 변수

### DATABASE_URL
AAS Registry를 위한 기본 데이터베이스 연결 문자열입니다.

```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost/postgres"
```

## 선택적 환경 변수

### UMATI_DATABASE_URL
umati 기계 데이터를 가져올 데이터베이스 연결 문자열입니다. 설정하지 않으면 umati 기능이 비활성화됩니다.

```bash
export UMATI_DATABASE_URL="postgresql://postgres:postgres@localhost/umati"
```

umati 데이터베이스는 다음 테이블을 가질 수 있습니다:
- `umati_machines`: 기계 정보 (id, name, machine_type, manufacturer, serial_number, model)
- `umati_sensors`: 센서 정보 (id, machine_id, name, sensor_type, unit)
- `umati_measurements`: 측정 데이터 (id, sensor_id, value, timestamp)

스키마가 없으면 자동으로 생성됩니다.

### FOCAS_DATABASE_URL
AAS로 변환된 데이터를 저장할 focas_db 연결 문자열입니다. 설정하지 않으면 focas_db 기능이 비활성화됩니다.

```bash
export FOCAS_DATABASE_URL="postgresql://postgres:postgres@localhost/focas_db"
```

focas_db에는 다음 테이블이 자동으로 생성됩니다:
- `aas_shells`: AAS Shell 메타데이터
- `aas_submodels`: Submodel 메타데이터

### RUST_LOG
로그 레벨을 설정합니다.

```bash
export RUST_LOG="info"  # debug, info, warn, error 중 선택
```

## 설정 예제

### 기본 설정 (umati/focas 없음)
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost/postgres"
export RUST_LOG="info"
```

### 전체 기능 활성화
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost/postgres"
export UMATI_DATABASE_URL="postgresql://postgres:postgres@localhost/umati"
export FOCAS_DATABASE_URL="postgresql://postgres:postgres@localhost/focas_db"
export RUST_LOG="info"
```

## 데이터베이스 생성

PostgreSQL에서 필요한 데이터베이스를 생성합니다:

```sql
-- AAS Registry (필수)
CREATE DATABASE postgres;  -- 또는 기존 데이터베이스 사용

-- umati (선택)
CREATE DATABASE umati;

-- focas_db (선택)
CREATE DATABASE focas_db;
```

## 실행

환경 변수를 설정한 후 서버를 실행합니다:

```bash
cargo run --bin aas-api
```

서버는 `http://0.0.0.0:8080`에서 실행됩니다.

## 웹 UI 사용

웹 브라우저에서 `http://localhost:8080`으로 접속하면:
- **Registry 탭**: AAS Registry의 AAS 목록
- **umati 탭**: umati 데이터베이스의 기계 목록 (UMATI_DATABASE_URL 설정 시)
- **focas_db 탭**: focas_db의 AAS 목록 (FOCAS_DATABASE_URL 설정 시)
- **Sync umati 버튼**: umati 데이터를 AAS로 변환하여 focas_db에 저장
