use actix_web::{web, HttpResponse, Result as ActixResult};
use serde::{Deserialize, Serialize};
use aas_core::{AssetAdministrationShell, Submodel, SubmodelElement, Identifier, IdentifierType};
use crate::state::AppState;
use crate::error::ApiError;
use std::sync::Arc;

// Registry handlers
pub async fn list_aas(
    state: web::Data<Arc<AppState>>,
) -> ActixResult<HttpResponse, ApiError> {
    let descriptors = state.server.registry.list_aas().await?;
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
    state: web::Data<Arc<AppState>>,
    req: web::Json<RegisterAasRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    state
        .server
        .registry
        .register_aas(
            req.id.clone(),
            req.id_short.clone(),
            req.endpoints.clone(),
            req.asset_kind.clone(),
            req.global_asset_id.clone(),
        )
        .await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_aas_descriptor(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let descriptor = state.server.registry.get_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(descriptor))
}

pub async fn update_aas_descriptor(
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
    query: web::Query<SearchQuery>,
) -> ActixResult<HttpResponse, ApiError> {
    let descriptors = state.server.registry.search_aas(&query.q).await?;
    Ok(HttpResponse::Ok().json(descriptors))
}

// Shell handlers
pub async fn get_shell(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let shell = state.server.get_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(shell))
}

pub async fn update_shell(
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    state.server.delete_aas(&aas_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

// Submodel handlers
pub async fn list_submodels(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let shell = state.server.get_aas(&aas_id).await?;
    
    let submodel_refs = shell.submodels.unwrap_or_default();
    let mut submodels = Vec::new();
    
    for submodel_ref in submodel_refs {
        if let Some(key) = submodel_ref.keys.first() {
            let submodel = state
                .server
                .get_submodel(&aas_id, &key.value)
                .await?;
            submodels.push(submodel);
        }
    }
    
    Ok(HttpResponse::Ok().json(submodels))
}

pub async fn create_submodel(
    state: web::Data<Arc<AppState>>,
    path: web::Path<String>,
    req: web::Json<Submodel>,
) -> ActixResult<HttpResponse, ApiError> {
    let aas_id = path.into_inner();
    let submodel = req.into_inner();
    state.server.create_submodel(&aas_id, submodel).await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_submodel(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let submodel = state.server.get_submodel(&aas_id, &submodel_id).await?;
    Ok(HttpResponse::Ok().json(submodel))
}

pub async fn update_submodel(
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    state.server.delete_submodel(&aas_id, &submodel_id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "deleted" })))
}

// SubmodelElement handlers
pub async fn list_submodel_elements(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(String, String)>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let submodel = state.server.get_submodel(&aas_id, &submodel_id).await?;
    let elements = submodel.submodel_elements.unwrap_or_default();
    Ok(HttpResponse::Ok().json(elements))
}

pub async fn create_submodel_element(
    state: web::Data<Arc<AppState>>,
    path: web::Path<(String, String)>,
    req: web::Json<SubmodelElement>,
) -> ActixResult<HttpResponse, ApiError> {
    let (aas_id, submodel_id) = path.into_inner();
    let element = req.into_inner();
    state
        .server
        .create_submodel_element(&aas_id, &submodel_id, element)
        .await?;
    Ok(HttpResponse::Created().json(serde_json::json!({ "status": "created" })))
}

pub async fn get_submodel_element(
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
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
    state: web::Data<Arc<AppState>>,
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
    _state: web::Data<Arc<AppState>>,
    _req: web::Json<OpcuaConnectRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "connected",
        "message": "OPC UA connector will be implemented"
    })))
}

pub async fn list_opcua_mappings(
    _state: web::Data<Arc<AppState>>,
) -> ActixResult<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(Vec::<serde_json::Value>::new()))
}

#[derive(Deserialize)]
pub struct OpcuaMappingRequest {
    pub aas_id: String,
    pub submodel_id: String,
    pub opcua_node_id: String,
}

pub async fn create_opcua_mapping(
    _state: web::Data<Arc<AppState>>,
    _req: web::Json<OpcuaMappingRequest>,
) -> ActixResult<HttpResponse, ApiError> {
    Ok(HttpResponse::Created().json(serde_json::json!({
        "status": "created",
        "message": "OPC UA mapping will be implemented"
    })))
}

pub async fn delete_opcua_mapping(
    _state: web::Data<Arc<AppState>>,
    _path: web::Path<String>,
) -> ActixResult<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "deleted"
    })))
}

