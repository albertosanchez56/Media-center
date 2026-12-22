//! Colecciones de una sola biblioteca. No copian fichas ni abren archivos.

pub mod commands;

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::db::Database;
use crate::library::now_iso;

const NAME_LIMIT: usize = 1024;
const DESCRIPTION_LIMIT: usize = 4096;
const PAGE_SIZE: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub library: String,
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionCursor {
    pub year: Option<i64>,
    pub title: String,
    pub id: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionCard {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
    pub favorite: bool,
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionPage {
    pub items: Vec<CollectionCard>,
    pub has_more: bool,
}

pub fn list_collections(db: &Database, library: &str) -> Result<Vec<Collection>, String> {
    let library = checked_library(library)?;
    db.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT collection.id, collection.name, collection.description, collection.library,
                    (
                        SELECT cover.relative_path
                        FROM collection_items AS link
                        JOIN media_items AS item ON item.id = link.media_item_id
                        JOIN media_images AS cover
                          ON cover.media_item_id = item.id AND cover.selected = 1
                        WHERE link.collection_id = collection.id
                        ORDER BY item.title COLLATE NOCASE, item.id
                        LIMIT 1
                    )
             FROM collections AS collection
             WHERE collection.library = ?1
             ORDER BY collection.name COLLATE NOCASE, collection.id",
        )?;
        let rows = statement.query_map(params![library], |row| {
            Ok(Collection {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                library: row.get(3)?,
                cover: row.get(4)?,
            })
        })?;
        rows.collect()
    })
    .map_err(|_| "No se han podido leer las colecciones.".to_string())
}

pub fn get_collection(db: &Database, id: i64) -> Result<Collection, String> {
    db.with_connection(|connection| read_collection(connection, id))
        .map_err(|_| "No se ha podido leer la colección.".to_string())?
        .ok_or_else(|| "La colección no existe.".to_string())
}

pub fn create_collection(
    db: &Database,
    name: &str,
    library: &str,
    description: Option<&str>,
) -> Result<Collection, String> {
    let name = checked_name(name)?;
    let library = checked_library(library)?;
    let description = checked_description(description)?;
    let now = now_iso();
    db.with_connection(|connection| {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO collections (name, description, library, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![name, description, library, now],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(Collection {
            id,
            name,
            description,
            library,
            cover: None,
        })
    })
    .map_err(|_| "No se ha podido guardar la colección.".to_string())
}

pub fn update_collection(
    db: &Database,
    id: i64,
    name: &str,
    description: Option<&str>,
) -> Result<Collection, String> {
    let name = checked_name(name)?;
    let description = checked_description(description)?;
    let now = now_iso();
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_collection(&tx, id)?;
            let Some(_) = current else {
                return Ok(Err("La colección no existe.".to_string()));
            };
            tx.execute(
                "UPDATE collections SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
                params![name, description, now, id],
            )?;
            let updated = read_collection(&tx, id)?;
            tx.commit()?;
            Ok(updated.ok_or_else(|| "La colección no existe.".to_string()))
        })
        .map_err(|_| "No se ha podido guardar la colección.".to_string())?;
    outcome
}

pub fn delete_collection(db: &Database, id: i64) -> Result<(), String> {
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_collection(&tx, id)?;
            if current.is_none() {
                return Ok(Err("La colección no existe.".to_string()));
            }
            tx.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
            tx.commit()?;
            Ok(Ok(()))
        })
        .map_err(|_| "No se ha podido guardar la colección.".to_string())?;
    outcome
}

pub fn list_items(
    db: &Database,
    collection_id: i64,
    sort: &str,
    cursor: Option<CollectionCursor>,
) -> Result<CollectionPage, String> {
    let sort = checked_sort(sort)?;
    let exists = db
        .with_connection(|connection| read_collection(connection, collection_id))
        .map_err(|_| "No se han podido leer las fichas de la colección.".to_string())?;
    if exists.is_none() {
        return Err("La colección no existe.".into());
    }
    db.with_connection(|connection| query_page(connection, collection_id, sort, cursor.as_ref()))
        .map_err(|_| "No se han podido leer las fichas de la colección.".to_string())
}

