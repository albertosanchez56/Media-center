//! Comandos de playlists. Angular no ejecuta SQL.

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::db::Database;

use super::items::{PlaylistAppearance, add_items, list_items, remove_item, reorder_items};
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemsAddRequest {
    pub playlist_id: i64,
    pub media_item_ids: Vec<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemsRemoveRequest {
    pub playlist_id: i64,
    pub appearance_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItemsReorderRequest {
    pub playlist_id: i64,
    pub previous_ids: Vec<i64>,
    pub appearance_ids: Vec<i64>,
}

#[tauri::command]
pub fn playlist_items_list(
    app: AppHandle,
    request: PlaylistIdRequest,
) -> Result<Vec<PlaylistAppearance>, String> {
    let database = app.state::<Database>();
    list_items(database.inner(), request.id)
}

#[tauri::command]
pub fn playlist_items_add(
    app: AppHandle,
    request: PlaylistItemsAddRequest,
) -> Result<Vec<PlaylistAppearance>, String> {
    let database = app.state::<Database>();
    add_items(
        database.inner(),
        request.playlist_id,
        &request.media_item_ids,
    )
}

#[tauri::command]
pub fn playlist_items_remove(
    app: AppHandle,
    request: PlaylistItemsRemoveRequest,
) -> Result<Vec<PlaylistAppearance>, String> {
    let database = app.state::<Database>();
    remove_item(database.inner(), request.playlist_id, request.appearance_id)
}

#[tauri::command]
pub fn playlist_items_reorder(
    app: AppHandle,
    request: PlaylistItemsReorderRequest,
) -> Result<Vec<PlaylistAppearance>, String> {
    let database = app.state::<Database>();
    reorder_items(
        database.inner(),
        request.playlist_id,
        &request.previous_ids,
        &request.appearance_ids,
    )
}
