//! Segunda ficha de un archivo ya administrado.
//!
//! No copia el multimedia y no usa la ruta original de la importación como
//! prueba de identidad. La lectura de etiquetas y la portada ocurren fuera de
//! la transacción.

pub mod commands;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, TransactionBehavior, params};

use crate::db::Database;
use crate::import::{self, win};
use crate::storage;
use crate::tags;

#[derive(Debug)]
pub struct CreatedCard {
    pub id: i64,
    pub library: String,
    pub title: String,
}

struct Record {
    id: i64,
    storage: String,
    path: String,
    path_key: String,
    size_bytes: i64,
    modified_at: String,
    content_hash: Option<String>,
    file_id: Option<String>,
    status: String,
}

pub fn add_card(
    db: &Database,
    managed: &Path,
    images: &Path,
    library: &str,
    selected: &Path,
) -> Result<CreatedCard, String> {
    add_card_inner(db, managed, images, library, selected, false)
}

pub fn delete_card(db: &Database, images: &Path, item_id: i64) -> Result<(), String> {
    let paths = image_paths(db, item_id)?;
    let removed = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let exists: i64 = tx.query_row(
                "SELECT COUNT(*) FROM media_items WHERE id = ?1",
                params![item_id],
                |row| row.get(0),
            )?;
            if exists != 1 {
                return Ok(false);
            }
            tx.execute("DELETE FROM media_items WHERE id = ?1", params![item_id])?;
            tx.commit()?;
            Ok(true)
        })
        .map_err(|error| error.to_string())?;
    if !removed {
        return Err("No existe esa ficha.".into());
    }
    for relative in paths {
        import::delete_if_unreferenced(db, images, &relative)?;
    }
    Ok(())
}

pub fn select_image(db: &Database, item_id: i64, image_id: i64) -> Result<(), String> {
    db.with_connection(|connection| {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let owner: Option<i64> = tx
            .query_row(
                "SELECT media_item_id FROM media_images WHERE id = ?1",
                params![image_id],
                |row| row.get(0),
            )
            .optional()?;
        if owner != Some(item_id) {
            return Ok(false);
        }
        tx.execute(
            "UPDATE media_images SET selected = 0, updated_at = ?1 WHERE media_item_id = ?2",
            params![now_iso(), item_id],
        )?;
        tx.execute(
            "UPDATE media_images SET selected = 1, updated_at = ?1 WHERE id = ?2",
            params![now_iso(), image_id],
        )?;
        tx.commit()?;
        Ok(true)
    })
    .map_err(|error| error.to_string())
    .and_then(|updated| {
        if updated {
            Ok(())
        } else {
            Err("La imagen no pertenece a esta ficha.".into())
        }
    })
}

fn add_card_inner(
    db: &Database,
    managed: &Path,
    images: &Path,
    library: &str,
    selected: &Path,
    fail_before_commit: bool,
) -> Result<CreatedCard, String> {
    let library = valid_library(library)?;
    let record = identify(db, managed, selected)?;
    if library_count(db, record.id, library)? > 0 {
        return Err("Esta biblioteca ya tiene una ficha de este archivo.".into());
    }
    let fallback = title_of(&record.path);
    let draft = tags::read_card(selected, library, &fallback);
    let cover = match draft.cover.as_ref() {
        Some(image) => {
            import::store_named(db, images, &cover_stem(), &image.bytes, image.extension)?
        }
        None => None,
    };
    let relative = cover.as_ref().map(|item| item.relative.clone());
    let created = commit_card(
        db,
        managed,
        selected,
        record.id,
        library,
        &draft,
        relative.as_deref(),
        fail_before_commit,
    );
    if created.is_err()
        && let Some(cover) = cover.as_ref().filter(|item| item.created)
    {
        let _ = import::delete_if_unreferenced(db, images, &cover.relative);
    }
    created
}