pub fn add_items(
    db: &Database,
    collection_id: i64,
    media_item_ids: &[i64],
) -> Result<Collection, String> {
    if media_item_ids.is_empty() {
        return Err("Elige al menos una ficha.".into());
    }
    let now = now_iso();
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_collection(&tx, collection_id)?;
            let Some(collection) = current else {
                return Ok(Err("La colección no existe.".to_string()));
            };
            let mut inserted = 0;
            for media_item_id in media_item_ids {
                let item_library: Option<String> = tx
                    .query_row(
                        "SELECT library FROM media_items WHERE id = ?1",
                        params![media_item_id],
                        |row| row.get(0),
                    )
                    .optional()?;
                if item_library.as_deref() != Some(collection.library.as_str()) {
                    return Ok(Err(
                        "La ficha no está en la biblioteca de esta colección.".to_string()
                    ));
                }
                let already: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM collection_items
                     WHERE collection_id = ?1 AND media_item_id = ?2",
                    params![collection_id, media_item_id],
                    |row| row.get(0),
                )?;
                if already == 0 {
                    tx.execute(
                        "INSERT INTO collection_items (collection_id, media_item_id)
                         VALUES (?1, ?2)",
                        params![collection_id, media_item_id],
                    )?;
                    inserted += 1;
                }
            }
            if inserted == 0 {
                return Ok(Err("Esas fichas ya están en la colección.".to_string()));
            }
            tx.execute(
                "UPDATE collections SET updated_at = ?1 WHERE id = ?2",
                params![now, collection_id],
            )?;
            let updated = read_collection(&tx, collection_id)?;
            tx.commit()?;
            Ok(updated.ok_or_else(|| "La colección no existe.".to_string()))
        })
        .map_err(|_| "No se ha podido guardar la colección.".to_string())?;
    outcome
}

pub fn remove_item(
    db: &Database,
    collection_id: i64,
    media_item_id: i64,
) -> Result<Collection, String> {
    let now = now_iso();
    let outcome = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let current = read_collection(&tx, collection_id)?;
            if current.is_none() {
                return Ok(Err("La colección no existe.".to_string()));
            }
            let deleted = tx.execute(
                "DELETE FROM collection_items WHERE collection_id = ?1 AND media_item_id = ?2",
                params![collection_id, media_item_id],
            )?;
            if deleted != 1 {
                return Ok(Err("La ficha no está en esta colección.".to_string()));
            }
            tx.execute(
                "UPDATE collections SET updated_at = ?1 WHERE id = ?2",
                params![now, collection_id],
            )?;
            let updated = read_collection(&tx, collection_id)?;
            tx.commit()?;
            Ok(updated.ok_or_else(|| "La colección no existe.".to_string()))
        })
        .map_err(|_| "No se ha podido guardar la colección.".to_string())?;
    outcome
}

fn read_collection(
    connection: &rusqlite::Connection,
    id: i64,
) -> Result<Option<Collection>, rusqlite::Error> {
    connection
        .query_row(
            "SELECT collection.id, collection.name, collection.description, collection.library,
                    (
                        SELECT cover.relative_path
                        FROM collection_items AS link
                        JOIN media_items AS item ON item.id = link.media_item_id
                        JOIN media_images AS cover
                          ON cover.media_item_id = item.id AND cover.selected = 1
                        WHERE link.collection_id = collection.id
                        ORDER BY item.title COLLATE NOCASE, item.id
                        LIMIT 1
                    )
             FROM collections AS collection
             WHERE collection.id = ?1",
            params![id],
            |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    library: row.get(3)?,
                    cover: row.get(4)?,
                })
            },
        )
        .optional()
}

fn query_page(
    connection: &rusqlite::Connection,
    collection_id: i64,
    sort: &str,
    cursor: Option<&CollectionCursor>,
) -> Result<CollectionPage, rusqlite::Error> {
    let sql = page_sql(sort, cursor.is_some());
    let mut statement = connection.prepare(&sql)?;
    let limit = (PAGE_SIZE + 1) as i64;
    let mut rows = match (sort, cursor) {
        ("year", Some(cursor)) => statement.query(params![
            limit,
            collection_id,
            cursor.year,
            cursor.title,
            cursor.id
        ])?,
        (_, Some(cursor)) => {
            statement.query(params![limit, collection_id, cursor.title, cursor.id])?
        }
        (_, None) => statement.query(params![limit, collection_id])?,
    };
    let mut items = Vec::new();
    while let Some(row) = rows.next()? {
        items.push(CollectionCard {
            id: row.get(0)?,
            title: row.get(1)?,
            artist: row.get(2)?,
            album: row.get(3)?,
            year: row.get(4)?,
            duration_ms: row.get(5)?,
            favorite: row.get::<_, i64>(6)? != 0,
            cover: row.get(7)?,
        });
    }
    let has_more = items.len() > PAGE_SIZE;
    if has_more {
        items.truncate(PAGE_SIZE);
    }
    Ok(CollectionPage { items, has_more })
}

