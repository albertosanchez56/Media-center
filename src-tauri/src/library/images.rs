//! Elige o restaura la imagen de una ficha.
//!
//! No abre el archivo multimedia, no reescribe `imported_snapshot` y no cambia
//! `user_edited_fields`. La copia nueva se borra si la transacción no la referencia.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::db::Database;
use crate::import::{delete_if_unreferenced, readable_image, store_user};
use crate::storage::is_reparse_point;
use crate::tags::COVER_LIMIT;

use super::picture::check_user_image;
use super::{CoverSource, LibraryDetail, cover_source_from, get_item, now_iso};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetCoverRequest {
    pub id: i64,
    pub library: String,
    pub path: String,
    pub base_cover: Option<String>,
    pub base_cover_source: Option<CoverSource>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreCoverRequest {
    pub id: i64,
    pub library: String,
    pub base_cover: Option<String>,
    pub base_cover_source: Option<CoverSource>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CoverUpdateResult {
    Saved { detail: LibraryDetail },
    Conflict { detail: LibraryDetail },
}

struct Selected {
    path: Option<String>,
    source: Option<CoverSource>,
}

enum Step {
    Saved(Vec<String>),
    Conflict,
    Missing,
    NoEmbedded,
    MissingFile,
    RolledBack,
}

pub fn set_cover(
    db: &Database,
    images: &Path,
    request: &SetCoverRequest,
) -> Result<CoverUpdateResult, String> {
    set_cover_inner(db, images, request, false)
}

#[cfg(test)]
pub fn set_cover_uncommitted(
    db: &Database,
    images: &Path,
    request: &SetCoverRequest,
) -> Result<CoverUpdateResult, String> {
    set_cover_inner(db, images, request, true)
}

fn set_cover_inner(
    db: &Database,
    images: &Path,
    request: &SetCoverRequest,
    fail_before_commit: bool,
) -> Result<CoverUpdateResult, String> {
    valid_library(&request.library)?;
    let bytes = read_chosen(Path::new(&request.path))?;
    let extension = check_user_image(&bytes)?;
    let relative = store_user(images, &fresh_stem(), &bytes, extension)?;
    let step = apply_user(db, request, &relative, fail_before_commit);
    if !matches!(step, Ok(Step::Saved(_))) {
        let _ = delete_if_unreferenced(db, images, &relative);
    }
    finish(db, &request.library, request.id, step, images)
}

pub fn restore_cover(
    db: &Database,
    images: &Path,
    request: &RestoreCoverRequest,
) -> Result<CoverUpdateResult, String> {
    valid_library(&request.library)?;
    let step = apply_restore(db, images, request);
    finish(db, &request.library, request.id, step, images)
}

fn finish(
    db: &Database,
    library: &str,
    id: i64,
    step: Result<Step, String>,
    images: &Path,
) -> Result<CoverUpdateResult, String> {
    match step? {
        Step::Saved(removed) => {
            for relative in removed {
                let _ = delete_if_unreferenced(db, images, &relative);
            }
            Ok(CoverUpdateResult::Saved {
                detail: get_item(db, library, id)?,
            })
        }
        Step::Conflict => Ok(CoverUpdateResult::Conflict {
            detail: get_item(db, library, id)?,
        }),
        Step::Missing => Err("La ficha no está en esta biblioteca.".into()),
        Step::NoEmbedded => Err("Esta ficha no tiene una portada incrustada.".into()),
        Step::MissingFile => Err("La portada incrustada ya no está.".into()),
        Step::RolledBack => Err("No se ha podido guardar la portada.".into()),
    }
}

fn apply_user(
    db: &Database,
    request: &SetCoverRequest,
    relative: &str,
    fail_before_commit: bool,
) -> Result<Step, String> {
    db.with_connection(|connection| {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !card_exists(&tx, request.id, &request.library)? {
            return Ok(Step::Missing);
        }
        let current = selected_cover(&tx, request.id)?;
        if !same_base(&current, &request.base_cover, request.base_cover_source) {
            return Ok(Step::Conflict);
        }
        let previous = user_paths(&tx, request.id)?;
        let now = now_iso();
        tx.execute(
            "UPDATE media_images SET selected = 0, updated_at = ?1
             WHERE media_item_id = ?2 AND selected = 1",
            params![now, request.id],
        )?;
        tx.execute(
            "INSERT INTO media_images (
                media_item_id, source, relative_path, selected, created_at, updated_at
             ) VALUES (?1, 'user', ?2, 1, ?3, ?3)",
            params![request.id, relative, now],
        )?;
        let inserted = tx.last_insert_rowid();
        tx.execute(
            "DELETE FROM media_images
             WHERE media_item_id = ?1 AND source = 'user' AND id <> ?2",
            params![request.id, inserted],
        )?;
        if selected_count(&tx, request.id)? != 1 {
            return Err(rusqlite::Error::InvalidColumnName("selected".into()));
        }
        if fail_before_commit {
            return Ok(Step::RolledBack);
        }
        tx.commit()?;
        Ok(Step::Saved(previous))
    })
    .map_err(|error| error.to_string())
}

fn apply_restore(
    db: &Database,
    images: &Path,
    request: &RestoreCoverRequest,
) -> Result<Step, String> {
    db.with_connection(|connection| {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !card_exists(&tx, request.id, &request.library)? {
            return Ok(Step::Missing);
        }
        let current = selected_cover(&tx, request.id)?;
        if !same_base(&current, &request.base_cover, request.base_cover_source) {
            return Ok(Step::Conflict);
        }
        let Some((image_id, relative)) = embedded_cover(&tx, request.id)? else {
            return Ok(Step::NoEmbedded);
        };
        if current.source == Some(CoverSource::Embedded)
            && current.path.as_deref() == Some(relative.as_str())
        {
            return Ok(Step::Saved(Vec::new()));
        }
        if !readable_image(images, &relative) {
            return Ok(Step::MissingFile);
        }
        let now = now_iso();
        tx.execute(
            "UPDATE media_images SET selected = 0, updated_at = ?1
             WHERE media_item_id = ?2 AND selected = 1",
            params![now, request.id],
        )?;
        tx.execute(
            "UPDATE media_images SET selected = 1, updated_at = ?1 WHERE id = ?2",
            params![now, image_id],
        )?;
        if selected_count(&tx, request.id)? != 1 {
            return Err(rusqlite::Error::InvalidColumnName("selected".into()));
        }
        tx.commit()?;
        Ok(Step::Saved(Vec::new()))
    })
    .map_err(|error| error.to_string())
}

fn valid_library(library: &str) -> Result<(), String> {
    if matches!(library, "music" | "video" | "movie") {
        Ok(())
    } else {
        Err("La biblioteca no es válida.".into())
    }
}

fn read_chosen(path: &Path) -> Result<Vec<u8>, String> {
    if path.as_os_str().is_empty() || is_reparse_point(path) {
        return Err("No se puede usar este archivo.".into());
    }
    let metadata =
        fs::symlink_metadata(path).map_err(|_| "No se ha podido leer la imagen.".to_string())?;
    if !metadata.is_file() {
        return Err("No se puede usar este archivo.".into());
    }
    if metadata.len() > COVER_LIMIT as u64 {
        return Err("La imagen supera 8 MiB.".into());
    }
    if metadata.len() == 0 {
        return Err("El archivo no es una imagen admitida.".into());
    }
    let bytes = fs::read(path).map_err(|_| "No se ha podido leer la imagen.".to_string())?;
    if bytes.len() as u64 != metadata.len() {
        return Err("No se ha podido leer la imagen.".into());
    }
    Ok(bytes)
}

fn same_base(
    current: &Selected,
    base_path: &Option<String>,
    base_source: Option<CoverSource>,
) -> bool {
    let path = base_path
        .as_ref()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty());
    current.path.as_deref() == path && current.source == base_source
}