fn commit_card(
    db: &Database,
    managed: &Path,
    selected: &Path,
    stored_id: i64,
    library: &str,
    draft: &tags::CardDraft,
    cover_relative: Option<&str>,
    fail_before_commit: bool,
) -> Result<CreatedCard, String> {
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let Some(record) = load_record(&tx, stored_id)? else {
                return Ok(Err(
                    "El archivo ya no está registrado. No se crea otra ficha.".into(),
                ));
            };
            if let Err(message) = matches_disk(managed, selected, &record) {
                return Ok(Err(message));
            }
            if count_in_library(&tx, record.id, library)? > 0 {
                return Ok(Err(
                    "Esta biblioteca ya tiene una ficha de este archivo.".into()
                ));
            }
            let now = now_iso();
            tx.execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, year, description, duration_ms,
                    favorite, imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, '{}', ?10, ?10)",
                params![
                    library,
                    draft.title,
                    draft.artist,
                    draft.album,
                    draft.genre,
                    draft.year,
                    draft.description,
                    draft.duration_ms,
                    draft.snapshot,
                    now
                ],
            )?;
            let item_id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                 VALUES (?1, ?2, 'primary', ?3)",
                params![item_id, record.id, now],
            )?;
            if let Some(relative) = cover_relative {
                tx.execute(
                    "INSERT INTO media_images (
                        media_item_id, source, relative_path, selected, created_at, updated_at
                     ) VALUES (?1, 'embedded', ?2, 1, ?3, ?3)",
                    params![item_id, relative, now],
                )?;
            }
            if fail_before_commit {
                return Ok(Err("El alta no se ha confirmado.".into()));
            }
            tx.commit()?;
            Ok(Ok(CreatedCard {
                id: item_id,
                library: library.to_string(),
                title: draft.title.clone(),
            }))
        })
        .map_err(|error| error.to_string())?;
    outcome
}

fn identify(db: &Database, managed: &Path, selected: &Path) -> Result<Record, String> {
    if !managed.is_dir() || storage::is_reparse_point(managed) {
        return Err("La carpeta administrada no está disponible.".into());
    }
    if !win::is_inside(managed, selected)? {
        return Err("El archivo no está en la carpeta administrada.".into());
    }
    if storage::is_reparse_point(selected) {
        return Err("El archivo es un enlace o un punto de unión.".into());
    }
    if !selected.is_file() {
        return Err("El archivo no está en la carpeta administrada.".into());
    }
    let key = win::path_key(selected)?;
    let record = db
        .with_connection(|connection| load_by_key(connection, &key))
        .map_err(|error| error.to_string())?;
    let Some(record) = record else {
        return Err("Este archivo no está registrado en la biblioteca.".into());
    };
    matches_disk(managed, selected, &record)?;
    Ok(record)
}

fn matches_disk(managed: &Path, selected: &Path, record: &Record) -> Result<(), String> {
    if record.storage != "managed" || record.status != "available" {
        return Err("El archivo no está disponible en la carpeta administrada.".into());
    }
    if storage::is_reparse_point(selected) || storage::is_reparse_point(managed) {
        return Err("El archivo es un enlace o un punto de unión.".into());
    }
    let selected_key = win::path_key(selected)?;
    if selected_key != record.path_key {
        return Err("El archivo no corresponde al registro.".into());
    }
    let resolved = import::resolve_managed(managed, &record.path)?;
    if storage::is_reparse_point(&resolved) || !resolved.is_file() {
        return Err("El archivo es un enlace o ya no está en la carpeta administrada.".into());
    }
    if win::path_key(&resolved)? != record.path_key {
        return Err("El registro no corresponde a la ubicación administrada.".into());
    }
    let facts = win::destination_facts(&resolved)
        .map_err(|_| "No se ha podido comprobar el archivo. No se crea otra ficha.".to_string())?;
    if facts.size as i64 != record.size_bytes || facts.modified != record.modified_at {
        return Err("El archivo no coincide con el registro. No se crea otra ficha.".into());
    }
    match (&record.file_id, win::file_id_of(&facts)) {
        (Some(stored), Some(current)) if stored == &current => {}
        (Some(_), _) => {
            return Err(
                "La identidad del archivo no coincide con el registro. No se crea otra ficha."
                    .into(),
            );
        }
        (None, _) => {}
    }
    if let Some(expected) = &record.content_hash {
        let current = win::hash_path(&resolved).map_err(|_| {
            "No se ha podido comprobar el contenido. No se crea otra ficha.".to_string()
        })?;
        if current != *expected {
            return Err(
                "El contenido del archivo no coincide con el registro. No se crea otra ficha."
                    .into(),
            );
        }
    }
    Ok(())
}

