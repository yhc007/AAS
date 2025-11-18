use std::io::{Write, Seek};
use zip::{ZipWriter, CompressionMethod};
use zip::write::FileOptions;
use aas_core::{AssetAdministrationShell, Submodel};
use crate::error::AasxError;

pub struct AasxWriter<W: Write + Seek> {
    writer: ZipWriter<W>,
}

impl<W: Write + Seek> AasxWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: ZipWriter::new(writer),
        }
    }
    
    pub fn write_aas(&mut self, aas: &AssetAdministrationShell) -> Result<(), AasxError> {
        // AASX 파일 구조:
        // 1. aasx/aasx-origin (필수, 첫 번째 파일)
        // 2. aasx/suppl/aas.json (AAS 메인 파일)
        // 3. aasx/suppl/submodels/{submodel_id}.json (Submodel 파일들)
        
        // aasx-origin 작성 (첫 번째 파일이어야 함)
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        
        self.writer.start_file("aasx/aasx-origin", options)?;
        self.writer.write_all(b"AASX Origin 1.0\n")?;
        
        // AAS JSON 작성
        let aas_json = serde_json::to_string_pretty(aas)?;
        self.writer.start_file("aasx/suppl/aas.json", options)?;
        self.writer.write_all(aas_json.as_bytes())?;
        
        Ok(())
    }
    
    pub fn write_submodel(&mut self, submodel: &Submodel) -> Result<(), AasxError> {
        let submodel_id = &submodel.identifiable.identification.id;
        let submodel_path = format!("aasx/suppl/submodels/{}.json", submodel_id);
        
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        
        let submodel_json = serde_json::to_string_pretty(submodel)?;
        self.writer.start_file(&submodel_path, options)?;
        self.writer.write_all(submodel_json.as_bytes())?;
        
        Ok(())
    }
    
    pub fn write_file(&mut self, file_path: &str, content: &[u8]) -> Result<(), AasxError> {
        let options = FileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .unix_permissions(0o644);
        
        self.writer.start_file(file_path, options)?;
        self.writer.write_all(content)?;
        
        Ok(())
    }
    
    pub fn finish(mut self) -> Result<W, AasxError> {
        self.writer.finish().map_err(Into::into)
    }
}

