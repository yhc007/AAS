-- focas_db에 AAS 테이블 생성
-- Asset Administration Shell 데이터를 저장하기 위한 테이블

-- 1. AAS Shells 테이블
CREATE TABLE IF NOT EXISTS aas_shells (
    id VARCHAR PRIMARY KEY,
    data JSONB NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 2. AAS Submodels 테이블
CREATE TABLE IF NOT EXISTS aas_submodels (
    id VARCHAR PRIMARY KEY,
    aas_id VARCHAR,
    data JSONB NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 인덱스 생성
CREATE INDEX IF NOT EXISTS idx_aas_shells_created_at ON aas_shells(created_at);
CREATE INDEX IF NOT EXISTS idx_aas_submodels_aas_id ON aas_submodels(aas_id);
CREATE INDEX IF NOT EXISTS idx_aas_submodels_created_at ON aas_submodels(created_at);

-- 생성 확인
SELECT 'aas_shells' as table_name, COUNT(*) as row_count FROM aas_shells
UNION ALL
SELECT 'aas_submodels' as table_name, COUNT(*) as row_count FROM aas_submodels;

-- 테이블 구조 확인
\d aas_shells
\d aas_submodels
