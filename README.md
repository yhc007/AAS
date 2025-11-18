# Rust 기반 Asset Administration Shell (AAS)

Rust로 구현한 Asset Administration Shell 서버입니다. OPC UA 서버와 통합하여 OPC UA 노드를 AAS Submodel로 매핑할 수 있습니다.

## 기능

- **AAS Core**: AAS 메타모델 구현
- **AAS Registry**: SQLite 기반 AAS 등록 및 검색
- **AAS Server**: AAS 데이터 제공 및 관리
- **OPC UA Connector**: OPC UA 서버와의 통합 및 노드 매핑
- **REST API**: Actix Web 기반 RESTful API
- **AASX 지원**: AASX 파일 읽기/쓰기

## 프로젝트 구조

```
AAS/
├── Cargo.toml          # Workspace 설정
├── aas-core/           # AAS 메타모델
├── aas-registry/       # AAS Registry
├── aas-server/         # AAS Server
├── aas-opcua/          # OPC UA Connector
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

- `DATABASE_URL`: 데이터베이스 연결 문자열 (기본값: `sqlite:aas_registry.db`)

## API 엔드포인트

### Registry

- `GET /registry/aas` - 모든 AAS 목록 조회
- `POST /registry/aas` - AAS 등록
- `GET /registry/aas/{aas_id}` - 특정 AAS 조회
- `PUT /registry/aas/{aas_id}` - AAS 업데이트
- `DELETE /registry/aas/{aas_id}` - AAS 삭제
- `GET /registry/aas/search?q={query}` - AAS 검색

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

## 라이선스

MIT

