# AAS 데이터베이스 스키마 문서

## focas_db 데이터베이스

### 1. aas_shells 테이블 (AAS Shell 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| aas_shells | id | AAS ID | TEXT | NOT NULL | PK | |
| aas_shells | id_short | 짧은 ID | TEXT | NULL | | |
| aas_shells | shell_json | Shell JSON 데이터 | JSONB | NOT NULL | | |
| aas_shells | created_at | 생성 일시 | TIMESTAMP WITH TIME ZONE | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |
| aas_shells | updated_at | 수정 일시 | TIMESTAMP WITH TIME ZONE | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |

**인덱스:**
- `aas_shells_pkey` (PRIMARY KEY): id
- `idx_aas_shells_id_short`: id_short

**설명:**
- Asset Administration Shell의 메인 정보를 저장하는 테이블
- `id`: AAS의 고유 식별자 (예: "umati.machine.MM1001")
- `id_short`: 사람이 읽기 쉬운 짧은 ID (예: "MCT-A 01")
- `shell_json`: AAS의 전체 JSON 데이터를 JSONB 형식으로 저장
- `created_at`: 레코드 생성 시간
- `updated_at`: 레코드 마지막 수정 시간

---

### 2. aas_submodels 테이블 (AAS Submodel 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| aas_submodels | id | Submodel ID | TEXT | NOT NULL | PK | |
| aas_submodels | aas_id | AAS ID | TEXT | NOT NULL | | FK |
| aas_submodels | id_short | 짧은 ID | TEXT | NULL | | |
| aas_submodels | submodel_json | Submodel JSON 데이터 | JSONB | NOT NULL | | |
| aas_submodels | created_at | 생성 일시 | TIMESTAMP WITH TIME ZONE | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |
| aas_submodels | updated_at | 수정 일시 | TIMESTAMP WITH TIME ZONE | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |

**인덱스:**
- `aas_submodels_pkey` (PRIMARY KEY): id
- `idx_aas_submodels_aas_id`: aas_id

**외래키 제약조건:**
- `aas_submodels_aas_id_fkey`: aas_id → aas_shells(id) ON DELETE CASCADE

**설명:**
- AAS의 Submodel 정보를 저장하는 테이블
- `id`: Submodel의 고유 식별자 (예: "umati.sensor.MM1001_status")
- `aas_id`: 이 Submodel이 속한 AAS의 ID (외래키)
- `id_short`: 사람이 읽기 쉬운 짧은 ID (예: "Machine Status")
- `submodel_json`: Submodel의 전체 JSON 데이터를 JSONB 형식으로 저장
- `created_at`: 레코드 생성 시간
- `updated_at`: 레코드 마지막 수정 시간
- ON DELETE CASCADE: 상위 AAS Shell이 삭제되면 관련 Submodel도 자동 삭제

---

## umati 데이터베이스

### 3. umati_machines 테이블 (기계 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| umati_machines | id | 기계 ID | VARCHAR | NOT NULL | PK | |
| umati_machines | name | 기계 이름 | VARCHAR | NULL | | |
| umati_machines | machine_type | 기계 타입 | VARCHAR | NULL | | |
| umati_machines | manufacturer | 제조사 | VARCHAR | NULL | | |
| umati_machines | serial_number | 시리얼 번호 | VARCHAR | NULL | | |
| umati_machines | model | 모델명 | VARCHAR | NULL | | |
| umati_machines | created_at | 생성 일시 | TIMESTAMP | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |
| umati_machines | updated_at | 수정 일시 | TIMESTAMP | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |

**설명:**
- umati 표준 기계 정보를 저장하는 소스 테이블
- AAS로 변환되기 전 원본 기계 데이터 저장
- focas_db의 cnc_machines 테이블에서 데이터를 가져와 저장

---

### 4. umati_sensors 테이블 (센서 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| umati_sensors | id | 센서 ID | VARCHAR | NOT NULL | PK | |
| umati_sensors | machine_id | 기계 ID | VARCHAR | NOT NULL | | FK |
| umati_sensors | name | 센서 이름 | VARCHAR | NULL | | |
| umati_sensors | sensor_type | 센서 타입 | VARCHAR | NULL | | |
| umati_sensors | unit | 측정 단위 | VARCHAR | NULL | | |
| umati_sensors | created_at | 생성 일시 | TIMESTAMP | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |

**외래키 제약조건:**
- machine_id → umati_machines(id)

**설명:**
- 기계에 연결된 센서 정보
- AAS Submodel로 변환됨
- 각 센서는 하나의 기계에 속함

---

### 5. umati_measurements 테이블 (측정값 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| umati_measurements | id | 측정값 ID | VARCHAR | NOT NULL | PK | |
| umati_measurements | sensor_id | 센서 ID | VARCHAR | NOT NULL | | FK |
| umati_measurements | value | 측정값 | VARCHAR | NULL | | |
| umati_measurements | timestamp | 측정 시간 | TIMESTAMP | NULL | | |

