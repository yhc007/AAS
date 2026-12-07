use actix_web::{web, HttpResponse, Result as ActixResult};
use serde::{Deserialize, Serialize};
use aas_core::{AssetAdministrationShell, Submodel, SubmodelElement};
use crate::state::AppState;
use crate::error::ApiError;
use uuid::Uuid;
use aas_umati::{UmatiSyncService, UmatiConnector, MachineStatus};
use chrono::{DateTime, Utc};
use std::io::Cursor;
use aas_aasx::AasxWriter;

/// AASX 미디어 타입 (IDTA 규격).
const AASX_CONTENT_TYPE: &str = "application/asset-administration-shell-package+xml";

/// Shell + Submodel들을 메모리상의 AASX(ZIP) 바이트로 직렬화한다.
fn build_aasx(
    aas: &AssetAdministrationShell,
    submodels: &[Submodel],
) -> Result<Vec<u8>, ApiError> {
    let mut writer = AasxWriter::new(Cursor::new(Vec::new()));
    writer
        .write_aas(aas)
        .map_err(|e| ApiError::InternalError(format!("AASX write error: {}", e)))?;
    for sm in submodels {
        writer
            .write_submodel(sm)
            .map_err(|e| ApiError::InternalError(format!("AASX write error: {}", e)))?;
    }
    let cursor = writer
        .finish()
        .map_err(|e| ApiError::InternalError(format!("AASX finalize error: {}", e)))?;
    Ok(cursor.into_inner())
}

/// 다운로드 파일명으로 안전한 문자열만 남긴다 (헤더 인젝션/잘못된 파일명 방지).
fn sanitize_filename(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if s.is_empty() { "aas".to_string() } else { s }
}

/// Shell을 repository(InMemory)에서 찾고, 없으면 focas_db로 폴백한다.
/// 반환값의 bool은 focas_db에서 가져왔는지 여부(true=focas).
async fn resolve_aas(
    state: &AppState,
    aas_id: &str,
) -> Result<(AssetAdministrationShell, bool), ApiError> {
    match state.server.get_aas(aas_id).await {
        Ok(aas) => Ok((aas, false)),
        Err(aas_server::ServerError::NotFound(_)) => {
            // InMemory repository에 없으면 focas_db(PostgreSQL)에서 조회
            if let Some(focas) = &state.focas_storage {
                let aas = focas
                    .get_aas(aas_id)
                    .await
                    .map_err(|_| ApiError::NotFound(format!("AAS not found: {}", aas_id)))?;
                Ok((aas, true))
            } else {
                Err(ApiError::NotFound(format!("AAS not found: {}", aas_id)))
            }
        }
        Err(e) => Err(e.into()),
    }
}

/// Shell의 하위 Submodel들을 출처 저장소에 맞게 수집한다.
async fn resolve_submodels(
    state: &AppState,
    aas_id: &str,
    shell: &AssetAdministrationShell,
    from_focas: bool,
) -> Result<Vec<Submodel>, ApiError> {
    if from_focas {
        let focas = state
            .focas_storage
            .as_ref()
            .ok_or_else(|| ApiError::InternalError("focas_db storage not configured".to_string()))?;
        focas
            .list_submodels(aas_id)
            .await
            .map_err(|e| ApiError::InternalError(format!("Failed to list submodels: {}", e)))
    } else {
        let submodel_refs = shell.submodels.clone().unwrap_or_default();
        let mut submodels = Vec::new();
        for submodel_ref in submodel_refs {
            if let Some(key) = submodel_ref.keys.first() {
                if let Ok(sm) = state.server.get_submodel(aas_id, &key.value).await {
                    submodels.push(sm);
                }
            }
        }
        Ok(submodels)
    }
}

/// AASX 바이트를 첨부 파일 다운로드 응답으로 만든다.
fn aasx_download_response(bytes: Vec<u8>, filename_base: &str) -> HttpResponse {
    let filename = sanitize_filename(filename_base);
    HttpResponse::Ok()
        .content_type(AASX_CONTENT_TYPE)
        .insert_header((
            actix_web::http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}.aasx\"", filename),
        ))
        .body(bytes)
}

// Registry handlers
pub async fn list_aas(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let descriptors: Vec<_> = state.server.registry.list_aas().await?;
    Ok(HttpResponse::Ok().json(descriptors))
}

