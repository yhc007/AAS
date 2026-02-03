#!/usr/bin/env python3
"""
기존 데이터를 AAS 형식으로 변환하는 도구

사용법:
1. CSV 파일에서 가져오기: python import_existing_data.py --csv machines.csv
2. JSON 파일에서 가져오기: python import_existing_data.py --json machines.json
3. 다른 PostgreSQL 데이터베이스에서 가져오기: python import_existing_data.py --db "postgresql://user:pass@host/db"
4. 직접 AAS 생성: python import_existing_data.py --create
"""

import argparse
import json
import csv
import sys
import psycopg2
from datetime import datetime

# .env에서 설정 읽기
UMATI_DB = "postgresql://focas_user:${FOCAS_DB_PASSWORD}@localhost/umati"

def connect_to_umati():
    """umati 데이터베이스에 연결"""
    try:
        conn = psycopg2.connect(UMATI_DB)
        return conn
    except Exception as e:
        print(f"Error connecting to umati database: {e}")
        sys.exit(1)

def import_from_csv(csv_file):
    """CSV 파일에서 기계 데이터 가져오기
    
    CSV 형식:
    id,name,type,manufacturer,serial_number,model
    machine001,CNC Machine 1,CNC,FANUC,SN12345,Series 30i
    """
    conn = connect_to_umati()
    cursor = conn.cursor()
    
    print(f"CSV 파일 읽는 중: {csv_file}")
    
    with open(csv_file, 'r', encoding='utf-8') as f:
        reader = csv.DictReader(f)
        count = 0
        
        for row in reader:
            try:
                cursor.execute("""
                    INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
                    VALUES (%s, %s, %s, %s, %s, %s)
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        machine_type = EXCLUDED.machine_type,
                        manufacturer = EXCLUDED.manufacturer,
                        serial_number = EXCLUDED.serial_number,
                        model = EXCLUDED.model
                """, (
                    row.get('id'),
                    row.get('name'),
                    row.get('type'),
                    row.get('manufacturer'),
                    row.get('serial_number'),
                    row.get('model')
                ))
                count += 1
            except Exception as e:
                print(f"Warning: 행 건너뛰기 - {e}")
                continue
    
    conn.commit()
    cursor.close()
    conn.close()
    
    print(f"✓ {count}개의 기계 데이터를 umati에 추가했습니다.")
    return count

def import_from_json(json_file):
    """JSON 파일에서 기계 데이터 가져오기
    
    JSON 형식:
    [
      {
        "id": "machine001",
        "name": "CNC Machine 1",
        "type": "CNC",
        "manufacturer": "FANUC",
        "serial_number": "SN12345",
        "model": "Series 30i",
        "sensors": [
          {
            "id": "sensor001",
            "name": "Temperature",
            "type": "Temperature",
            "unit": "Celsius",
            "value": "45.5"
          }
        ]
      }
    ]
    """
    conn = connect_to_umati()
    cursor = conn.cursor()
    
    print(f"JSON 파일 읽는 중: {json_file}")
    
    with open(json_file, 'r', encoding='utf-8') as f:
        machines = json.load(f)
    
    machine_count = 0
    sensor_count = 0
    
    for machine in machines:
        try:
            # 기계 추가
            cursor.execute("""
                INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
                VALUES (%s, %s, %s, %s, %s, %s)
                ON CONFLICT (id) DO UPDATE
                SET name = EXCLUDED.name,
                    machine_type = EXCLUDED.machine_type,
                    manufacturer = EXCLUDED.manufacturer,
                    serial_number = EXCLUDED.serial_number,
                    model = EXCLUDED.model
            """, (
                machine.get('id'),
                machine.get('name'),
                machine.get('type'),
                machine.get('manufacturer'),
                machine.get('serial_number'),
                machine.get('model')
            ))
            machine_count += 1
            
            # 센서 추가 (있으면)
            if 'sensors' in machine:
                for sensor in machine['sensors']:
                    cursor.execute("""
                        INSERT INTO umati_sensors (id, machine_id, name, sensor_type, unit)
                        VALUES (%s, %s, %s, %s, %s)
                        ON CONFLICT (id) DO UPDATE
                        SET name = EXCLUDED.name,
                            sensor_type = EXCLUDED.sensor_type,
                            unit = EXCLUDED.unit
                    """, (
                        sensor.get('id'),
                        machine.get('id'),
                        sensor.get('name'),
                        sensor.get('type'),
                        sensor.get('unit')
                    ))
                    sensor_count += 1
                    
                    # 측정값 추가 (있으면)
                    if 'value' in sensor:
                        cursor.execute("""
                            INSERT INTO umati_measurements (id, sensor_id, value, timestamp)
                            VALUES (%s, %s, %s, %s)
                        """, (
                            f"{sensor.get('id')}_{datetime.now().strftime('%Y%m%d%H%M%S')}",
                            sensor.get('id'),
                            sensor.get('value'),
                            datetime.now()
                        ))
        except Exception as e:
            print(f"Warning: 기계 {machine.get('id')} 건너뛰기 - {e}")
            continue
    
    conn.commit()
    cursor.close()
    conn.close()
    
    print(f"✓ {machine_count}개의 기계, {sensor_count}개의 센서를 umati에 추가했습니다.")
    return machine_count

