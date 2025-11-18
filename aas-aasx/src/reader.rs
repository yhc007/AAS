use std::io::{Read, Seek};
use zip::ZipArchive;
use aas_core::{AssetAdministrationShell, Submodel};
use crate::error::AasxError;

pub struct AasxReader<R: Read + Seek> {
    archive: ZipArchive<R>,
}

impl<R: Read + Seek> AasxReader<R> {
    pub fn new(reader: R) -> Result<Self, AasxError> {
        let archive = ZipArchive::new(reader)?;
        Ok(Self { archive })
    }
    
    pub fn read_aas(&mut self) -> Result<Vec<AssetAdministrationShell>, AasxError> {
        let mut aas_list = Vec::new();
        
        // AASX 파일 구조:
        // - aasx/aasx-origin (필수, 첫 번째 파일)
        // - aasx/suppl/aas.json (AAS 메인 파일)
        // - aasx/suppl/submodels/{submodel_id}.json (Submodel 파일들)
        
        // aasx-origin 확인
        {
            let _origin = self.archive.by_name("aasx/aasx-origin")
                .map_err(|_| AasxError::InvalidFile("Missing aasx-origin".to_string()))?;
        }
        
        // AAS 메인 파일 읽기
        let aas_json = self.archive.by_name("aasx/suppl/aas.json")
            .map_err(|_| AasxError::InvalidFile("Missing aas.json".to_string()))?;
        
        let aas: AssetAdministrationShell = serde_json::from_reader(aas_json)?;
        aas_list.push(aas);
        
        Ok(aas_list)
    }
    
    pub fn read_submodel(&mut self, submodel_id: &str) -> Result<Submodel, AasxError> {
        let submodel_path = format!("aasx/suppl/submodels/{}.json", submodel_id);
        let submodel_file = self.archive.by_name(&submodel_path)
            .map_err(|_| AasxError::InvalidFile(format!("Missing submodel: {}", submodel_id)))?;
        
        let submodel: Submodel = serde_json::from_reader(submodel_file)?;
        Ok(submodel)
    }
    
    pub fn list_submodels(&mut self) -> Result<Vec<String>, AasxError> {
        let mut submodel_ids = Vec::new();
        
        for i in 0..self.archive.len() {
            let file = self.archive.by_index(i)?;
            let name = file.name().to_string();
            
            if name.starts_with("aasx/suppl/submodels/") && name.ends_with(".json") {
                if let Some(submodel_id) = name
                    .strip_prefix("aasx/suppl/submodels/")
                    .and_then(|s| s.strip_suffix(".json"))
                {
                    submodel_ids.push(submodel_id.to_string());
                }
            }
        }
        
        Ok(submodel_ids)
    }
    
    pub fn read_file(&mut self, file_path: &str) -> Result<Vec<u8>, AasxError> {
        let mut file = self.archive.by_name(file_path)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        Ok(buffer)
    }
}