fn load_by_key(
    connection: &rusqlite::Connection,
    path_key: &str,
) -> rusqlite::Result<Option<Record>> {
    connection
        .query_row(
            "SELECT id, storage, path, path_key, size_bytes, modified_at, content_hash, file_id, status
             FROM stored_files WHERE path_key = ?1",
            params![path_key],
            read_record,
        )
        .optional()
}

fn load_record(tx: &rusqlite::Transaction<'_>, id: i64) -> rusqlite::Result<Option<Record>> {
    tx.query_row(
        "SELECT id, storage, path, path_key, size_bytes, modified_at, content_hash, file_id, status
         FROM stored_files WHERE id = ?1",
        params![id],
        read_record,
    )
    .optional()
}

fn read_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<Record> {
    Ok(Record {
        id: row.get(0)?,
        storage: row.get(1)?,
        path: row.get(2)?,
        path_key: row.get(3)?,
        size_bytes: row.get(4)?,
        modified_at: row.get(5)?,
        content_hash: row.get(6)?,
        file_id: row.get(7)?,
        status: row.get(8)?,
    })
}

fn library_count(db: &Database, stored_id: i64, library: &str) -> Result<i64, String> {
    db.with_connection(|connection| count_in_library(connection, stored_id, library))
        .map_err(|error| error.to_string())
}

fn count_in_library(
    connection: &rusqlite::Connection,
    stored_id: i64,
    library: &str,
) -> rusqlite::Result<i64> {
    connection.query_row(
        "SELECT COUNT(*) FROM item_files AS link
         JOIN media_items AS item ON item.id = link.media_item_id
         WHERE link.stored_file_id = ?1 AND link.role = 'primary' AND item.library = ?2",
        params![stored_id, library],
        |row| row.get(0),
    )
}

fn image_paths(db: &Database, item_id: i64) -> Result<Vec<String>, String> {
    db.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT relative_path FROM media_images WHERE media_item_id = ?1 ORDER BY id",
        )?;
        let rows = statement.query_map(params![item_id], |row| row.get(0))?;
        rows.collect()
    })
    .map_err(|error| error.to_string())
}

fn valid_library(library: &str) -> Result<&str, String> {
    if matches!(library, "music" | "video" | "movie") {
        Ok(library)
    } else {
        Err("La biblioteca de destino no es válida.".into())
    }
}

fn title_of(relative: &str) -> String {
    Path::new(relative)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("Sin título")
        .to_string()
}

fn cover_stem() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("card-{ticks}-{number}")
}

fn now_iso() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    win::format_unix_millis(millis as u64)
}

