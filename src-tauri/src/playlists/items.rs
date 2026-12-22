//! Apariciones de una playlist. No copia fichas ni abre archivos.

use std::collections::HashSet;

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Serialize;

use crate::db::Database;
use crate::library::now_iso;

use super::{Playlist, read_playlist};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistAppearance {
    pub id: i64,
    pub media_item_id: i64,
    pub position: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<i64>,
    pub cover: Option<String>,
}

pub fn list_items(db: &Database, playlist_id: i64) -> Result<Vec<PlaylistAppearance>, String> {
    db.with_connection(|connection| {
        let exists: Option<i64> = connection
            .query_row(
                "SELECT id FROM playlists WHERE id = ?1",
                params![playlist_id],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(None);
        }
        load_appearances(connection, playlist_id).map(Some)
    })
    .map_err(|_| "No se han podido leer las apariciones.".to_string())?
    .ok_or_else(|| "La playlist no existe.".to_string())
}

pub fn add_items(
    db: &Database,
    playlist_id: i64,
    media_item_ids: &[i64],
) -> Result<Vec<PlaylistAppearance>, String> {
    if media_item_ids.is_empty() {
        return Err("Elige al menos una ficha.".into());
    }
    write_items(db, playlist_id, |tx, playlist| {
        let library = playlist
            .library
            .as_deref()
            .ok_or_else(|| "Esta playlist no tiene una biblioteca y no se modifica.".to_string())?;
        let mut next = next_position(tx, playlist_id)?;
        for media_item_id in media_item_ids {
            let item_library: Option<String> = tx
                .query_row(
                    "SELECT library FROM media_items WHERE id = ?1",
                    params![media_item_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
            if item_library.as_deref() != Some(library) {
                return Err("La ficha no está en la biblioteca de esta playlist.".into());
            }
            tx.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position)
                 VALUES (?1, ?2, ?3)",
                params![playlist_id, media_item_id, next],
            )
            .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
            next = next
                .checked_add(1)
                .ok_or_else(|| "No se ha podido guardar la playlist.".to_string())?;
        }
        Ok(())
    })
}

pub fn remove_item(
    db: &Database,
    playlist_id: i64,
    appearance_id: i64,
) -> Result<Vec<PlaylistAppearance>, String> {
    write_items(db, playlist_id, |tx, playlist| {
        if playlist.library.is_none() {
            return Err("Esta playlist no tiene una biblioteca y no se modifica.".into());
        }
        let deleted = tx
            .execute(
                "DELETE FROM playlist_items WHERE id = ?1 AND playlist_id = ?2",
                params![appearance_id, playlist_id],
            )
            .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
        if deleted != 1 {
            return Err("La aparición no existe.".into());
        }
        let remaining = current_ids(tx, playlist_id)?;
        rewrite_positions(tx, playlist_id, &remaining)
    })
}

pub fn reorder_items(
    db: &Database,
    playlist_id: i64,
    previous_ids: &[i64],
    appearance_ids: &[i64],
) -> Result<Vec<PlaylistAppearance>, String> {
    write_items(db, playlist_id, |tx, playlist| {
        if playlist.library.is_none() {
            return Err("Esta playlist no tiene una biblioteca y no se modifica.".into());
        }
        let current = current_ids(tx, playlist_id)?;
        if current != previous_ids {
            return Err("El orden de la playlist ha cambiado.".into());
        }
        if !same_ids(&current, appearance_ids) {
            return Err("El orden de la playlist no es válido.".into());
        }
        rewrite_positions(tx, playlist_id, appearance_ids)
    })
}

fn write_items(
    db: &Database,
    playlist_id: i64,
    body: impl FnOnce(&Transaction<'_>, &Playlist) -> Result<(), String>,
) -> Result<Vec<PlaylistAppearance>, String> {
    let now = now_iso();
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_playlist(&tx, playlist_id)?;
            let Some(playlist) = current else {
                return Ok(Err("La playlist no existe.".to_string()));
            };
            if let Err(error) = body(&tx, &playlist) {
                return Ok(Err(error));
            }
            tx.execute(
                "UPDATE playlists SET updated_at = ?1 WHERE id = ?2",
                params![now, playlist_id],
            )?;
            let items = load_appearances(&tx, playlist_id)?;
            tx.commit()?;
            Ok(Ok(items))
        })
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    outcome
}

