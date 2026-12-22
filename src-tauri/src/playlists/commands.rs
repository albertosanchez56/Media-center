//! Comandos de playlists. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::{Playlist, create_playlist, delete_playlist, list_playlists, rename_playlist};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistCreateRequest {
    pub name: String,
    pub library: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistRenameRequest {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistIdRequest {
    pub id: i64,
}

#[tauri::command]
pub fn playlist_list(app: AppHandle) -> Result<Vec<Playlist>, String> {
    let database = app.state::<Database>();
    list_playlists(database.inner())
}

#[tauri::command]
pub fn playlist_create(app: AppHandle, request: PlaylistCreateRequest) -> Result<Playlist, String> {
    let database = app.state::<Database>();
    create_playlist(database.inner(), &request.name, &request.library)
}

#[tauri::command]
pub fn playlist_rename(app: AppHandle, request: PlaylistRenameRequest) -> Result<Playlist, String> {
    let database = app.state::<Database>();
    rename_playlist(database.inner(), request.id, &request.name)
}

#[tauri::command]
pub fn playlist_delete(app: AppHandle, request: PlaylistIdRequest) -> Result<(), String> {
    let database = app.state::<Database>();
    delete_playlist(database.inner(), request.id)
}
