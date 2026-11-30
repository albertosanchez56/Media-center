//! Comando de consulta. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::{LibraryCursor, LibraryPage, list_library};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryListRequest {
    pub library: String,
    #[serde(default)]
    pub query: String,
    pub cursor: Option<LibraryCursor>,
}

#[tauri::command]
pub fn library_list(app: AppHandle, request: LibraryListRequest) -> Result<LibraryPage, String> {
    let database = app.state::<Database>();
    list_library(
        database.inner(),
        &request.library,
        &request.query,
        request.cursor,
    )
}