#[derive(Deserialize)]
pub struct RegisterAasRequest {
    pub id: String,
    pub id_short: Option<String>,
    pub endpoints: Vec<aas_registry::Endpoint>,
    pub asset_kind: Option<String>,
    pub global_asset_id: Option<String>,
}

pub async fn register_aas(
    state: web::Data<AppState>,
    req: web::Json<RegisterAasRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    let req = req.into_inner();

    // RegisterAasRequest → AssetAdministrationShell 변환 (Registry + Repository 양쪽에 저장)
    let asset_kind = match req.asset_kind.as_deref() {
        Some("Type") => aas_core::AssetKind::Type,
        Some("NotApplicable") => aas_core::AssetKind::NotApplicable,
        _ => aas_core::AssetKind::Instance,
    };

    let aas = aas_core::AssetAdministrationShell::new(
        aas_core::Identifier {
            id: req.id.clone(),
            id_type: aas_core::IdentifierType::IRI,
        },
        req.id_short.clone(),
        aas_core::AssetInformation {
            asset_kind,
            global_asset_id: req.global_asset_id.clone(),
            specific_asset_ids: None,
            default_thumbnail: None,
        },
    );

    state
        .server
        .create_aas_with_endpoints(aas, req.endpoints)
        .await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_aas_descriptor(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let descriptor: _ = state.server.registry.get_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(descriptor))
}

pub async fn get_aas(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let (aas, _from_focas) = resolve_aas(&state, &aas_id).await?;
    Ok(HttpResponse::Ok().json(aas))
}

pub async fn update_aas_descriptor(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: web::Json<aas_registry::AasDescriptor>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let mut descriptor = req.into_inner();
    descriptor.id = aas_id;
    state.server.registry.update_aas(descriptor).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "updated" })))
}

pub async fn unregister_aas(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    state.server.registry.unregister_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn search_aas(
    state: web::Data<AppState>,
    query: web::Query<SearchQuery>,
) -> ActixResult<HttpResponse, ApiError> {
    let descriptors: Vec<_> = state.server.registry.search_aas(&query.q).await?;
    Ok(HttpResponse::Ok().json(descriptors))
}

// Shell handlers
pub async fn get_shell(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let (shell, _from_focas) = resolve_aas(&state, &aas_id).await?;
    Ok(HttpResponse::Ok().json(shell))
}

pub async fn update_shell(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: web::Json<AssetAdministrationShell>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let mut shell = req.into_inner();
    shell.identifiable.identification.id = aas_id;
    state.server.update_aas(shell).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "updated" })))
}

pub async fn delete_shell(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    state.server.delete_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

// Submodel handlers
pub async fn list_submodels(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let (shell, from_focas) = resolve_aas(&state, &aas_id).await?;
    let submodels = resolve_submodels(&state, &aas_id, &shell, from_focas).await?;
    Ok(HttpResponse::Ok().json(submodels))
}

/// Registry/Repository의 AAS를 그 하위 Submodel들과 함께 AASX 파일로 내보낸다.
pub async fn export_aas_aasx(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    // InMemory repository → 없으면 focas_db 폴백
    let (shell, from_focas) = resolve_aas(&state, &aas_id).await?;
    let submodels = resolve_submodels(&state, &aas_id, &shell, from_focas).await?;

    let filename = shell
        .identifiable
        .referable
        .id_short
        .clone()
        .unwrap_or_else(|| aas_id.clone());
    let bytes = build_aasx(&shell, &submodels)?;
    Ok(aasx_download_response(bytes, &filename))
}

#[derive(Deserialize)]
pub struct RegisterSubmodelRequest {
    pub id: String,
    pub id_short: Option<String>,
    pub semantic_id: Option<String>,
}

pub async fn create_submodel(
    state: web::Data<AppState>,
    path: web::Path<String>,
    req: web::Json<RegisterSubmodelRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let req = req.into_inner();

    let semantics = req.semantic_id.map(|sid| aas_core::HasSemantics {
        semantic_id: Some(aas_core::Reference {
            ref_type: "GlobalReference".to_string(),
            keys: vec![aas_core::Key {
                key_type: "GlobalReference".to_string(),
                value: sid,
            }],
        }),
        supplemental_semantic_ids: None,
    });

    let submodel = Submodel {
        identifiable: aas_core::Identifiable {
            referable: aas_core::Referable {
                id_short: req.id_short,
                category: None,
                description: None,
                display_name: None,
                model_type: Some("Submodel".to_string()),
            },
            identification: aas_core::Identifier {
                id: req.id,
                id_type: aas_core::IdentifierType::IRI,
            },
            administration: None,
        },
        kind: aas_core::HasKind {
            kind: aas_core::ModelingKind::Instance,
        },
        semantics,
        submodel_elements: None,
    };

    state.server.create_submodel(&aas_id, submodel).await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_submodel(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let submodel = state.server.get_submodel(&aas_id, &submodel_id).await?;
    Ok(HttpResponse::Ok().json(submodel))
}

pub async fn update_submodel(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
    req: web::Json<Submodel>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let mut submodel = req.into_inner();
    let submodel_id_clone = submodel_id.clone();
    submodel.identifiable.identification.id = submodel_id_clone;
    state.server.update_submodel(&aas_id, submodel).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "updated" })))
}

