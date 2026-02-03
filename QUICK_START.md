# 빠른 시작 가이드 - focas_db cnc_machines → AAS 변환

## 현재 상황
- ✓ focas_db에 cnc_machines 테이블 존재 (44개의 활성 기계)
- ✓ AAS 서버 실행 중 (http://192.168.10.30:8080)
- ⚠ umati 데이터베이스 권한 설정 필요

## 단계별 가이드

### 1단계: 권한 설정 (최초 1회만)

```bash
cd /home/root1/Work/AAS/AAS
./fix_permissions.sh
```

PostgreSQL superuser (postgres) 비밀번호를 입력하면 자동으로 권한이 설정됩니다.

### 2단계: CNC 기계 데이터 가져오기

```bash
./migrate_cnc_to_umati.sh
```

focas_db의 cnc_machines (44개) → umati로 자동 복사됩니다.

### 3단계: 웹 UI에서 AAS로 변환

1. **웹 브라우저 접속**: http://192.168.10.30:8080

2. **umati 탭 클릭**
   - 44개의 CNC 기계 목록이 보입니다
   - 각 기계: MM1001 (MCT-A 01), MM1002 (MCT-A 02), ...

3. **"Sync umati" 버튼 클릭**
   - umati 데이터가 자동으로 AAS 형식으로 변환됩니다
   - focas_db의 aas_shells, aas_submodels 테이블에 저장됩니다

4. **focas_db 탭 클릭**
   - 변환된 44개의 AAS를 확인할 수 있습니다
   - 각 AAS는 기계 정보와 센서 데이터를 포함합니다

## 변환 매핑

| focas_db (cnc_machines) | umati_machines | AAS (Asset Administration Shell) |
|-------------------------|----------------|----------------------------------|
| id                      | id             | identification.id                |
| machine_name            | name           | referable.id_short               |
| type                    | machine_type   | AssetInformation                 |
| machine_code            | serial_number  | SpecificAssetId                  |
| nc_id                   | model          | AssetInformation                 |
| nc_host:nc_port         | -              | Submodel (Connection Info)       |

## 결과

각 CNC 기계는 다음과 같은 AAS 구조로 변환됩니다:

```
AssetAdministrationShell (기계 정보)
├── AssetInformation
│   ├── assetKind: Instance
│   ├── globalAssetId: MM1001
│   └── specificAssetIds: [machine_code]
└── Submodels
    └── Sensor_NC_Connection
        ├── Property: SensorName = "NC Connection"
        ├── Property: SensorType = "Connection"
        ├── Property: CurrentValue = "active"
        └── Property: Timestamp = (현재 시간)
```

## 문제 해결

### 권한 오류
```
ERROR: permission denied for table umati_machines
```
**해결**: `./fix_permissions.sh` 실행

### postgres 비밀번호 모를 경우
```bash
# PostgreSQL 설정 파일 확인
sudo cat /etc/postgresql/*/main/pg_hba.conf

# 또는 peer 인증 사용 (로컬에서만)
sudo -u postgres psql
```

### umati 탭에 기계가 안 보이는 경우
```bash
# umati 데이터베이스 확인
export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"
psql -U focas_user -h localhost -d umati -c "SELECT COUNT(*) FROM umati_machines;"
```

## 추가 기능

### 특정 기계만 가져오기

```bash
# CSV 수정
echo "id,name,type,machine_code,nc_id" > /tmp/selected_machines.csv
echo "MM1001,MCT-A 01,HORIZONTAL_MCT,MM1001,MM1001" >> /tmp/selected_machines.csv

# umati로 가져오기
export PGPASSWORD="${FOCAS_DB_PASSWORD:?FOCAS_DB_PASSWORD 를 설정하세요}"
psql -U focas_user -h localhost -d umati -c "\COPY umati_machines(id,name,machine_type,serial_number,model) FROM '/tmp/selected_machines.csv' WITH CSV HEADER"
```

### 데이터 재동기화

웹 UI에서 "Sync umati" 버튼을 다시 클릭하면 최신 데이터로 업데이트됩니다.

## API 사용

프로그래밍 방식으로 접근:

```bash
# umati 기계 목록
curl http://192.168.10.30:8080/umati/machines

# AAS로 동기화
curl -X POST http://192.168.10.30:8080/umati/sync

# focas_db AAS 목록
curl http://192.168.10.30:8080/focas/aas
```
