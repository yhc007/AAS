#!/usr/bin/env python3
"""
focas_db의 cnc_machines 테이블 데이터를 umati로 가져와서 AAS로 변환하는 도구
"""

import sys
import psycopg2

FOCAS_DB = "postgresql://focas_user:${FOCAS_DB_PASSWORD}@localhost/focas_db"
UMATI_DB = "postgresql://focas_user:${FOCAS_DB_PASSWORD}@localhost/umati"

def main():
    print("focas_db의 cnc_machines를 umati로 가져오는 중...")
    
    try:
        # focas_db 연결
        focas_conn = psycopg2.connect(FOCAS_DB)
        focas_cursor = focas_conn.cursor()
        
        # umati 연결
        umati_conn = psycopg2.connect(UMATI_DB)
        umati_cursor = umati_conn.cursor()
        
        # cnc_machines 데이터 가져오기
        focas_cursor.execute("SELECT * FROM cnc_machines WHERE is_active = true ORDER BY id")
        columns = [desc[0] for desc in focas_cursor.description]
        rows = focas_cursor.fetchall()
        
        print(f"\n{len(rows)}개의 활성 기계를 찾았습니다.\n")
        
        count = 0
        for row in rows:
            machine = dict(zip(columns, row))
            
            try:
                # umati_machines에 삽입
                umati_cursor.execute("""
                    INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model)
                    VALUES (%s, %s, %s, %s, %s, %s)
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        machine_type = EXCLUDED.machine_type,
                        updated_at = CURRENT_TIMESTAMP
                """, (
                    machine['id'],
                    machine['machine_name'],
                    machine['type'],
                    'FANUC',
                    machine['machine_code'],
                    machine['nc_id']
                ))
                
                print(f"✓ {machine['id']}: {machine['machine_name']}")
                count += 1
                
            except Exception as e:
                print(f"✗ {machine['id']}: {e}")
                continue
        
        umati_conn.commit()
        
        print(f"\n완료! {count}개의 기계를 umati로 가져왔습니다.")
        print("\n다음 단계:")
        print("  1. 웹 브라우저에서 http://192.168.10.30:8080 접속")
        print("  2. umati 탭 클릭")
        print("  3. 'Sync umati' 버튼 클릭")
        print("  4. focas_db 탭에서 AAS 확인")
        
        focas_cursor.close()
        focas_conn.close()
        umati_cursor.close()
        umati_conn.close()
        
    except Exception as e:
        print(f"오류: {e}")
        sys.exit(1)

if __name__ == '__main__':
    main()