pub async fn delete_submodel(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    state.server.delete_submodel(&aas_id, &submodel_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

// SubmodelElement handlers
pub async fn list_submodel_elements(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let submodel = state.server.get_submodel(&aas_id, &submodel_id).await?;
    let elements = submodel.submodel_elements.unwrap_or_default();
    Ok(HttpResponse::Ok().json(elements))
}

#[derive(Deserialize)]
pub struct RegisterSubmodelElementRequest {
    pub id_short: String,
    pub value: Option<String>,
    pub value_type: Option<String>,
}

pub async fn create_submodel_element(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
    req: web::Json<RegisterSubmodelElementRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let req = req.into_inner();

    let value_type = match req.value_type.as_deref() {
        Some("xs:double") | Some("double") => aas_core::ValueType::Double,
        Some("xs:float") | Some("float") => aas_core::ValueType::Float,
        Some("xs:int") | Some("xs:integer") | Some("int") | Some("integer") => {
            aas_core::ValueType::Integer
        }
        Some("xs:long") | Some("long") => aas_core::ValueType::Long,
        Some("xs:boolean") | Some("boolean") => aas_core::ValueType::Boolean,
        Some("xs:dateTime") | Some("dateTime") => aas_core::ValueType::DateTime,
        _ => aas_core::ValueType::String,
    };

    let prop = aas_core::Property {
        referable: aas_core::Referable {
            id_short: Some(req.id_short),
            category: None,
            description: None,
            display_name: None,
            model_type: Some("Property".to_string()),
        },
        semantics: None,
        value_type,
        value: req.value,
        value_id: None,
    };

    let element = SubmodelElement::Property(prop);
    state
        .server
        .create_submodel_element(&aas_id, &submodel_id, element)
        .await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_submodel_element(
    state: web::Data<AppState>,
    path: web::Path<(String, String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id, element_id_short) = path.into_inner();
    let element = state
        .server
        .get_submodel_element(&aas_id, &submodel_id, &element_id_short)
        .await?;
    Ok(HttpResponse::Ok().json(element))
}

pub async fn update_submodel_element(
    state: web::Data<AppState>,
    path: web::Path<(String, String, String)>,
    req: web::Json<SubmodelElement>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id, element_id_short) = path.into_inner();
    let element = req.into_inner();
    state
        .server
        .update_submodel_element(&aas_id, &submodel_id, &element_id_short, element)
        .await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "updated" })))
}

pub async fn delete_submodel_element(
    state: web::Data<AppState>,
    path: web::Path<(String, String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id, element_id_short) = path.into_inner();
    state
        .server
        .delete_submodel_element(&aas_id, &submodel_id, &element_id_short)
        .await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

// OPC UA handlers (placeholder - will be implemented in opcua module)
#[derive(Deserialize)]
pub struct OpcuaConnectRequest {
    pub endpoint: String,
    pub security_policy: Option<String>,
    pub security_mode: Option<String>,
}

pub async fn opcua_connect(
    state: web::Data<AppState>,
    req: web::Json<OpcuaConnectRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    let connector = state.opcua_connector.read().await;

    match connector.connect(&req.endpoint).await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "connected",
            "endpoint": req.endpoint,
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to connect: {}", e))),
    }
}

