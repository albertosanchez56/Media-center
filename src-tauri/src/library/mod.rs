//! Consulta de una biblioteca. Lee fichas, no archivos físicos.
//!
//! La primera página no usa un cursor. Un título vacío puede ser la
//! continuación de otra página, así que no sirve para reconocer el inicio.
//! Se piden 49 filas y se devuelven 48: si llega la fila de más, hay otra página.

pub mod commands;
mod cover;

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
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryPage {
    pub items: Vec<LibraryCard>,
    pub has_more: bool,
}

pub fn list_library(
    db: &Database,
    library: &str,
    cursor: Option<LibraryCursor>,
) -> Result<LibraryPage, String> {
    if !matches!(library, "music" | "video" | "movie") {
        return Err("La biblioteca no es válida.".into());
    }
    db.with_connection(|connection| query_page(connection, library, cursor.as_ref()))
        .map_err(|error| error.to_string())
}

fn query_page(
    connection: &rusqlite::Connection,
    library: &str,
    cursor: Option<&LibraryCursor>,
) -> Result<LibraryPage, rusqlite::Error> {
    let sql = page_sql(cursor.is_some());
    let mut statement = connection.prepare(&sql)?;
    let mut rows = match cursor {
        None => statement.query(rusqlite::params![page_limit(), library])?,
        Some(cursor) => statement.query(rusqlite::params![
            page_limit(),
            library,
            cursor.title,
            cursor.id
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
            cover: row.get(5)?,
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

/// La colación del cursor es la misma que la de `ORDER BY`.
fn page_sql(with_cursor: bool) -> String {
    let cursor = if with_cursor {
        "AND (item.title > ?3 COLLATE NOCASE OR (item.title = ?3 COLLATE NOCASE AND item.id > ?4))"
    } else {
        ""
    };
    format!(
        "SELECT item.id, item.title, item.artist, item.album, item.duration_ms,
                cover.relative_path
         FROM media_items AS item
         LEFT JOIN media_images AS cover
           ON cover.media_item_id = item.id AND cover.selected = 1
         WHERE item.library = ?2
         {cursor}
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
            let page = list_library(db, library, cursor.clone()).unwrap();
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

        let first = list_library(&db, "music", None).unwrap();
        assert!(first.has_more);
        let boundary = LibraryCursor {
            title: first.items[47].title.clone(),
            id: first.items[47].id,
        };
        let second = list_library(&db, "music", Some(boundary)).unwrap();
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
        let first = list_library(&db, "music", None).unwrap();
        assert_eq!(first.items.len(), PAGE_SIZE);
        assert!(first.items.iter().all(|card| card.title.is_empty()));
        let cursor = LibraryCursor {
            title: String::new(),
            id: first.items.last().unwrap().id,
        };
        let second = list_library(&db, "music", Some(cursor)).unwrap();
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

        let music = list_library(&db, "music", None).unwrap();
        let video = list_library(&db, "video", None).unwrap();
        let movie = list_library(&db, "movie", None).unwrap();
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
        assert!(list_library(&db, "otra", None).is_err());
    }
}