#[cfg(test)]
pub fn add_card_failing(
    db: &Database,
    managed: &Path,
    images: &Path,
    library: &str,
    selected: &Path,
) -> Result<CreatedCard, String> {
    add_card_inner(db, managed, images, library, selected, true)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use super::*;
    use crate::import::{ImportHooks, Mode, import_paths};

    struct Scratch {
        path: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "mc-f35-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        fn child(&self, name: &str) -> PathBuf {
            self.path.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    struct Env {
        db: Database,
        managed: PathBuf,
        app_data: PathBuf,
        scratch: Scratch,
    }

    impl Env {
        fn new() -> Self {
            let scratch = Scratch::new();
            let managed = scratch.child("biblioteca");
            let app_data = scratch.child("appdata");
            fs::create_dir_all(&managed).unwrap();
            fs::create_dir_all(&app_data).unwrap();
            let db = crate::db::initialize(&scratch.child("library.db")).unwrap();
            Self {
                db,
                managed,
                app_data,
                scratch,
            }
        }

        fn images(&self) -> PathBuf {
            self.app_data.join("images")
        }
    }

    fn import_one(env: &Env, source: &Path) {
        let cancel = AtomicBool::new(false);
        let reports = import_paths(
            &env.db,
            &env.managed,
            &env.app_data,
            "music",
            Mode::Copy,
            &[source.to_path_buf()],
            false,
            &cancel,
            &mut ImportHooks::default(),
            &mut |_| {},
        );
        assert_eq!(reports[0].state, "completed", "{}", reports[0].message);
    }

    fn query<T>(
        db: &Database,
        map: impl FnOnce(&mut rusqlite::Connection) -> rusqlite::Result<T>,
    ) -> T {
        db.with_connection(map).unwrap()
    }

    fn counts(env: &Env) -> (i64, i64, i64) {
        query(&env.db, |connection| {
            let items: i64 =
                connection.query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))?;
            let files: i64 =
                connection.query_row("SELECT COUNT(*) FROM stored_files", [], |row| row.get(0))?;
            let links: i64 = connection.query_row(
                "SELECT COUNT(DISTINCT stored_file_id) FROM item_files WHERE role = 'primary'",
                [],
                |row| row.get(0),
            )?;
            Ok((items, files, links))
        })
    }

    #[test]
    fn a_managed_mp4_gets_a_second_card_without_copying_the_file() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        let original = fs::read(&source).unwrap();
        import_one(&env, &source);
        let managed_file = env.managed.join("concierto.mp4");
        let before = fs::read(&managed_file).unwrap();
        assert_eq!(before, original);

        env.db
            .with_connection(|connection| {
                connection.execute(
                    "UPDATE media_items
                     SET title = 'Editada', favorite = 1, user_edited_fields = '[\"title\",\"favorite\"]'
                     WHERE library = 'music'",
                    [],
                )?;
                Ok(())
            })
            .unwrap();

        let video = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file).unwrap();
        assert_eq!(video.library, "video");
        assert_eq!(video.title, "Cancion");
        assert_eq!(fs::read(&managed_file).unwrap(), original);
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(
            fs::read_dir(&env.managed)
                .unwrap()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "mp4"))
                .count(),
            1
        );
        assert_eq!(counts(&env), (2, 1, 1));

        let rows = query(&env.db, |connection| {
            let mut statement = connection.prepare(
                "SELECT item.library, item.title, item.favorite, item.user_edited_fields,
                        item.visual_preference, link.stored_file_id, link.role
                 FROM media_items AS item
                 JOIN item_files AS link ON link.media_item_id = item.id
                 ORDER BY item.id",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        });
        assert_eq!(rows[0].0, "music");
        assert_eq!(rows[0].1, "Editada");
        assert_eq!(rows[0].2, 1);
        assert_eq!(rows[0].3, "[\"title\",\"favorite\"]");
        assert_eq!(rows[1].0, "video");
        assert_eq!(rows[1].1, "Cancion");
        assert_eq!(rows[1].2, 0);
        assert_eq!(rows[1].3, "{}");
        assert_eq!(rows[0].4, None);
        assert_eq!(rows[1].4, None);
        assert_eq!(rows[0].5, rows[1].5);
        assert_eq!(rows[0].6, "primary");
        assert_eq!(rows[1].6, "primary");

        let images = query(&env.db, |connection| {
            let mut statement = connection.prepare(
                "SELECT item.library, image.relative_path, image.selected, image.source
                 FROM media_images AS image
                 JOIN media_items AS item ON item.id = image.media_item_id
                 ORDER BY image.id",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        });
        assert_eq!(images.len(), 2);
        assert_ne!(images[0].1, images[1].1);
        assert!(images.iter().all(|row| row.2 == 1 && row.3 == "embedded"));
        assert!(env.images().join(&images[0].1).is_file());
        assert!(env.images().join(&images[1].1).is_file());

        let operations: i64 = query(&env.db, |connection| {
            connection.query_row("SELECT COUNT(*) FROM file_operations", [], |row| row.get(0))
        });
        assert_eq!(operations, 1);

        let repeated = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(repeated.unwrap_err().contains("ya tiene una ficha"));
        assert_eq!(counts(&env), (2, 1, 1));

        let movie = add_card(&env.db, &env.managed, &env.images(), "movie", &managed_file).unwrap();
        assert_eq!(movie.library, "movie");
        assert_eq!(counts(&env), (3, 1, 1));
    }

    #[test]
    fn the_original_path_and_an_uncertain_file_do_not_create_a_card() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        import_one(&env, &source);
        let managed_file = env.managed.join("concierto.mp4");
        let music_title = "Cancion";

        let outside = add_card(&env.db, &env.managed, &env.images(), "video", &source);
        assert!(outside.unwrap_err().contains("carpeta administrada"));
        assert_eq!(counts(&env), (1, 1, 1));

        let unknown = add_card(
            &env.db,
            &env.managed,
            &env.images(),
            "video",
            &env.managed.join("otro.mp4"),
        );
        assert!(unknown.is_err());
        assert_eq!(counts(&env), (1, 1, 1));

        fs::write(&managed_file, b"contenido distinto").unwrap();
        let changed = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(changed.unwrap_err().contains("no coincide"));
        let title: String = query(&env.db, |connection| {
            connection.query_row("SELECT title FROM media_items", [], |row| row.get(0))
        });
        assert_eq!(title, music_title);
        let size: i64 = query(&env.db, |connection| {
            connection.query_row("SELECT size_bytes FROM stored_files", [], |row| row.get(0))
        });
        assert_ne!(size, fs::metadata(&managed_file).unwrap().len() as i64);

        crate::tags::fixtures::write_av_mp4(&managed_file);
        env.db
            .with_connection(|connection| {
                connection.execute(
                    "UPDATE stored_files SET status = 'missing', missing_since = '2026-11-26T00:00:00.000Z'",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let missing = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(missing.unwrap_err().contains("no está disponible"));
        let status: String = query(&env.db, |connection| {
            connection.query_row("SELECT status FROM stored_files", [], |row| row.get(0))
        });
        assert_eq!(status, "missing");
        assert_eq!(counts(&env), (1, 1, 1));
    }

    #[test]
    fn a_wrong_hash_or_file_id_rejects_without_changing_cards() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        import_one(&env, &source);
        let managed_file = env.managed.join("concierto.mp4");
        env.db
            .with_connection(|connection| {
                connection.execute("UPDATE stored_files SET content_hash = 'sha256:0000'", [])?;
                Ok(())
            })
            .unwrap();
        let hash_error = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(hash_error.unwrap_err().contains("contenido"));
        env.db
            .with_connection(|connection| {
                connection.execute(
                    "UPDATE stored_files SET content_hash = NULL, file_id = 'no-es-este'",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let id_error = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(id_error.unwrap_err().contains("identidad"));
        assert_eq!(counts(&env), (1, 1, 1));
        let invalid = add_card(&env.db, &env.managed, &env.images(), "otra", &managed_file);
        assert!(invalid.unwrap_err().contains("no es válida"));
    }

    #[test]
    fn deleting_one_card_keeps_the_other_and_the_file() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        let bytes = fs::read(&source).unwrap();
        import_one(&env, &source);
        let managed_file = env.managed.join("concierto.mp4");
        let video = add_card(&env.db, &env.managed, &env.images(), "video", &managed_file).unwrap();
        let music_id: i64 = query(&env.db, |connection| {
            connection.query_row(
                "SELECT id FROM media_items WHERE library = 'music'",
                [],
                |row| row.get(0),
            )
        });
        let music_image: String = query(&env.db, |connection| {
            connection.query_row(
                "SELECT relative_path FROM media_images WHERE media_item_id = ?1",
                params![music_id],
                |row| row.get(0),
            )
        });
        let video_image: String = query(&env.db, |connection| {
            connection.query_row(
                "SELECT relative_path FROM media_images WHERE media_item_id = ?1",
                params![video.id],
                |row| row.get(0),
            )
        });
        let user_relative = "user/musica.jpg";
        let user_path = env.images().join(user_relative);
        fs::create_dir_all(user_path.parent().unwrap()).unwrap();
        fs::write(&user_path, b"portada-distinta").unwrap();
        let user_image: i64 = query(&env.db, |connection| {
            connection.execute(
                "INSERT INTO media_images (
                    media_item_id, source, relative_path, selected, created_at, updated_at
                 ) VALUES (?1, 'user', ?2, 0, '2026-11-26T00:00:00.000Z', '2026-11-26T00:00:00.000Z')",
                params![music_id, user_relative],
            )?;
            Ok(connection.last_insert_rowid())
        });
        select_image(&env.db, music_id, user_image).unwrap();
        let selected = query(&env.db, |connection| {
            let mut statement = connection.prepare(
                "SELECT item.library, image.relative_path
                 FROM media_images AS image
                 JOIN media_items AS item ON item.id = image.media_item_id
                 WHERE image.selected = 1
                 ORDER BY item.library",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        });
        assert_eq!(
            selected,
            vec![
                ("music".into(), user_relative.into()),
                ("video".into(), video_image.clone()),
            ]
        );
        let foreign = select_image(&env.db, video.id, user_image);
        assert!(foreign.unwrap_err().contains("no pertenece"));

        let now = "2026-11-26T00:00:00.000Z";
        env.db
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO playlists (name, library, created_at, updated_at) VALUES ('Musica', 'music', ?1, ?1)",
                    params![now],
                )?;
                let music_list = connection.last_insert_rowid();
                connection.execute(
                    "INSERT INTO playlists (name, library, created_at, updated_at) VALUES ('Videos', 'video', ?1, ?1)",
                    params![now],
                )?;
                let video_list = connection.last_insert_rowid();
                connection.execute(
                    "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, 0)",
                    params![music_list, music_id],
                )?;
                connection.execute(
                    "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, 0)",
                    params![video_list, video.id],
                )?;
                Ok(())
            })
            .unwrap();

        delete_card(&env.db, &env.images(), video.id).unwrap();
        assert_eq!(fs::read(&managed_file).unwrap(), bytes);
        assert!(env.images().join(&music_image).is_file());
        assert!(env.images().join(user_relative).is_file());
        assert!(!env.images().join(&video_image).is_file());
        assert_eq!(counts(&env), (1, 1, 1));
        let remaining: Vec<(String, String)> = query(&env.db, |connection| {
            let mut statement =
                connection.prepare("SELECT library, title FROM media_items ORDER BY id")?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect()
        });
        assert_eq!(remaining, vec![("music".into(), "Cancion".into())]);
        let appearances: i64 = query(&env.db, |connection| {
            connection.query_row(
                "SELECT COUNT(*) FROM playlist_items WHERE media_item_id = ?1",
                params![music_id],
                |row| row.get(0),
            )
        });
        assert_eq!(appearances, 1);
        let video_appearances: i64 = query(&env.db, |connection| {
            connection.query_row("SELECT COUNT(*) FROM playlist_items", [], |row| row.get(0))
        });
        assert_eq!(video_appearances, 1);
        let missing = delete_card(&env.db, &env.images(), video.id);
        assert!(missing.unwrap_err().contains("No existe"));
        assert_eq!(fs::read(&managed_file).unwrap(), bytes);
    }

    #[test]
    fn a_failed_commit_removes_only_the_new_image() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        import_one(&env, &source);
        let managed_file = env.managed.join("concierto.mp4");
        let before = image_files(&env.images());
        let failed = add_card_failing(&env.db, &env.managed, &env.images(), "video", &managed_file);
        assert!(failed.is_err());
        assert_eq!(counts(&env), (1, 1, 1));
        assert_eq!(image_files(&env.images()), before);
    }

    #[test]
    fn an_ordinary_import_still_creates_one_card() {
        let env = Env::new();
        let source = env.scratch.child("concierto.mp4");
        crate::tags::fixtures::write_av_mp4(&source);
        import_one(&env, &source);
        let cancel = AtomicBool::new(false);
        let reports = import_paths(
            &env.db,
            &env.managed,
            &env.app_data,
            "video",
            Mode::Copy,
            &[source.to_path_buf()],
            false,
            &cancel,
            &mut ImportHooks::default(),
            &mut |_| {},
        );
        assert_eq!(reports[0].state, "skipped");
        assert_eq!(counts(&env), (1, 1, 1));
    }

    fn image_files(images: &Path) -> Vec<PathBuf> {
        let embedded = images.join("embedded");
        if !embedded.is_dir() {
            return Vec::new();
        }
        let mut paths: Vec<_> = fs::read_dir(embedded)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .collect();
        paths.sort();
        paths
    }
}