pub async fn list_opcua_mappings(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let connector = state.opcua_connector.read().await;

    match connector.list_mappings().await {
        Ok(mappings) => Ok(HttpResponse::Ok().json(mappings)),
        Err(e) => Err(ApiError::InternalError(format!("Failed to list mappings: {}", e))),
    }
}

#[derive(Deserialize)]
pub struct OpcuaMappingRequest {
    pub aas_id: String,
    pub submodel_id: String,
    pub opcua_node_id: String,
    pub submodel_element_id_short: Option<String>,
}

pub async fn create_opcua_mapping(
    state: web::Data<AppState>,
    req: web::Json<OpcuaMappingRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    use aas_opcua::OpcuaMapping;

    let mapping_id = Uuid::new_v4().to_string();
    let element_id_short = req.submodel_element_id_short
        .clone()
        .unwrap_or_else(|| format!("opcua_{}", mapping_id));

    let mapping = OpcuaMapping {
        id: mapping_id.clone(),
        aas_id: req.aas_id.clone(),
        submodel_id: req.submodel_id.clone(),
        opcua_node_id: req.opcua_node_id.clone(),
        submodel_element_id_short: element_id_short,
        enabled: true,
    };

    let connector = state.opcua_connector.read().await;

    match connector.create_mapping(mapping.clone()).await {
        Ok(_) => Ok(HttpResponse::Created().json(serde_json::json!({
            "status": "created",
            "mapping_id": mapping_id,
            "mapping": mapping,
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to create mapping: {}", e))),
    }
}

pub async fn delete_opcua_mapping(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let mapping_id = path.into_inner();
    let connector = state.opcua_connector.read().await;

    match connector.delete_mapping(&mapping_id).await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "deleted",
            "mapping_id": mapping_id,
        }))),
        Err(e) => Err(ApiError::NotFound(format!("Mapping not found: {}", e))),
    }
}

// umati handlers
pub async fn list_umati_machines(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    match &state.umati_connector {
        Some(umati_connector) => {
            match umati_connector.list_machines().await {
                Ok(machines) => Ok(HttpResponse::Ok().json(machines)),
                Err(e) => Err(ApiError::InternalError(format!("Failed to list machines: {}", e))),
            }
        }
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "error": "umati database not configured",
            "message": "UMATI_DATABASE_URL environment variable is not set"
        }))),
    }
}

pub async fn get_umati_machine(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let machine_id = path.into_inner();
    let umati_connector = state.umati_connector.as_ref()
        .ok_or_else(|| ApiError::InternalError("umati connector not configured".to_string()))?;

    match umati_connector.get_machine(&machine_id).await {
        Ok(machine) => Ok(HttpResponse::Ok().json(machine)),
        Err(e) => Err(ApiError::NotFound(format!("Machine not found: {}", e))),
    }
}

#[derive(Deserialize)]
pub struct SyncRequest {
    pub machine_id: Option<String>,
}

#[derive(Serialize)]
pub struct SyncResponse {
    pub status: String,
    pub synced_count: usize,
    pub aas_ids: Vec<String>,
}

pub async fn sync_umati_to_focas(
    state: web::Data<AppState>,
    req: web::Json<SyncRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    let umati_connector = match &state.umati_connector {
        Some(connector) => connector.clone(),
        None => return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "umati database not configured",
            "message": "UMATI_DATABASE_URL environment variable is not set"
        }))),
    };

    let focas_storage = match &state.focas_storage {
        Some(storage) => storage.clone(),
        None => return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "focas_db not configured",
            "message": "FOCAS_DATABASE_URL environment variable is not set"
        }))),
    };

    let sync_service = UmatiSyncService::new(
        (*umati_connector).clone(),
        (*focas_storage).clone(),
    );

    let results = if let Some(machine_id) = &req.machine_id {
        // 특정 기계만 동기화
        match sync_service.sync_machine_by_id(machine_id).await {
            Ok((aas, _)) => vec![(aas, vec![])],
            Err(e) => {
                return Err(ApiError::InternalError(format!("Failed to sync machine: {}", e)));
            }
        }
    } else {
        // 모든 기계 동기화
        match sync_service.sync_all_machines().await {
            Ok(results) => results,
            Err(e) => {
                return Err(ApiError::InternalError(format!("Failed to sync machines: {}", e)));
            }
        }
    };

    let aas_ids: Vec<String> = results
        .iter()
        .map(|(aas, _)| aas.identifiable.identification.id.clone())
        .collect();

    Ok(HttpResponse::Ok().json(SyncResponse {
        status: "success".to_string(),
        synced_count: results.len(),
        aas_ids,
    }))
}

