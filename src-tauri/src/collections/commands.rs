//! Comandos de colecciones. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::{
    Collection, CollectionCursor, CollectionPage, add_items, create_collection, delete_collection,
    get_collection, list_collections, list_items, remove_item, update_collection,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionLibraryRequest {
    pub library: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionCreateRequest {
    pub name: String,
    pub library: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionUpdateRequest {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionIdRequest {
    pub id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionItemsListRequest {
    pub collection_id: i64,
    pub sort: String,
    pub cursor: Option<CollectionCursor>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionItemsAddRequest {
    pub collection_id: i64,
    pub media_item_ids: Vec<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionItemsRemoveRequest {
    pub collection_id: i64,
    pub media_item_id: i64,
}

#[tauri::command]
pub fn collection_list(
    app: AppHandle,
    request: CollectionLibraryRequest,
) -> Result<Vec<Collection>, String> {
    let database = app.state::<Database>();
    list_collections(database.inner(), &request.library)
}

#[tauri::command]
pub fn collection_create(
    app: AppHandle,
    request: CollectionCreateRequest,
) -> Result<Collection, String> {
    let database = app.state::<Database>();
    create_collection(
        database.inner(),
        &request.name,
        &request.library,
        request.description.as_deref(),
    )
}

#[tauri::command]
pub fn collection_get(app: AppHandle, request: CollectionIdRequest) -> Result<Collection, String> {
    let database = app.state::<Database>();
    get_collection(database.inner(), request.id)
}

#[tauri::command]
pub fn collection_update(
    app: AppHandle,
    request: CollectionUpdateRequest,
) -> Result<Collection, String> {
    let database = app.state::<Database>();
    update_collection(
        database.inner(),
        request.id,
        &request.name,
        request.description.as_deref(),
    )
}

#[tauri::command]
pub fn collection_delete(app: AppHandle, request: CollectionIdRequest) -> Result<(), String> {
    let database = app.state::<Database>();
    delete_collection(database.inner(), request.id)
}

#[tauri::command]
pub fn collection_items_list(
    app: AppHandle,
    request: CollectionItemsListRequest,
) -> Result<CollectionPage, String> {
    let database = app.state::<Database>();
    list_items(
        database.inner(),
        request.collection_id,
        &request.sort,
        request.cursor,
    )
}

#[tauri::command]
pub fn collection_items_add(
    app: AppHandle,
    request: CollectionItemsAddRequest,
) -> Result<Collection, String> {
    let database = app.state::<Database>();
    add_items(
        database.inner(),
        request.collection_id,
        &request.media_item_ids,
    )
}

#[tauri::command]
pub fn collection_items_remove(
    app: AppHandle,
    request: CollectionItemsRemoveRequest,
) -> Result<Collection, String> {
    let database = app.state::<Database>();
    remove_item(
        database.inner(),
        request.collection_id,
        request.media_item_id,
    )
}
