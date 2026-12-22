//! Consulta de una biblioteca. Lee fichas, no archivos físicos.
//!
//! La primera página no usa un cursor. Un título vacío puede ser la
//! continuación de otra página, así que no sirve para reconocer el inicio.
//! Se piden 49 filas y se devuelven 48: si llega la fila de más, hay otra página.

pub mod commands;
mod cover;
mod edit;
mod images;
mod picture;

pub(crate) use edit::{ItemUpdateRequest, ItemUpdateResult, imported_from, update_item};
pub(crate) use images::{
    CoverUpdateResult, RestoreCoverRequest, SetCoverRequest, restore_cover, set_cover,
};

pub(crate) use cover::respond;

use serde::{Deserialize, Serialize};

use crate::db::Database;

const PAGE_SIZE: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryCursor {
    pub title: String,
    pub id: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryCard {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<i64>,
    pub favorite: bool,
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryPage {
    pub items: Vec<LibraryCard>,
    pub has_more: bool,
}

/// Estado guardado del archivo principal. No es una comprobación del disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileRecordStatus {
    Available,
    Missing,
    Unknown,
}

/// Origen de la imagen seleccionada. No es una ruta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CoverSource {
    Embedded,
    User,
    Download,
}

pub(crate) fn cover_source_from(value: Option<String>) -> Result<Option<CoverSource>, String> {
    match value.as_deref() {
        None => Ok(None),
        Some("embedded") => Ok(Some(CoverSource::Embedded)),
        Some("user") => Ok(Some(CoverSource::User)),
        Some("download") => Ok(Some(CoverSource::Download)),
        Some(_) => Err("La portada guardada no es válida.".into()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDetail {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i64>,
    pub description: String,
    pub duration_ms: Option<i64>,
    pub favorite: bool,
    pub cover: Option<String>,
    pub selected_cover_source: Option<CoverSource>,
    pub has_embedded_cover: bool,
    pub file_status: FileRecordStatus,
    pub imported: edit::ImportedFields,
}

const MAX_QUERY_CHARS: usize = 200;

pub fn list_library(
    db: &Database,
    library: &str,
    query: &str,
    favorites_only: bool,
    cursor: Option<LibraryCursor>,
) -> Result<LibraryPage, String> {
    if !matches!(library, "music" | "video" | "movie") {
        return Err("La biblioteca no es válida.".into());
    }
    let query = query.trim();
    if query.chars().count() > MAX_QUERY_CHARS {
        return Err("La búsqueda es demasiado larga.".into());
    }
    db.with_connection(|connection| {
        query_page(connection, library, query, favorites_only, cursor.as_ref())
    })
    .map_err(|error| error.to_string())
}

/// Cambia el favorito de una ficha. No toca `user_edited_fields`: la lectura
/// de etiquetas solo rellena una ficha nueva y no vuelve a escribir esta columna.
pub fn set_favorite(db: &Database, library: &str, id: i64, favorite: bool) -> Result<bool, String> {
    if !matches!(library, "music" | "video" | "movie") {
        return Err("La biblioteca no es válida.".into());
    }
    let stored = i64::from(favorite);
    let now = now_iso();
    let changed = db
        .with_connection(|connection| {
            connection.execute(
                "UPDATE media_items
                 SET favorite = ?1, updated_at = ?2
                 WHERE id = ?3 AND library = ?4",
                rusqlite::params![stored, now, id, library],
            )
        })
        .map_err(|error| error.to_string())?;
    if changed != 1 {
        return Err("La ficha no está en esta biblioteca.".into());
    }
    Ok(favorite)
}

/// Lee una ficha y el estado ya registrado de su archivo principal.
/// No consulta el disco y no escribe `stored_files` ni `user_edited_fields`.
pub fn get_item(db: &Database, library: &str, id: i64) -> Result<LibraryDetail, String> {
    if !matches!(library, "music" | "video" | "movie") {
        return Err("La biblioteca no es válida.".into());
    }
    let found = db
        .with_connection(|connection| {
            match connection.query_row(
                "SELECT item.id, item.title, item.artist, item.album, item.genre, item.year,
                    item.description, item.duration_ms, item.favorite, cover.relative_path,
                    cover.source, file.status, item.imported_snapshot,
                    EXISTS (
                        SELECT 1 FROM media_images AS embedded
                        WHERE embedded.media_item_id = item.id AND embedded.source = 'embedded'
                    )
             FROM media_items AS item
             LEFT JOIN media_images AS cover
               ON cover.media_item_id = item.id AND cover.selected = 1
             LEFT JOIN item_files AS link
               ON link.media_item_id = item.id AND link.role = 'primary'
             LEFT JOIN stored_files AS file
               ON file.id = link.stored_file_id
             WHERE item.id = ?1 AND item.library = ?2",
                rusqlite::params![id, library],
                |row| {
                    let source: Option<String> = row.get(10)?;
                    let status: Option<String> = row.get(11)?;
                    let snapshot: String = row.get(12)?;
                    let embedded: i64 = row.get(13)?;
                    Ok((
                        LibraryDetail {
                            id: row.get(0)?,
                            title: row.get(1)?,
                            artist: row.get(2)?,
                            album: row.get(3)?,
                            genre: row.get(4)?,
                            year: row.get(5)?,
                            description: row.get(6)?,
                            duration_ms: row.get(7)?,
                            favorite: row.get::<_, i64>(8)? != 0,
                            cover: row.get(9)?,
                            selected_cover_source: None,
                            has_embedded_cover: embedded != 0,
                            file_status: match status.as_deref() {
                                Some("available") => FileRecordStatus::Available,
                                Some("missing") => FileRecordStatus::Missing,
                                _ => FileRecordStatus::Unknown,
                            },
                            imported: imported_from(&snapshot),
                        },
                        source,
                    ))
                },
            ) {
                Ok(detail) => Ok(Some(detail)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(error) => Err(error),
            }
        })
        .map_err(|error| error.to_string())?;
    let Some((mut detail, source)) = found else {
        return Err("La ficha no está en esta biblioteca.".into());
    };
    detail.selected_cover_source = cover_source_from(source)?;
    Ok(detail)
}

pub(crate) fn now_iso() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    crate::import::win::format_unix_millis(millis as u64)
}

fn query_page(
    connection: &rusqlite::Connection,
    library: &str,
    query: &str,
    favorites_only: bool,
    cursor: Option<&LibraryCursor>,
) -> Result<LibraryPage, rusqlite::Error> {
    let pattern = (!query.is_empty()).then(|| like_pattern(query));
    let sql = page_sql(cursor.is_some(), pattern.is_some(), favorites_only);
    let mut statement = connection.prepare(&sql)?;
    let mut rows = match (cursor, pattern.as_deref()) {
        (None, None) => statement.query(rusqlite::params![page_limit(), library])?,
        (Some(cursor), None) => statement.query(rusqlite::params![
            page_limit(),
            library,
            cursor.title,
            cursor.id
        ])?,
        (None, Some(pattern)) => {
            statement.query(rusqlite::params![page_limit(), library, pattern])?
        }
        (Some(cursor), Some(pattern)) => statement.query(rusqlite::params![
            page_limit(),
            library,
            cursor.title,
            cursor.id,
            pattern
        ])?,
    };
    let mut items = Vec::new();
    while let Some(row) = rows.next()? {
        items.push(LibraryCard {
            id: row.get(0)?,
            title: row.get(1)?,
            artist: row.get(2)?,
            album: row.get(3)?,
            duration_ms: row.get(4)?,
            favorite: row.get::<_, i64>(5)? != 0,
            cover: row.get(6)?,
        });
    }
    let has_more = items.len() > PAGE_SIZE;
    if has_more {
        items.truncate(PAGE_SIZE);
    }
    Ok(LibraryPage { items, has_more })
}

fn page_limit() -> i64 {
    (PAGE_SIZE + 1) as i64
}

/// `%`, `_` y `\` se buscan como texto. El comodín va en los extremos.
fn like_pattern(query: &str) -> String {
    let mut escaped = String::with_capacity(query.len());
    for character in query.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    format!("%{escaped}%")
}

/// La colación del cursor es la misma que la de `ORDER BY`.
/// `LIKE` no usa esa colación: ignora mayúsculas ASCII y no pliega tildes
/// ni la mayúscula de una letra acentuada.
fn page_sql(with_cursor: bool, with_query: bool, favorites_only: bool) -> String {
    let cursor = if with_cursor {
        "AND (item.title > ?3 COLLATE NOCASE OR (item.title = ?3 COLLATE NOCASE AND item.id > ?4))"
    } else {
        ""
    };
    let query_slot = if with_cursor { 5 } else { 3 };
    let query = if with_query {
        format!(
            "AND (item.title LIKE ?{query_slot} ESCAPE '\\'
              OR item.artist LIKE ?{query_slot} ESCAPE '\\'
              OR item.album LIKE ?{query_slot} ESCAPE '\\')"
        )
    } else {
        String::new()
    };
    let favorites = if favorites_only {
        "AND item.favorite = 1"
    } else {
        ""
    };
    format!(
        "SELECT item.id, item.title, item.artist, item.album, item.duration_ms,
                item.favorite, cover.relative_path
         FROM media_items AS item
         LEFT JOIN media_images AS cover
           ON cover.media_item_id = item.id AND cover.selected = 1
         WHERE item.library = ?2
         {cursor}
         {query}
         {favorites}
         ORDER BY item.title COLLATE NOCASE, item.id
         LIMIT ?1"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use rusqlite::params;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    const WHEN: &str = "2026-11-26T00:00:00Z";

    struct Scratch {
        path: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "mc-f41-{}-{}",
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

    fn insert_card(
        connection: &rusqlite::Connection,
        library: &str,
        title: &str,
        artist: &str,
        album: &str,
        duration_ms: Option<i64>,
    ) -> i64 {
        connection
            .execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, description, duration_ms, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, '', '', ?5, 0, '{}', '{}', ?6, ?6)",
                params![library, title, artist, album, duration_ms, WHEN],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn insert_image(
        connection: &rusqlite::Connection,
        item_id: i64,
        source: &str,
        relative: &str,
        selected: i64,
    ) {
        connection
            .execute(
                "INSERT INTO media_images (
                    media_item_id, source, relative_path, selected, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                params![item_id, source, relative, selected, WHEN],
            )
            .unwrap();
    }

    fn pages(db: &Database, library: &str) -> Vec<LibraryCard> {
        let mut cursor = None;
        let mut collected = Vec::new();
        let mut guards = 0;
        loop {
            let page = list_library(db, library, "", false, cursor.clone()).unwrap();
            if page.has_more {
                assert_eq!(page.items.len(), PAGE_SIZE);
            } else {
                assert!(page.items.len() <= PAGE_SIZE);
            }
            let last = page.items.last().cloned();
            collected.extend(page.items);
            guards += 1;
            assert!(guards < 20, "la paginación no termina");
            if !page.has_more {
                break;
            }
            let last = last.unwrap();
            cursor = Some(LibraryCursor {
                title: last.title,
                id: last.id,
            });
        }
        collected
    }

    #[test]
    fn empty_titles_and_repeated_titles_cross_pages_without_gaps() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let mut expected = Vec::new();
        db.with_connection(|connection| {
            for _ in 0..50 {
                let id = insert_card(connection, "music", "", "", "", None);
                expected.push((id, String::new()));
            }
            for index in 0..70 {
                let title = if index < 40 {
                    "Repetido".to_string()
                } else {
                    format!("Tema {index:03}")
                };
                let id = insert_card(connection, "music", &title, "Artista", "Disco", Some(1000));
                expected.push((id, title));
            }
            let other = insert_card(connection, "video", "Repetido", "", "", None);
            assert!(other > 0);
            Ok(())
        })
        .unwrap();
        expected.sort_by(|left, right| {
            left.1
                .to_ascii_lowercase()
                .cmp(&right.1.to_ascii_lowercase())
                .then(left.0.cmp(&right.0))
        });

        let collected = pages(&db, "music");
        assert!(collected.len() > 100);
        assert_eq!(collected.len(), expected.len());
        assert!(collected.iter().take(50).all(|card| card.title.is_empty()));
        let ids: Vec<i64> = collected.iter().map(|card| card.id).collect();
        let unique = ids.iter().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(unique.len(), ids.len());
        assert_eq!(
            collected
                .iter()
                .map(|card| (card.id, card.title.clone()))
                .collect::<Vec<_>>(),
            expected
        );

        let first = list_library(&db, "music", "", false, None).unwrap();
        assert!(first.has_more);
        let boundary = LibraryCursor {
            title: first.items[47].title.clone(),
            id: first.items[47].id,
        };
        let second = list_library(&db, "music", "", false, Some(boundary)).unwrap();
        assert_ne!(second.items[0].id, first.items[0].id);
        assert!(
            !second
                .items
                .iter()
                .any(|card| card.id == first.items[47].id)
        );
        assert_eq!(second.items[0].id, collected[PAGE_SIZE].id);
    }

    #[test]
    fn an_empty_title_cursor_is_not_the_first_page() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        db.with_connection(|connection| {
            for _ in 0..50 {
                insert_card(connection, "music", "", "Nadie", "", None);
            }
            Ok(())
        })
        .unwrap();
        let first = list_library(&db, "music", "", false, None).unwrap();
        assert_eq!(first.items.len(), PAGE_SIZE);
        assert!(first.items.iter().all(|card| card.title.is_empty()));
        let cursor = LibraryCursor {
            title: String::new(),
            id: first.items.last().unwrap().id,
        };
        let second = list_library(&db, "music", "", false, Some(cursor)).unwrap();
        assert_eq!(second.items.len(), 2);
        assert!(!second.has_more);
        assert!(
            second
                .items
                .iter()
                .all(|card| card.id > first.items.last().unwrap().id)
        );
    }

    #[test]
    fn each_library_keeps_its_card_and_its_cover_for_one_file() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        db.with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO stored_files (
                        storage, path, path_key, size_bytes, modified_at, container, status,
                        created_at, updated_at
                     ) VALUES ('managed', 'f41.mp4', 'c:/biblioteca/f41.mp4', 10, ?1, 'mp4',
                        'available', ?1, ?1)",
                    [WHEN],
                )
                .unwrap();
            let file_id = connection.last_insert_rowid();
            let music = insert_card(
                connection,
                "music",
                "Cancion",
                "Artista",
                "Disco",
                Some(1000),
            );
            let video = insert_card(connection, "video", "Cancion", "", "", None);
            let movie = insert_card(connection, "movie", "", "", "", None);
            for item in [music, video] {
                connection
                    .execute(
                        "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                         VALUES (?1, ?2, 'primary', ?3)",
                        params![item, file_id, WHEN],
                    )
                    .unwrap();
            }
            insert_image(connection, music, "embedded", "embedded/music.jpg", 0);
            insert_image(connection, music, "user", "user/music.jpg", 1);
            insert_image(connection, video, "embedded", "embedded/video.jpg", 1);
            let stored: i64 = connection
                .query_row(
                    "SELECT COUNT(DISTINCT stored_file_id) FROM item_files",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(stored, 1);
            let _ = movie;
            Ok(())
        })
        .unwrap();

        let music = list_library(&db, "music", "", false, None).unwrap();
        let video = list_library(&db, "video", "", false, None).unwrap();
        let movie = list_library(&db, "movie", "", false, None).unwrap();
        assert_eq!(music.items.len(), 1);
        assert_eq!(video.items.len(), 1);
        assert_eq!(movie.items.len(), 1);
        assert_ne!(music.items[0].id, video.items[0].id);
        assert_eq!(music.items[0].cover.as_deref(), Some("user/music.jpg"));
        assert_eq!(video.items[0].cover.as_deref(), Some("embedded/video.jpg"));
        assert_eq!(music.items[0].artist, "Artista");
        assert_eq!(music.items[0].album, "Disco");
        assert_eq!(music.items[0].duration_ms, Some(1000));
        assert_eq!(video.items[0].artist, "");
        assert_eq!(video.items[0].duration_ms, None);
        assert_eq!(video.items[0].cover.as_deref(), Some("embedded/video.jpg"));
        assert!(movie.items[0].title.is_empty());
        assert!(movie.items[0].cover.is_none());
        assert!(list_library(&db, "otra", "", false, None).is_err());
    }

    fn search_pages(db: &Database, library: &str, query: &str) -> Vec<LibraryCard> {
        let mut cursor = None;
        let mut collected = Vec::new();
        let mut guards = 0;
        loop {
            let page = list_library(db, library, query, false, cursor.clone()).unwrap();
            if page.has_more {
                assert_eq!(page.items.len(), PAGE_SIZE);
            } else {
                assert!(page.items.len() <= PAGE_SIZE);
            }
            let last = page.items.last().cloned();
            collected.extend(page.items);
            guards += 1;
            assert!(guards < 20, "la paginación no termina");
            if !page.has_more {
                break;
            }
            let last = last.unwrap();
            cursor = Some(LibraryCursor {
                title: last.title,
                id: last.id,
            });
        }
        collected
    }

    #[test]
    fn search_matches_title_artist_or_album_inside_one_library() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        db.with_connection(|connection| {
            insert_card(connection, "music", "Cancion", "Nadie", "Nada", None);
            insert_card(connection, "music", "Otro", "Camila", "Nada", None);
            insert_card(connection, "music", "Otro", "Nadie", "Coleccion", None);
            insert_card(connection, "music", "Canción", "Nadie", "Nada", None);
            insert_card(connection, "music", "Éxito", "Nadie", "Nada", None);
            let genre = insert_card(connection, "music", "Ajeno", "Nadie", "Nada", None);
            connection
                .execute(
                    "UPDATE media_items SET genre = 'Jazz' WHERE id = ?1",
                    [genre],
                )
                .unwrap();
            insert_card(connection, "video", "Cancion", "Camila", "Coleccion", None);
            Ok(())
        })
        .unwrap();

        let titles = |query: &str| {
            search_pages(&db, "music", query)
                .into_iter()
                .map(|card| card.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titles("anc"),
            vec!["Cancion".to_string(), "Canción".to_string()]
        );
        assert_eq!(titles("CANCION"), vec!["Cancion".to_string()]);
        assert_eq!(titles("cam"), vec!["Otro".to_string()]);
        assert_eq!(titles("cole"), vec!["Otro".to_string()]);
        assert_eq!(titles("canción"), vec!["Canción".to_string()]);
        assert!(
            titles("CANCIÓN").is_empty(),
            "LIKE no pliega la mayúscula de una letra con tilde"
        );
        assert_eq!(titles("cancion"), vec!["Cancion".to_string()]);
        assert!(
            titles("éxito").is_empty(),
            "LIKE no pliega la mayúscula Unicode"
        );
        assert!(titles("Jazz").is_empty());
        assert!(titles("   ").is_empty() || titles("   ").len() > 1);
        assert_eq!(titles("   ").len(), titles("").len());
        assert!(titles("").len() > titles("anc").len());
        assert!(list_library(&db, "music", &"a".repeat(201), false, None).is_err());
    }

    #[test]
    fn search_treats_wildcards_quotes_and_repeated_titles_literally() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let mut expected = Vec::new();
        db.with_connection(|connection| {
            insert_card(connection, "music", "100%", "Nadie", "Nada", None);
            insert_card(connection, "music", "a_b", "Nadie", "Nada", None);
            insert_card(connection, "music", "axb", "Nadie", "Nada", None);
            insert_card(connection, "music", "a\\b", "O'Brien", "Nada", None);
            insert_card(connection, "music", "Suelto", "Nadie", "Nada", None);
            for index in 0..110 {
                let title = if index < 40 {
                    "Repetido".to_string()
                } else {
                    format!("Tema {index:03}")
                };
                let id = insert_card(connection, "music", &title, "Nadie", "Buscado", Some(1000));
                expected.push((id, title));
            }
            insert_card(connection, "video", "Repetido", "Nadie", "Buscado", None);
            Ok(())
        })
        .unwrap();
        let before: i64 = db
            .with_connection(|connection| {
                connection.query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))
            })
            .unwrap();
        let injected = list_library(&db, "music", "%' OR title LIKE '%", false, None).unwrap();
        let after: i64 = db
            .with_connection(|connection| {
                connection.query_row("SELECT COUNT(*) FROM media_items", [], |row| row.get(0))
            })
            .unwrap();
        assert!(injected.items.is_empty());
        assert_eq!(before, after);

        let titles = |query: &str| {
            search_pages(&db, "music", query)
                .into_iter()
                .map(|card| card.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(titles("%"), vec!["100%".to_string()]);
        assert_eq!(titles("_"), vec!["a_b".to_string()]);
        assert_eq!(titles("\\"), vec!["a\\b".to_string()]);
        assert_eq!(titles("O'Brien"), vec!["a\\b".to_string()]);

        expected.sort_by(|left, right| {
            left.1
                .to_ascii_lowercase()
                .cmp(&right.1.to_ascii_lowercase())
                .then(left.0.cmp(&right.0))
        });
        let collected = search_pages(&db, "music", "Buscado");
        assert!(collected.len() > 100);
        assert_eq!(collected.len(), expected.len());
        let ids: Vec<i64> = collected.iter().map(|card| card.id).collect();
        assert_eq!(
            ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
            ids.len()
        );
        assert_eq!(
            collected
                .iter()
                .map(|card| (card.id, card.title.clone()))
                .collect::<Vec<_>>(),
            expected
        );
        let first = list_library(&db, "music", "Buscado", false, None).unwrap();
        assert!(first.has_more);
        let cursor = LibraryCursor {
            title: first.items.last().unwrap().title.clone(),
            id: first.items.last().unwrap().id,
        };
        let second = list_library(&db, "music", "Buscado", false, Some(cursor)).unwrap();
        assert!(
            !second
                .items
                .iter()
                .any(|card| { first.items.iter().any(|shown| shown.id == card.id) })
        );
    }

    fn favorite_pages(db: &Database, library: &str, query: &str) -> Vec<LibraryCard> {
        let mut cursor = None;
        let mut collected = Vec::new();
        let mut guards = 0;
        loop {
            let page = list_library(db, library, query, true, cursor.clone()).unwrap();
            if page.has_more {
                assert_eq!(page.items.len(), PAGE_SIZE);
            } else {
                assert!(page.items.len() <= PAGE_SIZE);
            }
            let last = page.items.last().cloned();
            collected.extend(page.items);
            guards += 1;
            assert!(guards < 20, "la paginación no termina");
            if !page.has_more {
                break;
            }
            let last = last.unwrap();
            cursor = Some(LibraryCursor {
                title: last.title,
                id: last.id,
            });
        }
        collected
    }

    fn edited_fields(db: &Database, id: i64) -> String {
        db.with_connection(|connection| {
            connection.query_row(
                "SELECT user_edited_fields FROM media_items WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
        })
        .unwrap()
    }

    #[test]
    fn favorite_persists_after_reopen_without_changing_edited_fields() {
        let scratch = Scratch::new();
        let path = scratch.path.join("library.db");
        let id = {
            let db = initialize(&path).unwrap();
            let id = db
                .with_connection(|connection| {
                    Ok(insert_card(
                        connection, "music", "Cancion", "Artista", "Disco", None,
                    ))
                })
                .unwrap();
            assert_eq!(edited_fields(&db, id), "{}");
            assert!(set_favorite(&db, "music", id, true).unwrap());
            assert_eq!(edited_fields(&db, id), "{}");
            assert!(set_favorite(&db, "video", id, false).is_err());
            assert!(set_favorite(&db, "music", 999, true).is_err());
            id
        };
        let db = initialize(&path).unwrap();
        let page = list_library(&db, "music", "", false, None).unwrap();
        assert!(page.items[0].favorite);
        assert_eq!(page.items[0].id, id);
        assert!(!set_favorite(&db, "music", id, false).unwrap());
        assert_eq!(edited_fields(&db, id), "{}");
        assert!(
            list_library(&db, "music", "", true, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert!(!list_library(&db, "music", "", false, None).unwrap().items[0].favorite);
    }

    #[test]
    fn a_sqlite_failure_leaves_the_favorite_unchanged() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let id = db
            .with_connection(|connection| {
                let id = insert_card(connection, "music", "Cancion", "Artista", "Disco", None);
                connection.execute(
                    "CREATE TRIGGER block_favorite
                     BEFORE UPDATE ON media_items
                     BEGIN
                       SELECT RAISE(ABORT, 'fallo de prueba');
                     END",
                    [],
                )?;
                Ok(id)
            })
            .unwrap();
        assert!(set_favorite(&db, "music", id, true).is_err());
        let page = list_library(&db, "music", "", false, None).unwrap();
        assert!(!page.items[0].favorite);
        assert_eq!(edited_fields(&db, id), "{}");
    }

    #[test]
    fn shared_file_cards_keep_independent_favorites() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let (music_id, video_id) = db
            .with_connection(|connection| {
                connection.execute(
                    "INSERT INTO stored_files (
                        storage, path, path_key, size_bytes, modified_at, container, status,
                        created_at, updated_at
                     ) VALUES ('managed', 'compartido.mp4', 'compartido.mp4', 10, ?1, 'mp4',
                               'available', ?1, ?1)",
                    [WHEN],
                )?;
                let file_id = connection.last_insert_rowid();
                let music_id =
                    insert_card(connection, "music", "Cancion", "Artista", "Disco", None);
                let video_id =
                    insert_card(connection, "video", "Cancion", "Artista", "Disco", None);
                for item_id in [music_id, video_id] {
                    connection.execute(
                        "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                         VALUES (?1, ?2, 'primary', ?3)",
                        params![item_id, file_id, WHEN],
                    )?;
                }
                Ok((music_id, video_id))
            })
            .unwrap();
        assert!(set_favorite(&db, "music", music_id, true).unwrap());
        let music = list_library(&db, "music", "", false, None).unwrap();
        let video = list_library(&db, "video", "", false, None).unwrap();
        assert!(music.items[0].favorite);
        assert!(!video.items[0].favorite);
        assert_eq!(video.items[0].id, video_id);
        let files: i64 = db
            .with_connection(|connection| {
                connection.query_row("SELECT COUNT(*) FROM stored_files", [], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(files, 1);
        assert!(
            list_library(&db, "video", "", true, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            list_library(&db, "music", "Artista", true, None)
                .unwrap()
                .items
                .len(),
            1
        );
    }

    #[test]
    fn favorites_filter_keeps_search_and_pages_after_unmarking() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let mut favorites = Vec::new();
        let boundary = db
            .with_connection(|connection| {
                for index in 0..110 {
                    let title = format!("Tema {index:03}");
                    let album = if index < 100 { "Buscado" } else { "Otro" };
                    let id = insert_card(connection, "music", &title, "Nadie", album, Some(1000));
                    connection
                        .execute("UPDATE media_items SET favorite = 1 WHERE id = ?1", [id])?;
                    favorites.push((id, title));
                }
                for index in 0..12 {
                    insert_card(
                        connection,
                        "music",
                        &format!("Ajeno {index:03}"),
                        "Nadie",
                        "Buscado",
                        None,
                    );
                }
                insert_card(connection, "video", "Tema 000", "Nadie", "Buscado", None);
                Ok(favorites[47].0)
            })
            .unwrap();

        let searched = favorite_pages(&db, "music", "Buscado");
        assert_eq!(searched.len(), 100);
        assert!(
            searched
                .iter()
                .all(|card| card.favorite && card.album == "Buscado")
        );
        assert!(searched.len() > PAGE_SIZE);

        let before = favorite_pages(&db, "music", "");
        assert_eq!(before.len(), 110);
        assert!(!set_favorite(&db, "music", boundary, false).unwrap());
        favorites.retain(|(id, _)| *id != boundary);
        let after = favorite_pages(&db, "music", "");
        assert_eq!(after.len(), favorites.len());
        assert!(!after.iter().any(|card| card.id == boundary));
        assert_eq!(
            after.iter().map(|card| card.id).collect::<Vec<_>>(),
            favorites.iter().map(|(id, _)| *id).collect::<Vec<_>>()
        );
        let ids: Vec<i64> = after.iter().map(|card| card.id).collect();
        assert_eq!(
            ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
            ids.len()
        );
        let first = list_library(&db, "music", "", true, None).unwrap();
        assert_eq!(first.items.len(), PAGE_SIZE);
        assert!(!first.items.iter().any(|card| card.id == boundary));
        let cursor = LibraryCursor {
            title: first.items.last().unwrap().title.clone(),
            id: first.items.last().unwrap().id,
        };
        let second = list_library(&db, "music", "", true, Some(cursor)).unwrap();
        assert!(!second.items.iter().any(|card| {
            first.items.iter().any(|shown| shown.id == card.id) || card.id == boundary
        }));
    }

    fn insert_stored(connection: &rusqlite::Connection, path: &str, status: &str) -> i64 {
        connection
            .execute(
                "INSERT INTO stored_files (
                    storage, path, path_key, size_bytes, modified_at, container, status,
                    created_at, updated_at
                 ) VALUES ('managed', ?1, ?2, 10, ?3, 'mp4', ?4, ?3, ?3)",
                params![path, path.to_ascii_lowercase(), WHEN, status],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn link_primary(connection: &rusqlite::Connection, item: i64, file: i64) {
        connection
            .execute(
                "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                 VALUES (?1, ?2, 'primary', ?3)",
                params![item, file, WHEN],
            )
            .unwrap();
    }

    #[test]
    fn detail_reads_saved_fields_cover_and_registered_status() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let id = db
            .with_connection(|connection| {
                let file = insert_stored(connection, "Z:\\no-existe\\f44.mp4", "available");
                let item = insert_card(
                    connection,
                    "music",
                    "Cancion",
                    "Artista",
                    "Disco",
                    Some(1000),
                );
                connection
                    .execute(
                        "UPDATE media_items
                         SET genre = 'Jazz', year = 1999, description = 'Notas'
                         WHERE id = ?1",
                        [item],
                    )
                    .unwrap();
                link_primary(connection, item, file);
                insert_image(connection, item, "embedded", "embedded/old.jpg", 0);
                insert_image(connection, item, "user", "user/portada.jpg", 1);
                Ok(item)
            })
            .unwrap();

        let detail = get_item(&db, "music", id).unwrap();
        assert_eq!(detail.title, "Cancion");
        assert_eq!(detail.artist, "Artista");
        assert_eq!(detail.album, "Disco");
        assert_eq!(detail.genre, "Jazz");
        assert_eq!(detail.year, Some(1999));
        assert_eq!(detail.description, "Notas");
        assert_eq!(detail.duration_ms, Some(1000));
        assert!(!detail.favorite);
        assert_eq!(detail.cover.as_deref(), Some("user/portada.jpg"));
        assert_eq!(detail.file_status, FileRecordStatus::Available);
        let (status, updated, edited): (String, String, String) = db
            .with_connection(|connection| {
                connection.query_row(
                    "SELECT file.status, file.updated_at, item.user_edited_fields
                     FROM media_items AS item
                     JOIN item_files AS link ON link.media_item_id = item.id
                     JOIN stored_files AS file ON file.id = link.stored_file_id
                     WHERE item.id = ?1",
                    [id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
            })
            .unwrap();
        assert_eq!(status, "available");
        assert_eq!(updated, WHEN);
        assert_eq!(edited, "{}");
    }

    #[test]
    fn detail_without_tags_or_cover_reports_unknown_when_the_file_row_is_absent() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let id = db
            .with_connection(|connection| {
                Ok(insert_card(connection, "music", "clip", "", "", None))
            })
            .unwrap();
        let detail = get_item(&db, "music", id).unwrap();
        assert_eq!(detail.title, "clip");
        assert_eq!(detail.artist, "");
        assert_eq!(detail.album, "");
        assert_eq!(detail.genre, "");
        assert_eq!(detail.year, None);
        assert_eq!(detail.description, "");
        assert_eq!(detail.duration_ms, None);
        assert!(detail.cover.is_none());
        assert_eq!(detail.file_status, FileRecordStatus::Unknown);
    }

    #[test]
    fn shared_file_cards_keep_their_own_detail_and_the_same_registered_status() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let (music, video) = db
            .with_connection(|connection| {
                let file = insert_stored(connection, "f35-concierto.mp4", "missing");
                let music = insert_card(
                    connection,
                    "music",
                    "Cancion",
                    "Artista",
                    "Disco",
                    Some(1000),
                );
                let video = insert_card(connection, "video", "Concierto", "", "", None);
                connection
                    .execute(
                        "UPDATE media_items SET favorite = 1, description = 'Musica' WHERE id = ?1",
                        [music],
                    )
                    .unwrap();
                connection
                    .execute(
                        "UPDATE media_items SET description = 'Video' WHERE id = ?1",
                        [video],
                    )
                    .unwrap();
                link_primary(connection, music, file);
                link_primary(connection, video, file);
                insert_image(connection, music, "embedded", "embedded/11.jpg", 1);
                insert_image(connection, video, "embedded", "embedded/12.jpg", 1);
                Ok((music, video))
            })
            .unwrap();

        let music_detail = get_item(&db, "music", music).unwrap();
        let video_detail = get_item(&db, "video", video).unwrap();
        assert_eq!(music_detail.description, "Musica");
        assert!(music_detail.favorite);
        assert_eq!(music_detail.cover.as_deref(), Some("embedded/11.jpg"));
        assert_eq!(video_detail.description, "Video");
        assert!(!video_detail.favorite);
        assert_eq!(video_detail.cover.as_deref(), Some("embedded/12.jpg"));
        assert_eq!(music_detail.file_status, FileRecordStatus::Missing);
        assert_eq!(video_detail.file_status, FileRecordStatus::Missing);
        assert!(get_item(&db, "video", music).is_err());
        assert!(get_item(&db, "music", 0).is_err());
        let status: String = db
            .with_connection(|connection| {
                connection.query_row("SELECT status FROM stored_files", [], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(status, "missing");
    }
}