// focas_db handlers
pub async fn list_focas_aas(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    match &state.focas_storage {
        Some(focas_storage) => {
            match focas_storage.list_aas().await {
                Ok(aas_list) => Ok(HttpResponse::Ok().json(aas_list)),
                Err(e) => Err(ApiError::InternalError(format!("Failed to list AAS: {}", e))),
            }
        }
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "error": "focas_db not configured",
            "message": "FOCAS_DATABASE_URL environment variable is not set"
        }))),
    }
}

pub async fn get_focas_aas(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let focas_storage = state.focas_storage.as_ref()
        .ok_or_else(|| ApiError::InternalError("focas_db storage not configured".to_string()))?;

    match focas_storage.get_aas(&aas_id).await {
        Ok(aas) => Ok(HttpResponse::Ok().json(aas)),
        Err(e) => Err(ApiError::NotFound(format!("AAS not found: {}", e))),
    }
}

pub async fn list_focas_submodels(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let focas_storage = state.focas_storage.as_ref()
        .ok_or_else(|| ApiError::InternalError("focas_db storage not configured".to_string()))?;

    match focas_storage.list_submodels(&aas_id).await {
        Ok(submodels) => Ok(HttpResponse::Ok().json(submodels)),
        Err(e) => Err(ApiError::InternalError(format!("Failed to list submodels: {}", e))),
    }
}

/// focas_db에 저장된 AAS를 하위 Submodel들과 함께 AASX 파일로 내보낸다.
pub async fn export_focas_aas_aasx(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let focas_storage = state.focas_storage.as_ref()
        .ok_or_else(|| ApiError::InternalError("focas_db storage not configured".to_string()))?;

    let shell = focas_storage
        .get_aas(&aas_id)
        .await
        .map_err(|e| ApiError::NotFound(format!("AAS not found: {}", e)))?;
    let submodels = focas_storage
        .list_submodels(&aas_id)
        .await
        .map_err(|e| ApiError::InternalError(format!("Failed to list submodels: {}", e)))?;

    let filename = shell
        .identifiable
        .referable
        .id_short
        .clone()
        .unwrap_or_else(|| aas_id.clone());
    let bytes = build_aasx(&shell, &submodels)?;
    Ok(aasx_download_response(bytes, &filename))
}

// OPC UA Server handlers
pub async fn get_opcua_server_status(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let opcua_server = state.opcua_server.read().await;

    let is_running = opcua_server.is_running().await;
    let exposed_aas = opcua_server.list_exposed_aas().await;
    let server_info = opcua_server.get_server_info();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "running": is_running,
        "endpoint": "opc.tcp://localhost:4840/",
        "exposed_aas_count": exposed_aas.len(),
        "exposed_aas": exposed_aas,
        "server_info": server_info
    })))
}

pub async fn expose_aas_to_opcua(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let mut opcua_server = state.opcua_server.write().await;

    match opcua_server.expose_aas(&aas_id).await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "exposed",
            "aas_id": aas_id,
            "opcua_endpoint": "opc.tcp://localhost:4840/"
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to expose AAS to OPC UA: {}", e))),
    }
}

pub async fn unexpose_aas_from_opcua(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let mut opcua_server = state.opcua_server.write().await;

    match opcua_server.unexpose_aas(&aas_id).await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "unexposed",
            "aas_id": aas_id
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to unexpose AAS from OPC UA: {}", e))),
    }
}

pub async fn list_exposed_aas(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let opcua_server = state.opcua_server.read().await;
    let exposed_aas = opcua_server.list_exposed_aas().await;

    let mut exposed_info = Vec::new();
    for aas_id in exposed_aas {
        if let Some(info) = opcua_server.get_exposed_aas_info(&aas_id).await {
            exposed_info.push(serde_json::json!({
                "aas_id": aas_id,
                "node_id": info.node_id,
                "last_sync": info.last_sync.elapsed().as_secs()
            }));
        }
    }

    Ok(HttpResponse::Ok().json(exposed_info))
}

