//! Comando de consulta. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::{LibraryCursor, LibraryPage, list_library, set_favorite};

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
