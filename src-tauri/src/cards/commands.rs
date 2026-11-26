//! Alta y baja de una ficha. La baja no borra el archivo multimedia.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::db::Database;
use crate::import::{self, commands as import_commands};
use crate::storage;

use super::{add_card, delete_card, select_image};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCardRequest {
    pub library: String,
    pub path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardRequest {
    pub item_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectImageRequest {
    pub item_id: i64,
    pub image_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardReport {
    pub item_id: i64,
    pub library: String,
    pub title: String,
    pub message: String,
}

#[tauri::command]
pub fn library_add_card(app: AppHandle, request: AddCardRequest) -> Result<CardReport, String> {
    let (database, managed, images) = places(&app)?;
    let created = add_card(
        database.inner(),
        &managed,
        &images,
        &request.library,
        PathBuf::from(&request.path).as_path(),
    )?;
    Ok(CardReport {
        item_id: created.id,
        library: created.library,
        title: created.title,
        message: "La ficha se ha guardado. La lista de la biblioteca se mostrará más adelante."
            .into(),
    })
}

#[tauri::command]
pub fn library_select_image(app: AppHandle, request: SelectImageRequest) -> Result<(), String> {
    let (database, _managed, _images) = places(&app)?;
    select_image(database.inner(), request.item_id, request.image_id)
}

#[tauri::command]
pub fn library_delete_card(app: AppHandle, request: DeleteCardRequest) -> Result<(), String> {
    let (database, _managed, images) = places(&app)?;
    delete_card(database.inner(), &images, request.item_id)
}

fn places(app: &AppHandle) -> Result<(tauri::State<'_, Database>, PathBuf, PathBuf), String> {
    let storage_file = import_commands::storage_file(app)?;
    let managed =
        import::ensure_managed_folder(&storage_file, &import_commands::forbidden_roots(app))?;
    let local = app.path().app_local_data_dir().map_err(|error| {
        format!("No se ha podido resolver la carpeta de la aplicación: {error}")
    })?;
    let images = storage::InternalPaths::from_app_local_data(local).images;
    Ok((app.state(), managed, images))
}
