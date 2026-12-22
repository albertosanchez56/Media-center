//! Playlists de una sola biblioteca. Las apariciones no copian fichas ni abren archivos.

pub mod commands;
pub mod items;

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::Serialize;

use crate::db::Database;
use crate::library::now_iso;

const NAME_LIMIT: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    /// `None` si la fila no tiene una biblioteca de esta versión. No se reescribe.
    pub library: Option<String>,
}

pub fn list_playlists(db: &Database) -> Result<Vec<Playlist>, String> {
    db.with_connection(|connection| {
        let mut statement = connection
            .prepare("SELECT id, name, library FROM playlists ORDER BY name COLLATE NOCASE, id")?;
        let rows = statement.query_map([], |row| {
            let library: Option<String> = row.get(2)?;
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                library: usable_library(library),
            })
        })?;
        rows.collect()
    })
    .map_err(|_| "No se han podido leer las playlists.".to_string())
}

pub fn create_playlist(db: &Database, name: &str, library: &str) -> Result<Playlist, String> {
    let name = checked_name(name)?;
    let library = checked_library(library)?;
    let now = now_iso();
    db.with_connection(|connection| {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO playlists (name, description, library, source_url, created_at, updated_at)
             VALUES (?1, NULL, ?2, NULL, ?3, ?3)",
            params![name, library, now],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(Playlist {
            id,
            name,
            library: Some(library),
        })
    })
    .map_err(|_| "No se ha podido guardar la playlist.".to_string())
}

pub fn rename_playlist(db: &Database, id: i64, name: &str) -> Result<Playlist, String> {
    let name = checked_name(name)?;
    let now = now_iso();
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_playlist(&tx, id)?;
            let Some(current) = current else {
                return Ok(Err("La playlist no existe.".to_string()));
            };
            if current.library.is_none() {
                return Ok(Err(
                    "Esta playlist no tiene una biblioteca y no se modifica.".to_string(),
                ));
            }
            tx.execute(
                "UPDATE playlists SET name = ?1, updated_at = ?2 WHERE id = ?3",
                params![name, now, id],
            )?;
            tx.commit()?;
            Ok(Ok(Playlist {
                id,
                name,
                library: current.library,
            }))
        })
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    outcome
}

pub fn delete_playlist(db: &Database, id: i64) -> Result<(), String> {
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_playlist(&tx, id)?;
            let Some(current) = current else {
                return Ok(Err("La playlist no existe.".to_string()));
            };
            if current.library.is_none() {
                return Ok(Err(
                    "Esta playlist no tiene una biblioteca y no se modifica.".to_string(),
                ));
            }
            tx.execute("DELETE FROM playlists WHERE id = ?1", params![id])?;
            tx.commit()?;
            Ok(Ok(()))
        })
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    outcome
}

pub(crate) fn read_playlist(
    tx: &rusqlite::Transaction<'_>,
    id: i64,
) -> Result<Option<Playlist>, rusqlite::Error> {
    tx.query_row(
        "SELECT id, name, library FROM playlists WHERE id = ?1",
        params![id],
        |row| {
            let library: Option<String> = row.get(2)?;
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                library: usable_library(library),
            })
        },
    )
    .optional()
}

pub(crate) fn usable_library(library: Option<String>) -> Option<String> {
    match library.as_deref() {
        Some("music" | "video" | "movie") => library,
        _ => None,
    }
}

fn checked_library(library: &str) -> Result<String, String> {
    match library {
        "music" | "video" | "movie" => Ok(library.to_string()),
        _ => Err("La biblioteca no es válida.".into()),
    }
}