def import_from_database(source_db_url):
    """다른 PostgreSQL 데이터베이스에서 가져오기"""
    print(f"데이터베이스에서 데이터 가져오는 중: {source_db_url}")
    
    try:
        source_conn = psycopg2.connect(source_db_url)
        source_cursor = source_conn.cursor()
        
        # 테이블 확인
        source_cursor.execute("""
            SELECT table_name FROM information_schema.tables 
            WHERE table_schema = 'public' AND table_type = 'BASE TABLE'
        """)
        tables = [row[0] for row in source_cursor.fetchall()]
        
        print(f"발견된 테이블: {', '.join(tables)}")
        print("\n어떤 테이블에서 기계 데이터를 가져오시겠습니까?")
        for i, table in enumerate(tables, 1):
            print(f"{i}. {table}")
        
        choice = input("\n번호를 선택하세요: ")
        table_name = tables[int(choice) - 1]
        
        # 테이블 스키마 확인
        source_cursor.execute(f"""
            SELECT column_name FROM information_schema.columns 
            WHERE table_name = '{table_name}'
        """)
        columns = [row[0] for row in source_cursor.fetchall()]
        
        print(f"\n{table_name} 테이블의 컬럼: {', '.join(columns)}")
        
        # 매핑 설정
        mapping = {}
        required_fields = ['id', 'name']
        optional_fields = ['type', 'manufacturer', 'serial_number', 'model']
        
        print("\n컬럼 매핑을 설정하세요 (Enter를 누르면 건너뛰기):")
        for field in required_fields + optional_fields:
            col = input(f"{field} <- ")
            if col and col in columns:
                mapping[field] = col
        
        # 데이터 가져오기
        source_cursor.execute(f"SELECT * FROM {table_name}")
        rows = source_cursor.fetchall()
        col_names = [desc[0] for desc in source_cursor.description]
        
        umati_conn = connect_to_umati()
        umati_cursor = umati_conn.cursor()
        count = 0
        
        for row in rows:
            row_dict = dict(zip(col_names, row))
            try:
                umati_cursor.execute("""
                    INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
                    VALUES (%s, %s, %s, %s, %s, %s)
                    ON CONFLICT (id) DO NOTHING
                """, (
                    row_dict.get(mapping.get('id')),
                    row_dict.get(mapping.get('name')),
                    row_dict.get(mapping.get('type')),
                    row_dict.get(mapping.get('manufacturer')),
                    row_dict.get(mapping.get('serial_number')),
                    row_dict.get(mapping.get('model'))
                ))
                count += 1
            except Exception as e:
                print(f"Warning: 행 건너뛰기 - {e}")
                continue
        
        umati_conn.commit()
        umati_cursor.close()
        umati_conn.close()
        source_cursor.close()
        source_conn.close()
        
        print(f"✓ {count}개의 기계 데이터를 umati에 추가했습니다.")
        return count
        
    except Exception as e:
        print(f"Error: {e}")
        return 0

def create_sample_data():
    """샘플 데이터 생성"""
    conn = connect_to_umati()
    cursor = conn.cursor()
    
    print("샘플 데이터 생성 중...")
    
    # 샘플 기계
    machines = [
        ('machine001', 'CNC Machine 1', 'CNC', 'FANUC', 'SN12345', 'Series 30i'),
        ('machine002', 'Lathe Machine 1', 'Lathe', 'DMG MORI', 'SN67890', 'NLX 2500'),
        ('machine003', 'Milling Machine 1', 'Milling', 'Haas', 'SN11111', 'VF-2'),
    ]
    
    for machine in machines:
        cursor.execute("""
            INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
            VALUES (%s, %s, %s, %s, %s, %s)
            ON CONFLICT (id) DO NOTHING
        """, machine)
    
    # 샘플 센서
    sensors = [
        ('sensor001', 'machine001', 'Spindle Temperature', 'Temperature', 'Celsius'),
        ('sensor002', 'machine001', 'Spindle Speed', 'Speed', 'RPM'),
        ('sensor003', 'machine002', 'Tool Position', 'Position', 'mm'),
        ('sensor004', 'machine003', 'Coolant Temperature', 'Temperature', 'Celsius'),
    ]
    
    for sensor in sensors:
        cursor.execute("""
            INSERT INTO umati_sensors (id, machine_id, name, sensor_type, unit)
            VALUES (%s, %s, %s, %s, %s)
            ON CONFLICT (id) DO NOTHING
        """, sensor)
    
    # 샘플 측정값
    measurements = [
        ('meas001', 'sensor001', '45.5'),
        ('meas002', 'sensor002', '3000'),
        ('meas003', 'sensor003', '125.8'),
        ('meas004', 'sensor004', '22.5'),
    ]
    
    for meas in measurements:
        cursor.execute("""
            INSERT INTO umati_measurements (id, sensor_id, value, timestamp)
            VALUES (%s, %s, %s, %s)
            ON CONFLICT (id) DO NOTHING
        """, (*meas, datetime.now()))
    
    conn.commit()
    cursor.close()
    conn.close()
    
    print("✓ 샘플 데이터가 생성되었습니다.")
    print("  - 3개의 기계")
    print("  - 4개의 센서")
    print("  - 4개의 측정값")
    return 3

def main():
    parser = argparse.ArgumentParser(description='기존 데이터를 AAS 형식으로 변환')
    parser.add_argument('--csv', help='CSV 파일 경로')
    parser.add_argument('--json', help='JSON 파일 경로')
    parser.add_argument('--db', help='소스 데이터베이스 URL')
    parser.add_argument('--create', action='store_true', help='샘플 데이터 생성')
    
    args = parser.parse_args()
    
    if args.csv:
        import_from_csv(args.csv)
    elif args.json:
        import_from_json(args.json)
    elif args.db:
        import_from_database(args.db)
    elif args.create:
        create_sample_data()
    else:
        parser.print_help()
        print("\n사용 예제:")
        print("  python import_existing_data.py --create")
        print("  python import_existing_data.py --csv machines.csv")
        print("  python import_existing_data.py --json machines.json")
        print("  python import_existing_data.py --db 'postgresql://user:pass@host/database'")

if __name__ == '__main__':
    main()