fn page_sql(sort: &str, with_cursor: bool) -> String {
    let cursor = if !with_cursor {
        String::new()
    } else if sort == "year" {
        "AND (
            (?3 IS NOT NULL AND (
                item.year IS NULL
                OR item.year > ?3
                OR (item.year = ?3 AND (
                    item.title > ?4 COLLATE NOCASE
                    OR (item.title = ?4 COLLATE NOCASE AND item.id > ?5)
                ))
            ))
            OR (?3 IS NULL AND item.year IS NULL AND (
                item.title > ?4 COLLATE NOCASE
                OR (item.title = ?4 COLLATE NOCASE AND item.id > ?5)
            ))
        )"
        .to_string()
    } else {
        "AND (item.title > ?3 COLLATE NOCASE OR (item.title = ?3 COLLATE NOCASE AND item.id > ?4))"
            .to_string()
    };
    let order = if sort == "year" {
        "item.year IS NULL, item.year, item.title COLLATE NOCASE, item.id"
    } else {
        "item.title COLLATE NOCASE, item.id"
    };
    format!(
        "SELECT item.id, item.title, item.artist, item.album, item.year, item.duration_ms,
                item.favorite, cover.relative_path
         FROM collection_items AS link
         JOIN media_items AS item ON item.id = link.media_item_id
         LEFT JOIN media_images AS cover
           ON cover.media_item_id = item.id AND cover.selected = 1
         WHERE link.collection_id = ?2
         {cursor}
         ORDER BY {order}
         LIMIT ?1"
    )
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
        return Err("El nombre de la colección no puede estar vacío.".into());
    }
    if trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("El nombre de la colección tiene que ser una sola línea.".into());
    }
    if trimmed.chars().count() > NAME_LIMIT {
        return Err("El nombre de la colección es demasiado largo.".into());
    }
    Ok(trimmed.to_string())
}

fn checked_description(description: Option<&str>) -> Result<Option<String>, String> {
    let Some(description) = description else {
        return Ok(None);
    };
    let trimmed = description.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > DESCRIPTION_LIMIT {
        return Err("La descripción de la colección es demasiado larga.".into());
    }
    Ok(Some(trimmed.to_string()))
}

