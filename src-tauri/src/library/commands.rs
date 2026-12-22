//! Comando de consulta. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::{
    CoverUpdateResult, ItemUpdateRequest, ItemUpdateResult, LibraryCursor, LibraryDetail,
    LibraryPage, RestoreCoverRequest, SetCoverRequest, get_item, list_library, restore_cover,
    set_cover, set_favorite, update_item,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryListRequest {
    pub library: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub favorites_only: bool,
    pub cursor: Option<LibraryCursor>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteRequest {
    pub id: i64,
    pub library: String,
    pub favorite: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailRequest {
    pub id: i64,
    pub library: String,
}

#[tauri::command]
pub fn library_list(app: AppHandle, request: LibraryListRequest) -> Result<LibraryPage, String> {
    let database = app.state::<Database>();
    list_library(
        database.inner(),
        &request.library,
        &request.query,
        request.favorites_only,
        request.cursor,
    )
}

#[tauri::command]
pub fn library_set_favorite(app: AppHandle, request: FavoriteRequest) -> Result<bool, String> {
    let database = app.state::<Database>();
    set_favorite(
        database.inner(),
        &request.library,
        request.id,
        request.favorite,
    )
}

#[tauri::command]
pub fn library_get_item(app: AppHandle, request: DetailRequest) -> Result<LibraryDetail, String> {
    let database = app.state::<Database>();
    get_item(database.inner(), &request.library, request.id)
}

#[tauri::command]
pub fn library_set_cover(
    app: AppHandle,
    request: SetCoverRequest,
) -> Result<CoverUpdateResult, String> {
    let database = app.state::<Database>();
    set_cover(database.inner(), &image_dir(&app)?, &request)
}

#[tauri::command]
pub fn library_restore_cover(
    app: AppHandle,
    request: RestoreCoverRequest,
) -> Result<CoverUpdateResult, String> {
    let database = app.state::<Database>();
    restore_cover(database.inner(), &image_dir(&app)?, &request)
}

fn image_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let local = app.path().app_local_data_dir().map_err(|error| {
        format!("No se ha podido resolver la carpeta de la aplicación: {error}")
    })?;
    Ok(crate::storage::InternalPaths::from_app_local_data(local).images)
}

#[tauri::command]
pub fn library_update_item(
    app: AppHandle,
    request: ItemUpdateRequest,
) -> Result<ItemUpdateResult, String> {
    let database = app.state::<Database>();
    update_item(database.inner(), &request)
}