**외래키 제약조건:**
- sensor_id → umati_sensors(id)

**설명:**
- 센서의 실제 측정값 저장
- AAS Submodel의 Property로 변환됨
- 시계열 데이터 저장 가능

---

## focas_db 원본 데이터

### 6. cnc_machines 테이블 (CNC 기계 원본 정보)

| 테이블명 | 영문 컬럼명 | 한글 컬럼명 | 데이터 타입 및 길이 | NULL 옵션 | PK | FK |
|---------|-----------|-----------|------------------|----------|----|----|
| cnc_machines | id | 기계 ID | VARCHAR | NOT NULL | PK | |
| cnc_machines | nc_id | NC ID | VARCHAR(100) | NULL | | |
| cnc_machines | machine_name | 기계 이름 | VARCHAR | NULL | | |
| cnc_machines | machine_code | 머신 코드 | VARCHAR(50) | NULL | | |
| cnc_machines | type | 기계 타입 | VARCHAR | NULL | | |
| cnc_machines | nc_host | NC 호스트 IP | VARCHAR | NULL | | |
| cnc_machines | nc_port | NC 포트 | INTEGER | NULL (DEFAULT: 8193) | | |
| cnc_machines | shop_id | 공장 ID | INTEGER | NULL (DEFAULT: 1) | | |
| cnc_machines | is_active | 활성 여부 | BOOLEAN | NULL (DEFAULT: true) | | |
| cnc_machines | created_at | 생성 일시 | TIMESTAMP | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |
| cnc_machines | updated_at | 수정 일시 | TIMESTAMP | NULL (DEFAULT: CURRENT_TIMESTAMP) | | |

**설명:**
- FOCAS 시스템의 원본 CNC 기계 데이터
- 이 데이터가 umati_machines로 복사되고, 최종적으로 AAS로 변환됨
- `is_active=true`인 기계만 변환 대상

---

## 데이터 흐름

```
cnc_machines (focas_db)
    ↓ [migrate_cnc_to_umati.sh]
umati_machines (umati)
    ↓ [Sync umati 버튼 클릭]
aas_shells (focas_db)

umati_sensors (umati)
    ↓ [Sync umati 버튼 클릭]
aas_submodels (focas_db)
```

### 변환 매핑

| 원본 테이블 | 원본 컬럼 | 대상 테이블 | 대상 컬럼/필드 |
|-----------|---------|-----------|--------------|
| cnc_machines | id | umati_machines | id |
| cnc_machines | machine_name | umati_machines | name |
| cnc_machines | type | umati_machines | machine_type |
| cnc_machines | machine_code | umati_machines | serial_number |
| cnc_machines | nc_id | umati_machines | model |
| umati_machines | * | aas_shells | shell_json (전체 AAS 구조) |
| umati_sensors | * | aas_submodels | submodel_json (Submodel 구조) |

---

## JSON 데이터 구조 예시

### aas_shells.shell_json 구조

```json
{
  "id_short": "MCT-A 01",
  "modelType": "AssetAdministrationShell",
  "identification": {
    "id": "umati.machine.MM1001",
    "id_type": "IRI"
  },
  "kind": "Instance",
  "asset_information": {
    "asset_kind": "Instance",
    "global_asset_id": "MM1001"
  },
  "submodels": [
    {
      "type": "ModelReference",
      "keys": [{"type": "Submodel", "value": "umati.sensor.MM1001_status"}]
    }
  ]
}
```

### aas_submodels.submodel_json 구조

```json
{
  "id_short": "Machine Status",
  "modelType": "Submodel",
  "identification": {
    "id": "umati.sensor.MM1001_status",
    "id_type": "IRI"
  },
  "kind": "Instance",
  "submodel_elements": [
    {
      "id_short": "SensorName",
      "modelType": "Property",
      "value_type": "string",
      "value": "Machine Status"
    },
    {
      "id_short": "CurrentValue",
      "modelType": "Property",
      "value_type": "string",
      "value": "active"
    }
  ]
}
```

---

## 통계 (현재 데이터)

| 테이블 | 레코드 수 |
|-------|---------|
| cnc_machines | 44개 (활성) |
| umati_machines | 44개 |
| umati_sensors | 88개 (기계당 2개) |
| umati_measurements | 88개 |
| aas_shells | 44개 |
| aas_submodels | 88개 |

---

## 관련 스크립트

- `migrate_cnc_to_umati.sh` - cnc_machines → umati_machines 데이터 복사
- `add_sensors.sh` - umati_sensors 및 umati_measurements 데이터 생성
- `fix_permissions.sh` - 데이터베이스 권한 설정
- 웹 UI "Sync umati" 버튼 - umati → AAS 변환

---

생성일: 2025-12-12  
최종 수정일: 2025-12-12