fn load_appearances(
    connection: &rusqlite::Connection,
    playlist_id: i64,
) -> Result<Vec<PlaylistAppearance>, rusqlite::Error> {
    let mut statement = connection.prepare(
        "SELECT appearance.id, appearance.media_item_id, appearance.position,
                item.title, item.artist, item.album, item.duration_ms, cover.relative_path
         FROM playlist_items AS appearance
         JOIN media_items AS item ON item.id = appearance.media_item_id
         LEFT JOIN media_images AS cover
           ON cover.media_item_id = item.id AND cover.selected = 1
         WHERE appearance.playlist_id = ?1
         ORDER BY appearance.position, appearance.id",
    )?;
    let rows = statement.query_map(params![playlist_id], |row| {
        Ok(PlaylistAppearance {
            id: row.get(0)?,
            media_item_id: row.get(1)?,
            position: row.get(2)?,
            title: row.get(3)?,
            artist: row.get(4)?,
            album: row.get(5)?,
            duration_ms: row.get(6)?,
            cover: row.get(7)?,
        })
    })?;
    rows.collect()
}

fn current_ids(tx: &Transaction<'_>, playlist_id: i64) -> Result<Vec<i64>, String> {
    let mut statement = tx
        .prepare(
            "SELECT id FROM playlist_items
             WHERE playlist_id = ?1
             ORDER BY position, id",
        )
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    let rows = statement
        .query_map(params![playlist_id], |row| row.get(0))
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())
}

fn next_position(tx: &Transaction<'_>, playlist_id: i64) -> Result<i64, String> {
    let max: Option<i64> = tx
        .query_row(
            "SELECT MAX(position) FROM playlist_items WHERE playlist_id = ?1",
            params![playlist_id],
            |row| row.get(0),
        )
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    match max {
        None => Ok(0),
        Some(value) => value
            .checked_add(1)
            .ok_or_else(|| "No se ha podido guardar la playlist.".to_string()),
    }
}

fn same_ids(current: &[i64], next: &[i64]) -> bool {
    if current.len() != next.len() {
        return false;
    }
    let mut left = current.to_vec();
    let mut right = next.to_vec();
    left.sort_unstable();
    right.sort_unstable();
    left == right && next.iter().copied().collect::<HashSet<_>>().len() == next.len()
}

/// Reescribe posiciones sin `INSERT OR REPLACE`. SQLite comprueba UNIQUE fila a fila,
/// así que cada aparición pasa antes por una posición temporal libre.
fn rewrite_positions(
    tx: &Transaction<'_>,
    playlist_id: i64,
    ordered_ids: &[i64],
) -> Result<(), String> {
    let current = current_rows(tx, playlist_id)?;
    if current.len() != ordered_ids.len() {
        return Err("El orden de la playlist no es válido.".into());
    }
    let mut occupied: HashSet<i64> = current.iter().map(|(_, position)| *position).collect();
    let reserved: HashSet<i64> = (0..ordered_ids.len() as i64).collect();
    for (id, position) in &current {
        let temp = free_position(&occupied, &reserved)?;
        let changed = tx
            .execute(
                "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
                params![temp, id, playlist_id],
            )
            .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
        if changed != 1 {
            return Err("La aparición no existe.".into());
        }
        occupied.remove(position);
        occupied.insert(temp);
    }
    for (index, id) in ordered_ids.iter().enumerate() {
        let changed = tx
            .execute(
                "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
                params![index as i64, id, playlist_id],
            )
            .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
        if changed != 1 {
            return Err("La aparición no existe.".into());
        }
    }
    let written = current_rows(tx, playlist_id)?;
    if written.len() != ordered_ids.len()
        || written.iter().zip(ordered_ids.iter()).enumerate().any(
            |(index, ((id, position), expected))| *id != *expected || *position != index as i64,
        )
    {
        return Err("No se ha podido guardar la playlist.".into());
    }
    Ok(())
}