fn checked_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("El nombre de la playlist no puede estar vacío.".into());
    }
    if trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("El nombre de la playlist tiene que ser una sola línea.".into());
    }
    if trimmed.chars().count() > NAME_LIMIT {
        return Err("El nombre de la playlist es demasiado largo.".into());
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use rusqlite::params;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Scratch {
        path: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "mc-f61-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn database(scratch: &Scratch) -> Database {
        initialize(&scratch.path.join("library.db")).unwrap()
    }

    #[test]
    fn created_playlists_survive_reopen_and_keep_duplicate_names() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = create_playlist(&db, "  Viaje  ", "music").unwrap();
        let second = create_playlist(&db, "Viaje", "video").unwrap();
        assert_eq!(first.name, "Viaje");
        assert_ne!(first.id, second.id);
        drop(db);

        let reopened = database(&scratch);
        let listed = list_playlists(&reopened).unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].name, "Viaje");
        assert_eq!(listed[1].name, "Viaje");
        assert_eq!(listed[0].library.as_deref(), Some("music"));
        assert_eq!(listed[1].library.as_deref(), Some("video"));
    }

    #[test]
    fn rejects_missing_library_blank_name_and_long_name() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        assert_eq!(
            create_playlist(&db, "Lista", "").unwrap_err(),
            "La biblioteca no es válida."
        );
        assert_eq!(
            create_playlist(&db, "Lista", "mixed").unwrap_err(),
            "La biblioteca no es válida."
        );
        assert_eq!(
            create_playlist(&db, "   ", "music").unwrap_err(),
            "El nombre de la playlist no puede estar vacío."
        );
        let long = "á".repeat(1025);
        assert_eq!(
            create_playlist(&db, &long, "music").unwrap_err(),
            "El nombre de la playlist es demasiado largo."
        );
        assert!(list_playlists(&db).unwrap().is_empty());
        let accepted = create_playlist(&db, &"á".repeat(1024), "movie").unwrap();
        assert_eq!(accepted.name.chars().count(), 1024);
    }

    #[test]
    fn rename_uses_the_id_and_keeps_the_library() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = create_playlist(&db, "Igual", "music").unwrap();
        let second = create_playlist(&db, "Igual", "music").unwrap();
        let renamed = rename_playlist(&db, second.id, "  Ñandú 🎵  ").unwrap();
        assert_eq!(renamed.id, second.id);
        assert_eq!(renamed.name, "Ñandú 🎵");
        assert_eq!(renamed.library.as_deref(), Some("music"));
        let listed = list_playlists(&db).unwrap();
        let kept = listed
            .iter()
            .find(|playlist| playlist.id == first.id)
            .unwrap();
        assert_eq!(kept.name, "Igual");
    }

    #[test]
    fn delete_removes_appearances_and_keeps_the_card_and_the_file() {
        let scratch = Scratch::new();
        let media = scratch.path.join("tema.flac");
        fs::write(&media, b"audio-original").unwrap();
        let db = database(&scratch);
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO stored_files (
                    storage, path, path_key, size_bytes, modified_at, container, status, created_at, updated_at
                 ) VALUES ('managed', 'tema.flac', 'tema.flac', 14, '2026-12-22T00:00:00Z', 'flac', 'available', '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                [],
            )?;
            connection.execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, description, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES ('music', 'Tema', '', '', '', '', 0, '{}', '{}', '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                [],
            )?;
            let item = connection.last_insert_rowid();
            connection.execute(
                "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                 VALUES (?1, 1, 'primary', '2026-12-22T00:00:00Z')",
                params![item],
            )?;
            connection.execute(
                "INSERT INTO media_images (
                    media_item_id, source, relative_path, selected, created_at, updated_at
                 ) VALUES (?1, 'embedded', 'embedded/1.jpg', 1, '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                params![item],
            )?;
            Ok(())
        })
        .unwrap();
        let image = scratch.path.join("embedded-1.jpg");
        fs::write(&image, b"portada").unwrap();
        let playlist = create_playlist(&db, "Lista", "music").unwrap();
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, 1, 0)",
                params![playlist.id],
            )?;
            Ok(())
        })
        .unwrap();

        delete_playlist(&db, playlist.id).unwrap();
        let counts: (i64, i64, i64, i64) = db
            .with_connection(|connection| {
                Ok((
                    connection.query_row("SELECT COUNT(*) FROM playlists", [], |row| row.get(0))?,
                    connection
                        .query_row("SELECT COUNT(*) FROM playlist_items", [], |row| row.get(0))?,
                    connection
                        .query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))?,
                    connection
                        .query_row("SELECT COUNT(*) FROM media_images", [], |row| row.get(0))?,
                ))
            })
            .unwrap();
        assert_eq!(counts, (0, 0, 1, 1));
        assert_eq!(fs::read(&media).unwrap(), b"audio-original");
        assert_eq!(fs::read(&image).unwrap(), b"portada");
    }

    #[test]
    fn a_playlist_without_library_does_not_hide_the_others() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let kept = create_playlist(&db, "Visible", "music").unwrap();
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO playlists (name, library, created_at, updated_at)
                 VALUES ('Antigua', NULL, '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                [],
            )?;
            Ok(())
        })
        .unwrap();
        let listed = list_playlists(&db).unwrap();
        assert_eq!(listed.len(), 2);
        let legacy = listed
            .iter()
            .find(|playlist| playlist.name == "Antigua")
            .unwrap();
        assert_eq!(legacy.library, None);
        assert!(listed.iter().any(|playlist| playlist.id == kept.id));
        assert_eq!(
            rename_playlist(&db, legacy.id, "Otra").unwrap_err(),
            "Esta playlist no tiene una biblioteca y no se modifica."
        );
        assert_eq!(
            delete_playlist(&db, legacy.id).unwrap_err(),
            "Esta playlist no tiene una biblioteca y no se modifica."
        );
        let name: String = db
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT name FROM playlists WHERE id = ?1",
                    params![legacy.id],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert_eq!(name, "Antigua");
        let library: Option<String> = db
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT library FROM playlists WHERE id = ?1",
                    params![legacy.id],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert_eq!(library, None);
    }
}
