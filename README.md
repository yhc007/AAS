# Rust 기반 Asset Administration Shell (AAS)

Rust로 구현한 Asset Administration Shell 서버입니다. OPC UA 서버와 통합하여 OPC UA 노드를 AAS Submodel로 매핑할 수 있습니다.

## 기능

- **AAS Core**: AAS 메타모델 구현
- **AAS Registry**: PostgreSQL 기반 AAS 등록 및 검색
- **AAS Server**: AAS 데이터 제공 및 관리
- **OPC UA Connector**: OPC UA 서버와의 통합 및 노드 매핑
- **umati Connector**: umati 데이터베이스 연동 및 AAS 변환
- **focas_db Storage**: AAS 데이터 영구 저장소
- **REST API**: Actix Web 기반 RESTful API
- **AASX 지원**: AASX 파일 읽기/쓰기
- **웹 UI**: AAS 브라우저 및 umati 데이터 동기화 인터페이스

## 프로젝트 구조

```
AAS/
├── Cargo.toml          # Workspace 설정
├── aas-core/           # AAS 메타모델
├── aas-registry/       # AAS Registry
├── aas-server/         # AAS Server
├── aas-opcua/          # OPC UA Connector
├── aas-umati/          # umati Connector 및 focas_db Storage
├── aas-api/            # REST API 서버
├── aas-aasx/           # AASX 파일 지원
└── aas-cli/            # CLI 도구
```

## 빌드

```bash
cargo build --release
```

## 실행

```bash
cargo run --bin aas-api
```

서버는 기본적으로 `http://0.0.0.0:8080`에서 실행됩니다.

## 환경 변수

- `DATABASE_URL`: AAS Registry 데이터베이스 연결 문자열 (기본값: `postgresql://postgres:postgres@localhost/postgres`)
- `UMATI_DATABASE_URL`: umati 데이터베이스 연결 문자열 (선택사항)
- `FOCAS_DATABASE_URL`: focas_db 연결 문자열 (선택사항)
- `RUST_LOG`: 로그 레벨 (기본값: `info`)

## API 엔드포인트

### Registry

- `GET /api/aas` - 모든 AAS 목록 조회
- `POST /api/aas` - AAS 등록
- `GET /api/aas/{aas_id}` - 특정 AAS 조회
- `PUT /api/aas/{aas_id}` - AAS 업데이트
- `DELETE /api/aas/{aas_id}` - AAS 삭제
- `GET /api/aas/search?q={query}` - AAS 검색

### Shells

- `GET /shells/{aas_id}` - AAS Shell 조회
- `PUT /shells/{aas_id}` - AAS Shell 업데이트
- `DELETE /shells/{aas_id}` - AAS Shell 삭제
- `GET /shells/{aas_id}/submodels` - Submodel 목록 조회
- `POST /shells/{aas_id}/submodels` - Submodel 생성
- `GET /shells/{aas_id}/submodels/{submodel_id}` - Submodel 조회
- `PUT /shells/{aas_id}/submodels/{submodel_id}` - Submodel 업데이트
- `DELETE /shells/{aas_id}/submodels/{submodel_id}` - Submodel 삭제
- `GET /shells/{aas_id}/submodels/{submodel_id}/submodel-elements` - SubmodelElement 목록

### umati

- `GET /umati/machines` - umati 기계 목록 조회
- `GET /umati/machines/{machine_id}` - 특정 기계 조회
- `POST /umati/sync` - umati 데이터를 AAS로 변환하여 focas_db에 저장

### focas_db

- `GET /focas/aas` - focas_db의 AAS 목록 조회
- `GET /focas/aas/{aas_id}` - focas_db의 특정 AAS 조회
- `GET /focas/aas/{aas_id}/submodels` - focas_db의 Submodel 목록 조회
- `POST /shells/{aas_id}/submodels/{submodel_id}/submodel-elements` - SubmodelElement 생성
- `GET /shells/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}` - SubmodelElement 조회
- `PUT /shells/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}` - SubmodelElement 업데이트
- `DELETE /shells/{aas_id}/submodels/{submodel_id}/submodel-elements/{element_id_short}` - SubmodelElement 삭제

### OPC UA

- `POST /opcua/connect` - OPC UA 서버 연결
- `GET /opcua/mappings` - OPC UA 매핑 목록
- `POST /opcua/mappings` - OPC UA 매핑 생성
- `DELETE /opcua/mappings/{mapping_id}` - OPC UA 매핑 삭제

## OPC UA 통합

OPC UA 서버의 노드를 AAS Submodel로 매핑할 수 있습니다. 매핑을 생성하면 OPC UA 노드의 값이 주기적으로 AAS SubmodelElement로 동기화됩니다.

## 웹 브라우저

AAS 프로젝트는 내장된 웹 기반 AAS 브라우저를 제공합니다. 이 브라우저를 통해 AAS 인스턴스를 쉽게 탐색하고 관리할 수 있습니다.

### 브라우저 기능

- **AAS 레지스트리 탐색**: 등록된 모든 AAS 인스턴스 목록 표시
- **AAS 세부 정보**: AAS의 기본 정보, 엔드포인트, 서브모델 표시
- **서브모델 브라우징**: 서브모델의 속성 및 값 검사
- **속성 상세보기**: 속성의 값, 유형, 메타데이터 확인
- **실시간 검색**: AAS ID로 빠른 검색 기능

### 브라우저 실행

```bash
# AAS API 서버 실행
cargo run --bin aas-api

# 웹 브라우저에서 접속
# http://localhost:8080
```

브라우저는 AAS API와 통합되어 있어 실시간으로 데이터를 표시하며, 검색 및 필터링 기능을 제공합니다.

## 데이터베이스 설정

이 프로젝트는 PostgreSQL을 기본 데이터베이스로 사용합니다.

### PostgreSQL 설정

1. PostgreSQL 설치 및 실행
2. **자동 설정 (권장)**:
   - 서버는 자동으로 PostgreSQL의 기본 `postgres` 데이터베이스를 사용합니다
   - 별도의 데이터베이스 생성이나 환경변수 설정이 필요하지 않습니다
   - 테이블은 자동으로 생성됩니다

3. **사용자 정의 데이터베이스 (선택사항)**:
```sql
CREATE DATABASE aas_registry;
```

환경변수로 지정:
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost/aas_registry"
```

### 테스트용 데이터베이스

테스트 실행을 위해서는 별도의 테스트 데이터베이스를 생성하세요:
```sql
CREATE DATABASE aas_test;
```

그리고 테스트 실행 시:
```bash
export TEST_DATABASE_URL="postgresql://postgres:postgres@localhost/aas_test"
cargo test
```

### 이전 SQLite 지원

프로젝트는 SQLite도 지원하지만, 프로덕션 환경에서는 PostgreSQL을 권장합니다. SQLite를 사용하려면 `Cargo.toml`에서 sqlx features를 조정하세요.

## umati to AAS 변환 워크플로우

1. **umati 데이터베이스 설정**: umati 기계 데이터를 포함하는 PostgreSQL 데이터베이스 준비
2. **환경 변수 설정**: `UMATI_DATABASE_URL`과 `FOCAS_DATABASE_URL` 설정
3. **서버 실행**: `cargo run --bin aas-api`
4. **웹 UI 접속**: http://localhost:8080
5. **데이터 동기화**: "Sync umati" 버튼 클릭하여 umati 데이터를 AAS로 변환
6. **결과 확인**: focas_db 탭에서 변환된 AAS 데이터 확인

자세한 설정 방법은 [ENV_SETUP.md](ENV_SETUP.md)를 참조하세요.

## 라이선스

MIT

