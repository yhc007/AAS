-- umati 테스트 데이터 설정 스크립트
-- 사용법: psql -U postgres -h localhost -d umati -f setup_test_data.sql

-- 테이블이 이미 존재하면 데이터만 삽입
-- (서버가 자동으로 테이블을 생성하므로 서버를 한 번 실행한 후 이 스크립트 실행)

-- 기존 데이터 삭제 (선택사항)
TRUNCATE TABLE umati_measurements CASCADE;
TRUNCATE TABLE umati_sensors CASCADE;
TRUNCATE TABLE umati_machines CASCADE;

-- 기계 데이터
INSERT INTO umati_machines (id, name, machine_type, manufacturer, serial_number, model) 
VALUES 
  ('machine001', 'CNC Machine 1', 'CNC', 'FANUC', 'SN12345', 'Series 30i'),
  ('machine002', 'Lathe Machine 1', 'Lathe', 'DMG MORI', 'SN67890', 'NLX 2500'),
  ('machine003', 'Milling Machine 1', 'Milling', 'Haas', 'SN11111', 'VF-2');

-- 센서 데이터
INSERT INTO umati_sensors (id, machine_id, name, sensor_type, unit) 
VALUES 
  -- CNC Machine 1 sensors
  ('sensor001', 'machine001', 'Spindle Temperature', 'Temperature', 'Celsius'),
  ('sensor002', 'machine001', 'Spindle Speed', 'Speed', 'RPM'),
  ('sensor003', 'machine001', 'Feed Rate', 'Speed', 'mm/min'),
  -- Lathe Machine 1 sensors
  ('sensor004', 'machine002', 'Tool Position X', 'Position', 'mm'),
  ('sensor005', 'machine002', 'Tool Position Z', 'Position', 'mm'),
  ('sensor006', 'machine002', 'Chuck Pressure', 'Pressure', 'bar'),
  -- Milling Machine 1 sensors
  ('sensor007', 'machine003', 'Coolant Temperature', 'Temperature', 'Celsius'),
  ('sensor008', 'machine003', 'Vibration', 'Vibration', 'g');

-- 측정 데이터
INSERT INTO umati_measurements (id, sensor_id, value, timestamp) 
VALUES 
  -- Recent measurements
  ('meas001', 'sensor001', '45.5', NOW() - INTERVAL '1 minute'),
  ('meas002', 'sensor001', '46.2', NOW()),
  ('meas003', 'sensor002', '3000', NOW() - INTERVAL '1 minute'),
  ('meas004', 'sensor002', '3150', NOW()),
  ('meas005', 'sensor003', '500', NOW()),
  ('meas006', 'sensor004', '125.8', NOW()),
  ('meas007', 'sensor005', '245.3', NOW()),
  ('meas008', 'sensor006', '5.2', NOW()),
  ('meas009', 'sensor007', '22.5', NOW()),
  ('meas010', 'sensor008', '0.05', NOW());

-- 확인
SELECT COUNT(*) as machines FROM umati_machines;
SELECT COUNT(*) as sensors FROM umati_sensors;
SELECT COUNT(*) as measurements FROM umati_measurements;

SELECT 
  m.name as machine_name,
  COUNT(s.id) as sensor_count
FROM umati_machines m
LEFT JOIN umati_sensors s ON m.id = s.machine_id
GROUP BY m.id, m.name
ORDER BY m.name;