pub async fn sync_aas_to_opcua(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let mut opcua_server = state.opcua_server.write().await;

    match opcua_server.sync_aas(&aas_id).await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "synced",
            "aas_id": aas_id
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to sync AAS to OPC UA: {}", e))),
    }
}

pub async fn start_opcua_server(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let mut opcua_server = state.opcua_server.write().await;

    if opcua_server.is_running().await {
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "already_running",
            "endpoint": "opc.tcp://localhost:4840/"
        })));
    }

    match opcua_server.start().await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "started",
            "endpoint": "opc.tcp://localhost:4840/"
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to start OPC UA server: {}", e))),
    }
}

pub async fn stop_opcua_server(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let mut opcua_server = state.opcua_server.write().await;

    if !opcua_server.is_running().await {
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "already_stopped"
        })));
    }

    match opcua_server.stop().await {
        Ok(_) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "status": "stopped"
        }))),
        Err(e) => Err(ApiError::InternalError(format!("Failed to stop OPC UA server: {}", e))),
    }
}

// Dashboard types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub total_assets: i64,
    pub running: i64,
    pub warning: i64,
    pub stopped: i64,
    pub unknown: i64,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardAlert {
    pub id: String,
    pub machine_id: String,
    pub machine_name: String,
    pub alert_type: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetByStatus {
    pub id: String,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetsByStatus {
    pub running: Vec<AssetByStatus>,
    pub warning: Vec<AssetByStatus>,
    pub stopped: Vec<AssetByStatus>,
    pub unknown: Vec<AssetByStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardResponse {
    pub summary: DashboardSummary,
    pub recent_alerts: Vec<DashboardAlert>,
    pub assets_by_status: AssetsByStatus,
}

// Dashboard handler
pub async fn get_dashboard(
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse, ApiError> {
    let umati_connector = match &state.umati_connector {
        Some(connector) => connector,
        None => {
            // Return empty dashboard if umati is not configured
            let empty_response = DashboardResponse {
                summary: DashboardSummary {
                    total_assets: 0,
                    running: 0,
                    warning: 0,
                    stopped: 0,
                    unknown: 0,
                    last_updated: Utc::now(),
                },
                recent_alerts: vec![],
                assets_by_status: AssetsByStatus {
                    running: vec![],
                    warning: vec![],
                    stopped: vec![],
                    unknown: vec![],
                },
            };
            return Ok(HttpResponse::Ok().json(empty_response));
        }
    };

    // Get status counts
    let counts = umati_connector.get_status_counts().await
        .map_err(|e| ApiError::InternalError(format!("Failed to get status counts: {}", e)))?;

    // Get machine statuses
    let machines = umati_connector.get_machine_statuses().await
        .map_err(|e| ApiError::InternalError(format!("Failed to get machine statuses: {}", e)))?;

    // Get recent alerts
    let alerts = umati_connector.get_recent_alerts(10).await
        .map_err(|e| ApiError::InternalError(format!("Failed to get recent alerts: {}", e)))?;

    // Group machines by status
    let mut assets_by_status = AssetsByStatus {
        running: vec![],
        warning: vec![],
        stopped: vec![],
        unknown: vec![],
    };

    for machine in machines {
        let asset = AssetByStatus {
            id: machine.id.clone(),
            name: machine.name.clone(),
            status: format!("{:?}", machine.status).to_lowercase(),
        };

        match machine.status {
            MachineStatus::Running => assets_by_status.running.push(asset),
            MachineStatus::Warning => assets_by_status.warning.push(asset),
            MachineStatus::Stopped => assets_by_status.stopped.push(asset),
            MachineStatus::Unknown => assets_by_status.unknown.push(asset),
        }
    }

    // Convert alerts
    let recent_alerts: Vec<DashboardAlert> = alerts
        .into_iter()
        .map(|a| DashboardAlert {
            id: a.id,
            machine_id: a.machine_id,
            machine_name: a.machine_name,
            alert_type: a.alert_type,
            message: a.message,
            timestamp: a.timestamp,
        })
        .collect();

    let response = DashboardResponse {
        summary: DashboardSummary {
            total_assets: counts.total,
            running: counts.running,
            warning: counts.warning,
            stopped: counts.stopped,
            unknown: counts.unknown,
            last_updated: Utc::now(),
        },
        recent_alerts,
        assets_by_status,
    };

    Ok(HttpResponse::Ok().json(response))
}