fn card_exists(
    connection: &rusqlite::Connection,
    id: i64,
    library: &str,
) -> rusqlite::Result<bool> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM media_items WHERE id = ?1 AND library = ?2",
        params![id, library],
        |row| row.get(0),
    )?;
    Ok(count == 1)
}

fn selected_cover(connection: &rusqlite::Connection, id: i64) -> rusqlite::Result<Selected> {
    let found = connection
        .query_row(
            "SELECT relative_path, source FROM media_images
             WHERE media_item_id = ?1 AND selected = 1",
            params![id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((path, source)) = found else {
        return Ok(Selected {
            path: None,
            source: None,
        });
    };
    let source = cover_source_from(Some(source))
        .map_err(|_| rusqlite::Error::InvalidColumnName("source".into()))?;
    Ok(Selected {
        path: Some(path),
        source,
    })
}

fn user_paths(connection: &rusqlite::Connection, id: i64) -> rusqlite::Result<Vec<String>> {
    let mut statement = connection.prepare(
        "SELECT relative_path FROM media_images WHERE media_item_id = ?1 AND source = 'user'",
    )?;
    let rows = statement.query_map(params![id], |row| row.get(0))?;
    rows.collect()
}

fn embedded_cover(
    connection: &rusqlite::Connection,
    id: i64,
) -> rusqlite::Result<Option<(i64, String)>> {
    connection
        .query_row(
            "SELECT id, relative_path FROM media_images
             WHERE media_item_id = ?1 AND source = 'embedded'
             ORDER BY id LIMIT 1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
}

fn selected_count(connection: &rusqlite::Connection, id: i64) -> rusqlite::Result<i64> {
    connection.query_row(
        "SELECT COUNT(*) FROM media_images WHERE media_item_id = ?1 AND selected = 1",
        params![id],
        |row| row.get(0),
    )
}

fn fresh_stem() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("card-{ticks}-{number}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use std::fs::File;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    const WHEN: &str = "2026-12-06T00:00:00.000Z";

    struct Scratch {
        path: std::path::PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "mc-f52-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        fn images(&self) -> std::path::PathBuf {
            self.path.join("images")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn jpeg() -> Vec<u8> {
        vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11,
            0x00, 0xFF, 0xD9,
        ]
    }

    fn database(scratch: &Scratch) -> Database {
        initialize(&scratch.path.join("library.db")).unwrap()
    }

    fn insert_card(db: &Database, library: &str, title: &str) -> i64 {
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, description, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, '', '', '', '', 0, '{\"title\":\"Cancion\"}', '{}', ?3, ?3)",
                params![library, title, WHEN],
            )?;
            Ok(connection.last_insert_rowid())
        })
        .unwrap()
    }

    fn insert_image(db: &Database, item: i64, source: &str, relative: &str, selected: i64) {
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO media_images (
                    media_item_id, source, relative_path, selected, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                params![item, source, relative, selected, WHEN],
            )
        })
        .unwrap();
    }

    fn write_image(scratch: &Scratch, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = scratch.path.join(name);
        let mut file = File::create(&path).unwrap();
        file.write_all(bytes).unwrap();
        path
    }

    fn place_embedded(scratch: &Scratch, relative: &str) {
        let path = scratch.images().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"embedded-bytes").unwrap();
    }

    fn rows(db: &Database, item: i64) -> Vec<(String, String, i64)> {
        db.with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT source, relative_path, selected FROM media_images
                 WHERE media_item_id = ?1 ORDER BY id",
            )?;
            let rows = statement.query_map(params![item], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?;
            rows.collect()
        })
        .unwrap()
    }

    fn request(
        id: i64,
        library: &str,
        path: &Path,
        cover: Option<&str>,
        source: Option<CoverSource>,
    ) -> SetCoverRequest {
        SetCoverRequest {
            id,
            library: library.into(),
            path: path.display().to_string(),
            base_cover: cover.map(str::to_string),
            base_cover_source: source,
        }
    }

    fn restore(id: i64, cover: Option<&str>, source: Option<CoverSource>) -> RestoreCoverRequest {
        RestoreCoverRequest {
            id,
            library: "music".into(),
            base_cover: cover.map(str::to_string),
            base_cover_source: source,
        }
    }

    #[test]
    fn a_card_without_a_cover_gains_one_user_image() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "music", "Cancion");
        let chosen = write_image(&scratch, "nota.txt", &jpeg());
        let saved = set_cover(
            &db,
            &scratch.images(),
            &request(item, "music", &chosen, None, None),
        )
        .unwrap();
        let CoverUpdateResult::Saved { detail } = saved else {
            panic!("conflicto");
        };
        assert_eq!(detail.selected_cover_source, Some(CoverSource::User));
        assert!(!detail.has_embedded_cover);
        let cover = detail.cover.unwrap();
        assert!(cover.starts_with("user/"));
        assert!(cover.ends_with(".jpg"));
        assert_eq!(rows(&db, item).len(), 1);
        assert_eq!(rows(&db, item)[0].2, 1);
    }

    #[test]
    fn replacing_keeps_the_embedded_file_and_restore_keeps_the_user_row() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "video", "Cancion");
        insert_image(&db, item, "embedded", "embedded/old.jpg", 1);
        place_embedded(&scratch, "embedded/old.jpg");
        let media = scratch.path.join("cancion.flac");
        fs::write(&media, b"audio").unwrap();
        let before = fs::metadata(&media).unwrap();
        let chosen = write_image(&scratch, "portada.png", &jpeg());
        let saved = set_cover(
            &db,
            &scratch.images(),
            &request(
                item,
                "video",
                &chosen,
                Some("embedded/old.jpg"),
                Some(CoverSource::Embedded),
            ),
        )
        .unwrap();
        let CoverUpdateResult::Saved { detail } = saved else {
            panic!("conflicto");
        };
        assert_eq!(detail.selected_cover_source, Some(CoverSource::User));
        assert!(detail.has_embedded_cover);
        let stored = rows(&db, item);
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[0], ("embedded".into(), "embedded/old.jpg".into(), 0));
        assert_eq!(stored[1].2, 1);
        assert_eq!(
            fs::read(scratch.images().join("embedded/old.jpg")).unwrap(),
            b"embedded-bytes"
        );
        let after = fs::metadata(&media).unwrap();
        assert_eq!(before.len(), after.len());
        assert_eq!(before.modified().unwrap(), after.modified().unwrap());
        let user_path = stored[1].1.clone();
        let restored = restore_cover(
            &db,
            &scratch.images(),
            &restore_for(item, "video", Some(&user_path), Some(CoverSource::User)),
        )
        .unwrap();
        let CoverUpdateResult::Saved { detail } = restored else {
            panic!("conflicto");
        };
        assert_eq!(detail.cover.as_deref(), Some("embedded/old.jpg"));
        assert_eq!(detail.selected_cover_source, Some(CoverSource::Embedded));
        let again = rows(&db, item);
        assert_eq!(again[0].2, 1);
        assert_eq!(again[1].0, "user");
        assert_eq!(again[1].2, 0);
        assert!(scratch.images().join(&user_path).is_file());
        let repeated = restore_cover(
            &db,
            &scratch.images(),
            &restore_for(
                item,
                "video",
                Some("embedded/old.jpg"),
                Some(CoverSource::Embedded),
            ),
        )
        .unwrap();
        assert!(matches!(repeated, CoverUpdateResult::Saved { .. }));
        assert_eq!(rows(&db, item).iter().filter(|row| row.2 == 1).count(), 1);
    }

    fn restore_for(
        id: i64,
        library: &str,
        cover: Option<&str>,
        source: Option<CoverSource>,
    ) -> RestoreCoverRequest {
        RestoreCoverRequest {
            id,
            library: library.into(),
            base_cover: cover.map(str::to_string),
            base_cover_source: source,
        }
    }

    #[test]
    fn restore_conflicts_when_the_cover_changed_and_does_not_select_a_missing_file() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "music", "Cancion");
        insert_image(&db, item, "embedded", "embedded/old.jpg", 0);
        insert_image(&db, item, "user", "user/one.jpg", 1);
        place_embedded(&scratch, "embedded/old.jpg");
        fs::create_dir_all(scratch.images().join("user")).unwrap();
        fs::write(scratch.images().join("user/one.jpg"), b"one").unwrap();
        let stale = restore_cover(
            &db,
            &scratch.images(),
            &restore(item, Some("embedded/old.jpg"), Some(CoverSource::Embedded)),
        )
        .unwrap();
        assert!(matches!(stale, CoverUpdateResult::Conflict { .. }));
        assert_eq!(rows(&db, item)[1].2, 1);
        fs::remove_file(scratch.images().join("embedded/old.jpg")).unwrap();
        let missing = restore_cover(
            &db,
            &scratch.images(),
            &restore(item, Some("user/one.jpg"), Some(CoverSource::User)),
        );
        assert_eq!(missing.unwrap_err(), "La portada incrustada ya no está.");
        assert_eq!(rows(&db, item)[1].2, 1);
    }

    #[test]
    fn two_cards_keep_independent_images_and_a_favorite_is_not_a_conflict() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let music = insert_card(&db, "music", "Cancion");
        let video = insert_card(&db, "video", "Cancion");
        insert_image(&db, music, "embedded", "embedded/music.jpg", 1);
        insert_image(&db, video, "embedded", "embedded/video.jpg", 1);
        place_embedded(&scratch, "embedded/music.jpg");
        place_embedded(&scratch, "embedded/video.jpg");
        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET favorite = 1, updated_at = ?1 WHERE id = ?2",
                params![WHEN, music],
            )
        })
        .unwrap();
        let chosen = write_image(&scratch, "otra.jpg", &jpeg());
        let saved = set_cover(
            &db,
            &scratch.images(),
            &request(
                music,
                "music",
                &chosen,
                Some("embedded/music.jpg"),
                Some(CoverSource::Embedded),
            ),
        )
        .unwrap();
        assert!(matches!(saved, CoverUpdateResult::Saved { .. }));
        assert_eq!(
            rows(&db, video),
            vec![("embedded".into(), "embedded/video.jpg".into(), 1)]
        );
        let snapshot: String = db
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT imported_snapshot || user_edited_fields FROM media_items WHERE id = ?1",
                    [music],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert_eq!(snapshot, "{\"title\":\"Cancion\"}{}");
    }

    #[test]
    fn invalid_truncated_huge_and_missing_files_do_not_write() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "music", "Cancion");
        let text = write_image(&scratch, "mala.jpg", b"hola");
        assert!(
            set_cover(
                &db,
                &scratch.images(),
                &request(item, "music", &text, None, None)
            )
            .is_err()
        );
        let cut = write_image(&scratch, "corta.jpg", &jpeg()[..10]);
        assert_eq!(
            set_cover(
                &db,
                &scratch.images(),
                &request(item, "music", &cut, None, None)
            )
            .unwrap_err(),
            "La imagen está incompleta o dañada."
        );
        let huge = scratch.path.join("grande.jpg");
        File::create(&huge)
            .unwrap()
            .set_len(COVER_LIMIT as u64 + 1)
            .unwrap();
        assert_eq!(
            set_cover(
                &db,
                &scratch.images(),
                &request(item, "music", &huge, None, None)
            )
            .unwrap_err(),
            "La imagen supera 8 MiB."
        );
        let missing = scratch.path.join("ausente.jpg");
        assert!(
            set_cover(
                &db,
                &scratch.images(),
                &request(item, "music", &missing, None, None)
            )
            .is_err()
        );
        assert!(rows(&db, item).is_empty());
        assert!(
            !scratch.images().join("user").exists()
                || fs::read_dir(scratch.images().join("user"))
                    .unwrap()
                    .next()
                    .is_none()
        );
    }

    #[test]
    fn a_failed_commit_removes_the_new_file_and_never_overwrites() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "movie", "Cancion");
        insert_image(&db, item, "embedded", "embedded/old.jpg", 1);
        let chosen = write_image(&scratch, "nueva.jpg", &jpeg());
        let error = set_cover_uncommitted(
            &db,
            &scratch.images(),
            &request(
                item,
                "movie",
                &chosen,
                Some("embedded/old.jpg"),
                Some(CoverSource::Embedded),
            ),
        )
        .unwrap_err();
        assert_eq!(error, "No se ha podido guardar la portada.");
        assert_eq!(
            rows(&db, item),
            vec![("embedded".into(), "embedded/old.jpg".into(), 1)]
        );
        let user_dir = scratch.images().join("user");
        if user_dir.exists() {
            assert!(fs::read_dir(&user_dir).unwrap().next().is_none());
        }
        let occupied = user_dir.join("card-fijo.jpg");
        fs::create_dir_all(&user_dir).unwrap();
        fs::write(&occupied, b"viejo").unwrap();
        let stored = store_user(&scratch.images(), "card-fijo", b"nuevo", "jpg").unwrap();
        assert_ne!(stored, "user/card-fijo.jpg");
        assert_eq!(fs::read(&occupied).unwrap(), b"viejo");
        assert_eq!(fs::read(scratch.images().join(&stored)).unwrap(), b"nuevo");
    }

    #[test]
    fn a_newer_cover_conflicts_and_the_new_file_is_removed() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let item = insert_card(&db, "music", "Cancion");
        let chosen = write_image(&scratch, "nueva.jpg", &jpeg());
        let conflict = set_cover(
            &db,
            &scratch.images(),
            &request(
                item,
                "music",
                &chosen,
                Some("user/otra.jpg"),
                Some(CoverSource::User),
            ),
        )
        .unwrap();
        assert!(matches!(conflict, CoverUpdateResult::Conflict { .. }));
        assert!(rows(&db, item).is_empty());
        let user_dir = scratch.images().join("user");
        if user_dir.exists() {
            assert!(fs::read_dir(user_dir).unwrap().next().is_none());
        }
    }
}