fn current_rows(tx: &Transaction<'_>, playlist_id: i64) -> Result<Vec<(i64, i64)>, String> {
    let mut statement = tx
        .prepare(
            "SELECT id, position FROM playlist_items
             WHERE playlist_id = ?1
             ORDER BY position, id",
        )
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    let rows = statement
        .query_map(params![playlist_id], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|_| "No se ha podido guardar la playlist.".to_string())
}

fn free_position(occupied: &HashSet<i64>, reserved: &HashSet<i64>) -> Result<i64, String> {
    let mut candidate = -1_i64;
    loop {
        if !occupied.contains(&candidate) && !reserved.contains(&candidate) {
            return Ok(candidate);
        }
        if candidate == i64::MIN {
            break;
        }
        candidate -= 1;
    }
    let mut candidate = 0_i64;
    loop {
        if !occupied.contains(&candidate) && !reserved.contains(&candidate) {
            return Ok(candidate);
        }
        if candidate == i64::MAX {
            return Err("No se ha podido guardar la playlist.".into());
        }
        candidate += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use crate::playlists::create_playlist;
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
                "mc-f62-{}-{}",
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

    fn insert_card(db: &Database, library: &str, title: &str) -> i64 {
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, description, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, 'Artista', '', '', '', 0, '{}', '{}', '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                params![library, title],
            )?;
            Ok(connection.last_insert_rowid())
        })
        .unwrap()
    }

    fn ids(items: &[PlaylistAppearance]) -> Vec<i64> {
        items.iter().map(|item| item.id).collect()
    }

    fn titles(items: &[PlaylistAppearance]) -> Vec<&str> {
        items.iter().map(|item| item.title.as_str()).collect()
    }

    #[test]
    fn the_same_card_can_appear_twice_with_distinct_ids() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let card = insert_card(&db, "music", "Canción A");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        let items = add_items(&db, playlist.id, &[card, card]).unwrap();
        assert_eq!(items.len(), 2);
        assert_ne!(items[0].id, items[1].id);
        assert_eq!(items[0].media_item_id, card);
        assert_eq!(items[1].media_item_id, card);
        assert_eq!(items[0].position, 0);
        assert_eq!(items[1].position, 1);
    }

    #[test]
    fn rejects_a_card_from_another_library_without_inserting() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let song = insert_card(&db, "music", "Canción A");
        let playlist = create_playlist(&db, "Sala", "movie").unwrap();
        assert_eq!(
            add_items(&db, playlist.id, &[song]).unwrap_err(),
            "La ficha no está en la biblioteca de esta playlist."
        );
        assert!(list_items(&db, playlist.id).unwrap().is_empty());
    }

    #[test]
    fn a_playlist_without_library_stays_read_only() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let card = insert_card(&db, "music", "Canción A");
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO playlists (name, library, created_at, updated_at)
                 VALUES ('Antigua', NULL, '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                [],
            )?;
            let playlist_id = connection.last_insert_rowid();
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, 0)",
                params![playlist_id, card],
            )?;
            Ok(())
        })
        .unwrap();
        let listed = list_items(&db, 1).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            add_items(&db, 1, &[card]).unwrap_err(),
            "Esta playlist no tiene una biblioteca y no se modifica."
        );
        assert_eq!(
            remove_item(&db, 1, listed[0].id).unwrap_err(),
            "Esta playlist no tiene una biblioteca y no se modifica."
        );
        assert_eq!(
            reorder_items(&db, 1, &[listed[0].id], &[listed[0].id]).unwrap_err(),
            "Esta playlist no tiene una biblioteca y no se modifica."
        );
        let library: Option<String> = db
            .with_connection(|connection| {
                connection.query_row("SELECT library FROM playlists WHERE id = 1", [], |row| {
                    row.get(0)
                })
            })
            .unwrap();
        assert_eq!(library, None);
        assert_eq!(list_items(&db, 1).unwrap().len(), 1);
    }

    #[test]
    fn removing_one_repeated_appearance_keeps_the_card_and_the_file() {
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
            Ok(())
        })
        .unwrap();
        let card = insert_card(&db, "music", "Canción A");
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                 VALUES (?1, 1, 'primary', '2026-12-22T00:00:00Z')",
                params![card],
            )?;
            connection.execute(
                "INSERT INTO media_images (
                    media_item_id, source, relative_path, selected, created_at, updated_at
                 ) VALUES (?1, 'embedded', 'embedded/1.jpg', 1, '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                params![card],
            )?;
            Ok(())
        })
        .unwrap();
        let image = scratch.path.join("embedded-1.jpg");
        fs::write(&image, b"portada").unwrap();
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        let items = add_items(&db, playlist.id, &[card, card]).unwrap();
        let kept = remove_item(&db, playlist.id, items[0].id).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, items[1].id);
        assert_eq!(kept[0].position, 0);
        let counts: (i64, i64, i64) = db
            .with_connection(|connection| {
                Ok((
                    connection
                        .query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))?,
                    connection
                        .query_row("SELECT COUNT(*) FROM stored_files", [], |row| row.get(0))?,
                    connection
                        .query_row("SELECT COUNT(*) FROM media_images", [], |row| row.get(0))?,
                ))
            })
            .unwrap();
        assert_eq!(counts, (1, 1, 1));
        assert_eq!(fs::read(&media).unwrap(), b"audio-original");
        assert_eq!(fs::read(&image).unwrap(), b"portada");
    }

    #[test]
    fn reorder_keeps_repeated_appearances_and_compacts_positions() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Canción A");
        let second = insert_card(&db, "music", "Canción B");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        let items = add_items(&db, playlist.id, &[first, second, first]).unwrap();
        let previous = ids(&items);
        let next = vec![items[2].id, items[0].id, items[1].id];
        let reordered = reorder_items(&db, playlist.id, &previous, &next).unwrap();
        assert_eq!(ids(&reordered), next);
        assert_eq!(
            titles(&reordered),
            vec!["Canción A", "Canción A", "Canción B"]
        );
        assert_eq!(
            reordered
                .iter()
                .map(|item| item.position)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn a_stale_order_does_not_overwrite_the_latest_positions() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "video", "Uno");
        let second = insert_card(&db, "video", "Dos");
        let playlist = create_playlist(&db, "Noche", "video").unwrap();
        let items = add_items(&db, playlist.id, &[first, second]).unwrap();
        let original = ids(&items);
        reorder_items(&db, playlist.id, &original, &[items[1].id, items[0].id]).unwrap();
        assert_eq!(
            reorder_items(&db, playlist.id, &original, &original).unwrap_err(),
            "El orden de la playlist ha cambiado."
        );
        assert_eq!(
            ids(&list_items(&db, playlist.id).unwrap()),
            vec![items[1].id, items[0].id]
        );
    }

    #[test]
    fn an_incomplete_order_does_not_write() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "movie", "Uno");
        let second = insert_card(&db, "movie", "Dos");
        let playlist = create_playlist(&db, "Sala", "movie").unwrap();
        let items = add_items(&db, playlist.id, &[first, second]).unwrap();
        assert_eq!(
            reorder_items(&db, playlist.id, &ids(&items), &[items[0].id]).unwrap_err(),
            "El orden de la playlist no es válido."
        );
        assert_eq!(ids(&list_items(&db, playlist.id).unwrap()), ids(&items));
    }

    #[test]
    fn occupied_temporary_positions_do_not_block_reorder() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Uno");
        let second = insert_card(&db, "music", "Dos");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, -1)",
                params![playlist.id, first],
            )?;
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, -2)",
                params![playlist.id, second],
            )?;
            Ok(())
        })
        .unwrap();
        let items = list_items(&db, playlist.id).unwrap();
        let previous = ids(&items);
        let next = vec![items[1].id, items[0].id];
        let reordered = reorder_items(&db, playlist.id, &previous, &next).unwrap();
        assert_eq!(ids(&reordered), next);
        assert_eq!(
            reordered
                .iter()
                .map(|item| item.position)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn a_large_reorder_keeps_every_appearance() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let playlist = create_playlist(&db, "Larga", "music").unwrap();
        let mut cards = Vec::new();
        for index in 0..40 {
            cards.push(insert_card(&db, "music", &format!("Tema {index}")));
        }
        let items = add_items(&db, playlist.id, &cards).unwrap();
        let previous = ids(&items);
        let mut next = previous.clone();
        next.reverse();
        let reordered = reorder_items(&db, playlist.id, &previous, &next).unwrap();
        assert_eq!(ids(&reordered), next);
        assert_eq!(reordered.len(), 40);
        assert_eq!(reordered[0].title, "Tema 39");
        assert_eq!(reordered[39].title, "Tema 0");
    }

    #[test]
    fn an_intermediate_failure_rolls_back_the_whole_reorder() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Uno");
        let second = insert_card(&db, "music", "Dos");
        let third = insert_card(&db, "music", "Tres");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        let items = add_items(&db, playlist.id, &[first, second, third]).unwrap();
        db.with_connection(|connection| {
            connection.execute_batch(
                "CREATE TRIGGER fail_final_position
                 AFTER UPDATE OF position ON playlist_items
                 WHEN NEW.position = 0 AND OLD.position < 0
                 BEGIN
                   SELECT RAISE(ABORT, 'fallo intermedio');
                 END;",
            )?;
            Ok(())
        })
        .unwrap();
        let previous = ids(&items);
        let next = vec![items[2].id, items[1].id, items[0].id];
        assert_eq!(
            reorder_items(&db, playlist.id, &previous, &next).unwrap_err(),
            "No se ha podido guardar la playlist."
        );
        let kept = list_items(&db, playlist.id).unwrap();
        assert_eq!(ids(&kept), previous);
        assert_eq!(
            kept.iter().map(|item| item.position).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn compacting_after_delete_skips_occupied_temporary_positions() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Uno");
        let second = insert_card(&db, "music", "Dos");
        let third = insert_card(&db, "music", "Tres");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, -1)",
                params![playlist.id, first],
            )?;
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, -2)",
                params![playlist.id, second],
            )?;
            connection.execute(
                "INSERT INTO playlist_items (playlist_id, media_item_id, position) VALUES (?1, ?2, -3)",
                params![playlist.id, third],
            )?;
            Ok(())
        })
        .unwrap();
        let items = list_items(&db, playlist.id).unwrap();
        let kept = remove_item(&db, playlist.id, items[1].id).unwrap();
        assert_eq!(kept.len(), 2);
        assert_eq!(
            kept.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![items[0].id, items[2].id]
        );
        assert_eq!(
            kept.iter().map(|item| item.position).collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn rejects_an_appearance_from_another_playlist() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let card = insert_card(&db, "music", "Uno");
        let first = create_playlist(&db, "Viaje", "music").unwrap();
        let second = create_playlist(&db, "Noche", "music").unwrap();
        let own = add_items(&db, first.id, &[card]).unwrap();
        let other = add_items(&db, second.id, &[card]).unwrap();
        assert_eq!(
            reorder_items(&db, first.id, &ids(&own), &[other[0].id]).unwrap_err(),
            "El orden de la playlist no es válido."
        );
        assert_eq!(
            remove_item(&db, first.id, other[0].id).unwrap_err(),
            "La aparición no existe."
        );
        assert_eq!(ids(&list_items(&db, first.id).unwrap()), ids(&own));
        assert_eq!(ids(&list_items(&db, second.id).unwrap()), ids(&other));
    }

    #[test]
    fn order_and_repeats_survive_reopen() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Canción A");
        let second = insert_card(&db, "music", "Canción B");
        let playlist = create_playlist(&db, "Viaje", "music").unwrap();
        let items = add_items(&db, playlist.id, &[first, second, first]).unwrap();
        let previous = ids(&items);
        let next = vec![items[1].id, items[2].id, items[0].id];
        reorder_items(&db, playlist.id, &previous, &next).unwrap();
        drop(db);

        let reopened = database(&scratch);
        let listed = list_items(&reopened, playlist.id).unwrap();
        assert_eq!(ids(&listed), next);
        assert_eq!(titles(&listed), vec!["Canción B", "Canción A", "Canción A"]);
    }
}