fn checked_sort(sort: &str) -> Result<&str, String> {
    match sort {
        "title" | "year" => Ok(sort),
        _ => Err("El orden de la colección no es válido.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::delete_card;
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
                "mc-f63-{}-{}",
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

    fn insert_card(db: &Database, library: &str, title: &str, year: Option<i64>) -> i64 {
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, year, description, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, 'Artista', '', '', ?3, '', 0, '{}', '{}', '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                params![library, title, year],
            )?;
            Ok(connection.last_insert_rowid())
        })
        .unwrap()
    }

    fn titles(page: &CollectionPage) -> Vec<&str> {
        page.items.iter().map(|item| item.title.as_str()).collect()
    }

    #[test]
    fn a_card_can_belong_to_two_collections_but_only_once_in_each() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let card = insert_card(&db, "movie", "Alien", Some(1979));
        let first = create_collection(&db, "Saga", "movie", Some("Primera")).unwrap();
        let second = create_collection(&db, "Favoritas", "movie", None).unwrap();
        add_items(&db, first.id, &[card]).unwrap();
        add_items(&db, second.id, &[card]).unwrap();
        assert_eq!(
            add_items(&db, first.id, &[card]).unwrap_err(),
            "Esas fichas ya están en la colección."
        );
        assert_eq!(
            list_items(&db, first.id, "title", None)
                .unwrap()
                .items
                .len(),
            1
        );
        assert_eq!(
            list_items(&db, second.id, "title", None)
                .unwrap()
                .items
                .len(),
            1
        );
    }

    #[test]
    fn rejects_a_card_from_another_library_without_inserting() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let song = insert_card(&db, "music", "Canción A", None);
        let collection = create_collection(&db, "Sala", "movie", None).unwrap();
        assert_eq!(
            add_items(&db, collection.id, &[song]).unwrap_err(),
            "La ficha no está en la biblioteca de esta colección."
        );
        assert!(
            list_items(&db, collection.id, "title", None)
                .unwrap()
                .items
                .is_empty()
        );
        let film = insert_card(&db, "movie", "Alien", Some(1979));
        assert_eq!(
            add_items(&db, collection.id, &[film, song]).unwrap_err(),
            "La ficha no está en la biblioteca de esta colección."
        );
        assert!(
            list_items(&db, collection.id, "title", None)
                .unwrap()
                .items
                .is_empty()
        );
    }

    #[test]
    fn removing_a_card_or_the_collection_keeps_the_card_and_the_file() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let media = scratch.path.join("clip.mp4");
        fs::write(&media, b"video").unwrap();
        let card = insert_card(&db, "video", "Clip", Some(2001));
        db.with_connection(|connection| {
            connection.execute(
                "INSERT INTO stored_files (
                    storage, path, path_key, size_bytes, modified_at, container, status,
                    created_at, updated_at
                 ) VALUES ('managed', ?1, 'clip.mp4', 5, '2026-12-22T00:00:00Z', 'mp4', 'available',
                    '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
                params![media.to_string_lossy()],
            )?;
            let file = connection.last_insert_rowid();
            connection.execute(
                "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                 VALUES (?1, ?2, 'primary', '2026-12-22T00:00:00Z')",
                params![card, file],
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
        let collection = create_collection(&db, "Clips", "video", None).unwrap();
        add_items(&db, collection.id, &[card]).unwrap();
        remove_item(&db, collection.id, card).unwrap();
        add_items(&db, collection.id, &[card]).unwrap();
        delete_collection(&db, collection.id).unwrap();
        db.with_connection(|connection| {
            let cards: i64 =
                connection.query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))?;
            let files: i64 =
                connection.query_row("SELECT COUNT(*) FROM stored_files", [], |row| row.get(0))?;
            let images: i64 =
                connection.query_row("SELECT COUNT(*) FROM media_images", [], |row| row.get(0))?;
            let links: i64 =
                connection.query_row("SELECT COUNT(*) FROM collection_items", [], |row| {
                    row.get(0)
                })?;
            assert_eq!((cards, files, images, links), (1, 1, 1, 0));
            Ok(())
        })
        .unwrap();
        assert!(media.is_file());
    }

    #[test]
    fn deleting_a_card_removes_only_its_collection_links() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let first = insert_card(&db, "music", "Una", Some(2000));
        let second = insert_card(&db, "music", "Dos", Some(2001));
        let collection = create_collection(&db, "Disco", "music", None).unwrap();
        add_items(&db, collection.id, &[first, second]).unwrap();
        delete_card(&db, &scratch.path.join("images"), first).unwrap();
        let page = list_items(&db, collection.id, "title", None).unwrap();
        assert_eq!(titles(&page), vec!["Dos"]);
        db.with_connection(|connection| {
            let cards: i64 =
                connection.query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))?;
            assert_eq!(cards, 1);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn title_and_year_sorts_keep_missing_years_last_and_break_ties_by_id() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let late = insert_card(&db, "movie", "Beta", Some(2001));
        let early = insert_card(&db, "movie", "Zeta", Some(1999));
        let missing = insert_card(&db, "movie", "Alfa", None);
        let same_year = insert_card(&db, "movie", "Alfa", Some(1999));
        let collection = create_collection(&db, "Saga", "movie", None).unwrap();
        add_items(&db, collection.id, &[late, early, missing, same_year]).unwrap();
        assert_eq!(
            titles(&list_items(&db, collection.id, "title", None).unwrap()),
            vec!["Alfa", "Alfa", "Beta", "Zeta"]
        );
        let by_year = list_items(&db, collection.id, "year", None).unwrap();
        assert_eq!(titles(&by_year), vec!["Alfa", "Zeta", "Beta", "Alfa"]);
        assert_eq!(
            by_year.items.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![same_year, early, late, missing]
        );
    }

    #[test]
    fn collections_survive_reopen_and_keep_their_library() {
        let scratch = Scratch::new();
        let path = scratch.path.join("library.db");
        let id = {
            let db = initialize(&path).unwrap();
            let card = insert_card(&db, "music", "Canción A", Some(1980));
            let collection = create_collection(&db, "Viaje", "music", Some("Notas")).unwrap();
            add_items(&db, collection.id, &[card]).unwrap();
            collection.id
        };
        let db = initialize(&path).unwrap();
        let collection = get_collection(&db, id).unwrap();
        assert_eq!(collection.name, "Viaje");
        assert_eq!(collection.library, "music");
        assert_eq!(collection.description.as_deref(), Some("Notas"));
        assert_eq!(list_items(&db, id, "title", None).unwrap().items.len(), 1);
        assert_eq!(list_collections(&db, "video").unwrap().len(), 0);
    }

    #[test]
    fn rejects_blank_name_long_description_and_missing_collection() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        assert_eq!(
            create_collection(&db, "   ", "music", None).unwrap_err(),
            "El nombre de la colección no puede estar vacío."
        );
        assert_eq!(
            create_collection(&db, "Larga", "music", Some(&"á".repeat(4097))).unwrap_err(),
            "La descripción de la colección es demasiado larga."
        );
        assert_eq!(
            get_collection(&db, 9).unwrap_err(),
            "La colección no existe."
        );
        assert_eq!(
            update_collection(&db, 9, "Nombre", None).unwrap_err(),
            "La colección no existe."
        );
    }
}
