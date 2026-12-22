//! Guarda título, artista, álbum, género y año de una ficha.
//! En vídeo y película también guarda la descripción.
//! No abre el archivo multimedia ni reescribe `imported_snapshot`.

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::db::Database;

use super::{FileRecordStatus, LibraryDetail};

const TEXT_LIMIT: usize = 1024;
const DESCRIPTION_LIMIT: usize = 4096;
const EDITABLE: [&str; 5] = ["title", "artist", "album", "genre", "year"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct ImportedFields {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<Option<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemUpdateRequest {
    pub id: i64,
    pub library: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i64>,
    pub base_title: String,
    pub base_artist: String,
    pub base_album: String,
    pub base_genre: String,
    pub base_year: Option<i64>,
    pub description: String,
    pub base_description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Draft {
    title: String,
    artist: String,
    album: String,
    genre: String,
    year: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemUpdateResult {
    Saved { detail: LibraryDetail },
    Conflict { detail: LibraryDetail },
}

struct StoredCard {
    title: String,
    artist: String,
    album: String,
    genre: String,
    year: Option<i64>,
    description: String,
    duration_ms: Option<i64>,
    favorite: bool,
    snapshot: String,
    edited: String,
    cover: Option<String>,
    cover_source: Option<super::CoverSource>,
    has_embedded_cover: bool,
    file_status: FileRecordStatus,
}

pub fn imported_from(snapshot: &str) -> ImportedFields {
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(snapshot) else {
        return ImportedFields::default();
    };
    ImportedFields {
        title: text_field(&map, "title"),
        artist: text_field(&map, "artist"),
        album: text_field(&map, "album"),
        genre: text_field(&map, "genre"),
        year: year_field(&map),
        description: text_field(&map, "description"),
    }
}

fn edits_description(library: &str) -> bool {
    matches!(library, "video" | "movie")
}

pub fn update_item(db: &Database, request: &ItemUpdateRequest) -> Result<ItemUpdateResult, String> {
    apply_update(db, request, false)
}

#[cfg(test)]
pub fn update_item_uncommitted(
    db: &Database,
    request: &ItemUpdateRequest,
) -> Result<ItemUpdateResult, String> {
    apply_update(db, request, true)
}

fn apply_update(
    db: &Database,
    request: &ItemUpdateRequest,
    fail_before_commit: bool,
) -> Result<ItemUpdateResult, String> {
    if !matches!(request.library.as_str(), "music" | "video" | "movie") {
        return Err("La biblioteca no es válida.".into());
    }
    let draft = Draft {
        title: trim_text(&request.title, TEXT_LIMIT, "El título es demasiado largo.")?,
        artist: trim_text(
            &request.artist,
            TEXT_LIMIT,
            "El artista es demasiado largo.",
        )?,
        album: trim_text(&request.album, TEXT_LIMIT, "El álbum es demasiado largo.")?,
        genre: trim_text(&request.genre, TEXT_LIMIT, "El género es demasiado largo.")?,
        year: checked_year(request.year)?,
    };
    let description = if edits_description(&request.library) {
        Some(trim_text(
            &request.description,
            DESCRIPTION_LIMIT,
            "La descripción es demasiado larga.",
        )?)
    } else {
        None
    };
    let step = db
        .with_connection(|connection| {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let Some(stored) = load_card(&tx, request.id, &request.library)? else {
                return Ok(Step::Missing);
            };
            if stored.title != request.base_title
                || stored.artist != request.base_artist
                || stored.album != request.base_album
                || stored.genre != request.base_genre
                || stored.year != request.base_year
                || description.is_some() && stored.description != request.base_description
            {
                return Ok(Step::Conflict(detail_from(
                    request.id,
                    &stored,
                    &stored.title,
                    &stored.artist,
                    &stored.album,
                    &stored.genre,
                    stored.year,
                    &stored.description,
                )));
            }
            let edited = rewrite_protections(
                &stored.edited,
                &stored.snapshot,
                &draft,
                description.as_deref(),
            );
            let saved_description = description
                .clone()
                .unwrap_or_else(|| stored.description.clone());
            if let Some(text) = &description {
                tx.execute(
                    "UPDATE media_items
                     SET title = ?1, artist = ?2, album = ?3, genre = ?4, year = ?5,
                         description = ?6, user_edited_fields = ?7, updated_at = ?8
                     WHERE id = ?9 AND library = ?10",
                    params![
                        draft.title,
                        draft.artist,
                        draft.album,
                        draft.genre,
                        draft.year,
                        text,
                        edited,
                        super::now_iso(),
                        request.id,
                        request.library
                    ],
                )?;
            } else {
                tx.execute(
                    "UPDATE media_items
                     SET title = ?1, artist = ?2, album = ?3, genre = ?4, year = ?5,
                         user_edited_fields = ?6, updated_at = ?7
                     WHERE id = ?8 AND library = ?9",
                    params![
                        draft.title,
                        draft.artist,
                        draft.album,
                        draft.genre,
                        draft.year,
                        edited,
                        super::now_iso(),
                        request.id,
                        request.library
                    ],
                )?;
            }
            if fail_before_commit {
                return Ok(Step::RolledBack);
            }
            tx.commit()?;
            Ok(Step::Saved(detail_from(
                request.id,
                &stored,
                &draft.title,
                &draft.artist,
                &draft.album,
                &draft.genre,
                draft.year,
                &saved_description,
            )))
        })
        .map_err(|error| error.to_string())?;
    match step {
        Step::Saved(detail) => Ok(ItemUpdateResult::Saved { detail }),
        Step::Conflict(detail) => Ok(ItemUpdateResult::Conflict { detail }),
        Step::Missing => Err("La ficha no está en esta biblioteca.".into()),
        Step::RolledBack => Err("No se han podido guardar los cambios.".into()),
    }
}

enum Step {
    Saved(LibraryDetail),
    Conflict(LibraryDetail),
    Missing,
    RolledBack,
}

fn detail_from(
    id: i64,
    stored: &StoredCard,
    title: &str,
    artist: &str,
    album: &str,
    genre: &str,
    year: Option<i64>,
    description: &str,
) -> LibraryDetail {
    LibraryDetail {
        id,
        title: title.to_string(),
        artist: artist.to_string(),
        album: album.to_string(),
        genre: genre.to_string(),
        year,
        description: description.to_string(),
        duration_ms: stored.duration_ms,
        favorite: stored.favorite,
        cover: stored.cover.clone(),
        selected_cover_source: stored.cover_source,
        has_embedded_cover: stored.has_embedded_cover,
        file_status: stored.file_status.clone(),
        imported: imported_from(&stored.snapshot),
    }
}

fn source_of(value: Option<String>) -> rusqlite::Result<Option<super::CoverSource>> {
    super::cover_source_from(value).map_err(|_| rusqlite::Error::InvalidColumnName("source".into()))
}

fn load_card(
    connection: &rusqlite::Connection,
    id: i64,
    library: &str,
) -> rusqlite::Result<Option<StoredCard>> {
    connection
        .query_row(
            "SELECT item.title, item.artist, item.album, item.genre, item.year,
                    item.description, item.duration_ms, item.favorite,
                    item.imported_snapshot, item.user_edited_fields,
                    cover.relative_path, cover.source, file.status,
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
            params![id, library],
            |row| {
                let source: Option<String> = row.get(11)?;
                let status: Option<String> = row.get(12)?;
                let embedded: i64 = row.get(13)?;
                Ok(StoredCard {
                    title: row.get(0)?,
                    artist: row.get(1)?,
                    album: row.get(2)?,
                    genre: row.get(3)?,
                    year: row.get(4)?,
                    description: row.get(5)?,
                    duration_ms: row.get(6)?,
                    favorite: row.get::<_, i64>(7)? != 0,
                    snapshot: row.get(8)?,
                    edited: row.get(9)?,
                    cover: row.get(10)?,
                    cover_source: source_of(source)?,
                    has_embedded_cover: embedded != 0,
                    file_status: match status.as_deref() {
                        Some("available") => FileRecordStatus::Available,
                        Some("missing") => FileRecordStatus::Missing,
                        _ => FileRecordStatus::Unknown,
                    },
                })
            },
        )
        .optional()
}

fn trim_text(value: &str, limit: usize, too_long: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.chars().count() > limit {
        return Err(too_long.to_string());
    }
    Ok(trimmed.to_string())
}

fn checked_year(year: Option<i64>) -> Result<Option<i64>, String> {
    match year {
        None => Ok(None),
        Some(value) if (1000..=9999).contains(&value) => Ok(Some(value)),
        Some(_) => Err("El año tiene que estar entre 1000 y 9999.".into()),
    }
}

fn text_field(map: &Map<String, Value>, key: &str) -> Option<String> {
    match map.get(key) {
        Some(Value::String(value)) => Some(value.clone()),
        Some(Value::Null) => Some(String::new()),
        _ => None,
    }
}

fn year_field(map: &Map<String, Value>) -> Option<Option<i64>> {
    match map.get("year") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::Number(number)) => number.as_i64().map(Some),
        _ => None,
    }
}

fn listed_names(value: &Value) -> BTreeSet<String> {
    match value {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        Value::Object(map) => map.keys().cloned().collect(),
        _ => BTreeSet::new(),
    }
}

fn is_editable(name: &str, with_description: bool) -> bool {
    EDITABLE.contains(&name) || (with_description && name == "description")
}

/// Conserva la forma JSON ya guardada y cualquier nombre que este editor no trata.
/// `description` solo entra cuando la biblioteca es vídeo o película.
fn rewrite_protections(
    existing: &str,
    snapshot: &str,
    draft: &Draft,
    description: Option<&str>,
) -> String {
    let parsed =
        serde_json::from_str::<Value>(existing).unwrap_or_else(|_| Value::Array(Vec::new()));
    let names = listed_names(&parsed);
    let imported = imported_from(snapshot);
    let with_description = description.is_some();
    let mut protect = vec![
        (
            "title",
            protect_text(
                names.contains("title"),
                imported.title.as_deref(),
                &draft.title,
            ),
        ),
        (
            "artist",
            protect_text(
                names.contains("artist"),
                imported.artist.as_deref(),
                &draft.artist,
            ),
        ),
        (
            "album",
            protect_text(
                names.contains("album"),
                imported.album.as_deref(),
                &draft.album,
            ),
        ),
        (
            "genre",
            protect_text(
                names.contains("genre"),
                imported.genre.as_deref(),
                &draft.genre,
            ),
        ),
        (
            "year",
            protect_year(names.contains("year"), imported.year, draft.year),
        ),
    ];
    if let Some(saved) = description {
        protect.push((
            "description",
            protect_text(
                names.contains("description"),
                imported.description.as_deref(),
                saved,
            ),
        ));
    }
    let rewritten = match parsed {
        Value::Array(items) => {
            let mut kept: Vec<Value> = items
                .into_iter()
                .filter(|item| {
                    item.as_str()
                        .is_none_or(|name| !is_editable(name, with_description))
                })
                .collect();
            for (name, on) in protect {
                if on {
                    kept.push(Value::String(name.to_string()));
                }
            }
            Value::Array(kept)
        }
        Value::Object(map) => {
            let mut next = Map::new();
            for (key, value) in &map {
                if !is_editable(key, with_description) {
                    next.insert(key.clone(), value.clone());
                }
            }
            for (name, on) in &protect {
                if *on {
                    let value = map.get(*name).cloned().unwrap_or(Value::Bool(true));
                    next.insert((*name).to_string(), value);
                }
            }
            Value::Object(next)
        }
        _ => {
            let mut kept = Vec::new();
            for (name, on) in protect {
                if on {
                    kept.push(Value::String(name.to_string()));
                }
            }
            Value::Array(kept)
        }
    };
    rewritten.to_string()
}

fn protect_text(existing: bool, imported: Option<&str>, saved: &str) -> bool {
    match imported {
        Some(value) => saved != value,
        None if !saved.is_empty() => true,
        None => existing,
    }
}

fn protect_year(existing: bool, imported: Option<Option<i64>>, saved: Option<i64>) -> bool {
    match imported {
        Some(value) => saved != value,
        None if saved.is_some() => true,
        None => existing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use crate::tags::{self, CardDraft};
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
                "mc-f51-{}-{}",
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

    fn insert_item(
        connection: &rusqlite::Connection,
        library: &str,
        title: &str,
        snapshot: &str,
        edited: &str,
    ) -> i64 {
        connection
            .execute(
                "INSERT INTO media_items (
                    library, title, artist, album, genre, year, description, duration_ms, favorite,
                    imported_snapshot, user_edited_fields, created_at, updated_at
                 ) VALUES (?1, ?2, 'Artista', 'Disco', 'Rock', 1999, 'Notas', 1000, 0, ?3, ?4, ?5, ?5)",
                params![library, title, snapshot, edited, WHEN],
            )
            .unwrap();
        connection.last_insert_rowid()
    }

    fn request(id: i64, library: &str, title: &str) -> ItemUpdateRequest {
        ItemUpdateRequest {
            id,
            library: library.to_string(),
            title: title.to_string(),
            artist: "Artista".into(),
            album: "Disco".into(),
            genre: "Rock".into(),
            year: Some(1999),
            base_title: "Cancion".into(),
            base_artist: "Artista".into(),
            base_album: "Disco".into(),
            base_genre: "Rock".into(),
            base_year: Some(1999),
            description: "Notas".into(),
            base_description: "Notas".into(),
        }
    }

    fn column(db: &Database, id: i64, sql: &str) -> String {
        db.with_connection(|connection| connection.query_row(sql, [id], |row| row.get(0)))
            .unwrap()
    }

    fn names(json: &str) -> BTreeSet<String> {
        listed_names(&serde_json::from_str(json).unwrap())
    }

    #[test]
    fn saving_trims_fields_and_keeps_the_snapshot_and_the_file() {
        let scratch = Scratch::new();
        let media = scratch.path.join("tema.mp4");
        fs::write(&media, b"original-bytes").unwrap();
        let modified = fs::metadata(&media).unwrap().modified().unwrap();
        let db = database(&scratch);
        let snapshot = r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999,"description":"Notas"}"#;
        let id = db
            .with_connection(|connection| {
                let item = insert_item(
                    connection,
                    "music",
                    "Cancion",
                    snapshot,
                    r#"["description","favorite"]"#,
                );
                connection
                    .execute(
                        "INSERT INTO stored_files (
                            storage, path, path_key, size_bytes, modified_at, container, status,
                            created_at, updated_at
                         ) VALUES ('managed', ?1, ?2, 15, ?3, 'mp4', 'available', ?3, ?3)",
                        params![media.to_string_lossy(), format!("k-{item}"), WHEN],
                    )
                    .unwrap();
                let file = connection.last_insert_rowid();
                connection
                    .execute(
                        "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                         VALUES (?1, ?2, 'primary', ?3)",
                        params![item, file, WHEN],
                    )
                    .unwrap();
                Ok(item)
            })
            .unwrap();
        let mut change = request(id, "music", "  Nuevo  ");
        change.artist = "  ".into();
        change.album = String::new();
        change.genre = "Jazz".into();
        change.year = None;

        let ItemUpdateResult::Saved { detail } = update_item(&db, &change).unwrap() else {
            panic!("tendría que guardar");
        };
        assert_eq!(detail.title, "Nuevo");
        assert_eq!(detail.artist, "");
        assert_eq!(detail.album, "");
        assert_eq!(detail.genre, "Jazz");
        assert_eq!(detail.year, None);
        assert_eq!(detail.description, "Notas");
        assert_eq!(detail.duration_ms, Some(1000));
        assert!(!detail.favorite);

        let reopened = initialize(&scratch.path.join("library.db")).unwrap();
        let again = super::super::get_item(&reopened, "music", id).unwrap();
        assert_eq!(again.title, "Nuevo");
        assert_eq!(again.artist, "");
        assert_eq!(again.year, None);
        assert_eq!(again.imported.title.as_deref(), Some("Cancion"));
        assert_eq!(
            column(
                &reopened,
                id,
                "SELECT imported_snapshot FROM media_items WHERE id = ?1"
            ),
            snapshot
        );
        assert_eq!(
            column(
                &reopened,
                id,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            "Notas"
        );
        let protected = names(&column(
            &reopened,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(protected.contains("title"));
        assert!(protected.contains("artist"));
        assert!(protected.contains("album"));
        assert!(protected.contains("genre"));
        assert!(protected.contains("year"));
        assert!(protected.contains("description"));
        assert!(protected.contains("favorite"));
        assert_eq!(fs::read(&media).unwrap(), b"original-bytes");
        assert_eq!(fs::metadata(&media).unwrap().modified().unwrap(), modified);
        let file_updated: String = reopened
            .with_connection(|connection| {
                connection.query_row("SELECT updated_at FROM stored_files", [], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(file_updated, WHEN);
    }

    #[test]
    fn editing_one_field_keeps_previous_protections() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot =
            r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(
                    connection,
                    "music",
                    "Personal",
                    snapshot,
                    r#"["title","description",42]"#,
                ))
            })
            .unwrap();
        let mut change = request(id, "music", "Personal");
        change.base_title = "Personal".into();
        change.artist = "Otro".into();
        let ItemUpdateResult::Saved { .. } = update_item(&db, &change).unwrap() else {
            panic!("tendría que guardar");
        };
        let stored = column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        );
        let value: Value = serde_json::from_str(&stored).unwrap();
        let Value::Array(items) = value else {
            panic!("conserva el array: {stored}");
        };
        assert!(
            items
                .iter()
                .any(|item| item.as_str() == Some("description"))
        );
        assert!(items.iter().any(|item| item.as_str() == Some("title")));
        assert!(items.iter().any(|item| item.as_str() == Some("artist")));
        assert!(items.iter().any(|item| item == &Value::Number(42.into())));
        assert_eq!(
            column(
                &db,
                id,
                "SELECT imported_snapshot FROM media_items WHERE id = ?1"
            ),
            snapshot
        );

        let object_id = db
            .with_connection(|connection| {
                Ok(insert_item(
                    connection,
                    "video",
                    "Cancion",
                    snapshot,
                    r#"{"description":"nota","extra":1}"#,
                ))
            })
            .unwrap();
        let mut object_change = request(object_id, "video", "Cancion");
        object_change.genre = "Jazz".into();
        update_item(&db, &object_change).unwrap();
        let object: Value = serde_json::from_str(&column(
            &db,
            object_id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ))
        .unwrap();
        assert_eq!(object["description"], "nota");
        assert_eq!(object["extra"], 1);
        assert_eq!(object["genre"], true);
        assert!(object.get("title").is_none());
    }

    #[test]
    fn a_value_without_an_imported_field_becomes_protected_and_restore_drops_only_that_name() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot = r#"{"title":"Cancion","artist":"Artista"}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(connection, "music", "Cancion", snapshot, "[]"))
            })
            .unwrap();
        let mut change = request(id, "music", "Cancion");
        change.genre = "Jazz".into();
        update_item(&db, &change).unwrap();
        let protected = names(&column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(protected.contains("genre"));
        assert!(!protected.contains("title"));
        let detail = super::super::get_item(&db, "music", id).unwrap();
        assert!(detail.imported.genre.is_none());
        assert_eq!(detail.imported.title.as_deref(), Some("Cancion"));
        assert!(detail.imported.year.is_none());

        let mut title_restore = request(id, "music", "Cancion");
        title_restore.base_genre = "Jazz".into();
        title_restore.genre = "Jazz".into();
        update_item(&db, &title_restore).unwrap();
        let still = names(&column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(still.contains("genre"));

        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET title = 'Personal', user_edited_fields = ?2 WHERE id = ?1",
                params![id, r#"["title","genre"]"#],
            )?;
            Ok(())
        })
        .unwrap();
        let mut back = request(id, "music", "Cancion");
        back.base_title = "Personal".into();
        back.base_genre = "Jazz".into();
        back.genre = "Jazz".into();
        update_item(&db, &back).unwrap();
        let after = names(&column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(!after.contains("title"));
        assert!(after.contains("genre"));
        assert_eq!(
            column(&db, id, "SELECT title FROM media_items WHERE id = ?1"),
            "Cancion"
        );
        assert_eq!(
            column(
                &db,
                id,
                "SELECT imported_snapshot FROM media_items WHERE id = ?1"
            ),
            snapshot
        );
    }

    #[test]
    fn a_newer_edit_conflicts_but_a_favorite_does_not() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot =
            r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(connection, "music", "Cancion", snapshot, "{}"))
            })
            .unwrap();
        db.with_connection(|connection| {
            connection.execute("UPDATE media_items SET title = 'Ajena' WHERE id = ?1", [id])?;
            Ok(())
        })
        .unwrap();
        let mut change = request(id, "music", "Mia");
        let ItemUpdateResult::Conflict { detail } = update_item(&db, &change).unwrap() else {
            panic!("tendría que avisar del conflicto");
        };
        assert_eq!(detail.title, "Ajena");
        assert_eq!(
            column(&db, id, "SELECT title FROM media_items WHERE id = ?1"),
            "Ajena"
        );

        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET title = 'Cancion', favorite = 1, updated_at = ?2 WHERE id = ?1",
                params![id, "2026-12-06T00:00:00Z"],
            )?;
            Ok(())
        })
        .unwrap();
        change.title = "Mia".into();
        let ItemUpdateResult::Saved { detail } = update_item(&db, &change).unwrap() else {
            panic!("el favorito no es un conflicto");
        };
        assert!(detail.favorite);
        assert_eq!(detail.title, "Mia");
        let protected = names(&column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(protected.contains("title"));
        assert!(!protected.contains("favorite"));
    }

    #[test]
    fn shared_cards_and_a_failed_commit_leave_the_other_row_and_the_file() {
        let scratch = Scratch::new();
        let media = scratch.path.join("compartido.mp4");
        fs::write(&media, b"same-bytes").unwrap();
        let db = database(&scratch);
        let snapshot =
            r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999}"#;
        let (music, video) = db
            .with_connection(|connection| {
                connection
                    .execute(
                        "INSERT INTO stored_files (
                            storage, path, path_key, size_bytes, modified_at, container, status,
                            created_at, updated_at
                         ) VALUES ('managed', ?1, 'compartido', 10, ?2, 'mp4', 'available', ?2, ?2)",
                        params![media.to_string_lossy(), WHEN],
                    )
                    .unwrap();
                let file = connection.last_insert_rowid();
                let music = insert_item(connection, "music", "Cancion", snapshot, "{}");
                let video = insert_item(connection, "video", "Concierto", snapshot, "{}");
                for item in [music, video] {
                    connection
                        .execute(
                            "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                             VALUES (?1, ?2, 'primary', ?3)",
                            params![item, file, WHEN],
                        )
                        .unwrap();
                }
                Ok((music, video))
            })
            .unwrap();
        let saved = update_item(&db, &request(music, "music", "Solo musica")).unwrap();
        assert!(matches!(saved, ItemUpdateResult::Saved { .. }));
        assert_eq!(
            column(&db, video, "SELECT title FROM media_items WHERE id = ?1"),
            "Concierto"
        );
        assert_eq!(
            column(
                &db,
                video,
                "SELECT user_edited_fields FROM media_items WHERE id = ?1"
            ),
            "{}"
        );
        assert_eq!(fs::read(&media).unwrap(), b"same-bytes");

        let mut blocked = request(music, "music", "No llega");
        blocked.base_title = "Solo musica".into();
        let error = update_item_uncommitted(&db, &blocked).unwrap_err();
        assert_eq!(error, "No se han podido guardar los cambios.");
        assert_eq!(
            column(&db, music, "SELECT title FROM media_items WHERE id = ?1"),
            "Solo musica"
        );
        assert_eq!(fs::read(&media).unwrap(), b"same-bytes");
    }

    #[test]
    fn invalid_values_and_a_missing_card_do_not_write() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot =
            r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(connection, "music", "Cancion", snapshot, "{}"))
            })
            .unwrap();
        let mut year = request(id, "music", "Cancion");
        year.year = Some(999);
        assert!(update_item(&db, &year).unwrap_err().contains("1000"));
        let mut long = request(id, "music", &"a".repeat(1025));
        assert!(
            update_item(&db, &long)
                .unwrap_err()
                .contains("demasiado largo")
        );
        long.title = "Cancion".into();
        long.library = "otra".into();
        assert!(
            update_item(&db, &long)
                .unwrap_err()
                .contains("no es válida")
        );
        assert!(update_item(&db, &request(id, "video", "Otra")).is_err());
        assert_eq!(
            column(&db, id, "SELECT title FROM media_items WHERE id = ?1"),
            "Cancion"
        );
        assert_eq!(
            column(
                &db,
                id,
                "SELECT user_edited_fields FROM media_items WHERE id = ?1"
            ),
            "{}"
        );
        assert_eq!(
            column(&db, id, "SELECT updated_at FROM media_items WHERE id = ?1"),
            WHEN
        );
    }

    #[test]
    fn a_later_read_keeps_the_edited_field() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot = r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999,"description":"Notas"}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(connection, "music", "Cancion", snapshot, "{}"))
            })
            .unwrap();
        update_item(&db, &request(id, "music", "Personal")).unwrap();
        let edited = column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        );
        let current = CardDraft {
            title: "Personal".into(),
            artist: "Artista".into(),
            album: "Disco".into(),
            genre: "Rock".into(),
            year: Some(1999),
            description: "Notas".into(),
            duration_ms: Some(1000),
            snapshot: snapshot.into(),
            cover: None,
            tags_read: true,
        };
        let incoming = CardDraft {
            title: "Del archivo".into(),
            artist: "Nuevo".into(),
            album: "Otro".into(),
            genre: "Pop".into(),
            year: Some(2001),
            description: "Otra".into(),
            duration_ms: Some(50),
            snapshot: r#"{"title":"Del archivo"}"#.into(),
            cover: None,
            tags_read: true,
        };
        let merged = tags::apply_protected(&current, &edited, &incoming);
        assert_eq!(merged.title, "Personal");
        assert_eq!(merged.artist, "Nuevo");
        assert_eq!(merged.snapshot, incoming.snapshot);
    }

    #[test]
    fn music_keeps_an_imported_description_and_its_protection() {
        let scratch = Scratch::new();
        let db = database(&scratch);
        let snapshot = r#"{"title":"Cancion","artist":"Artista","album":"Disco","genre":"Rock","year":1999,"description":"Notas"}"#;
        let id = db
            .with_connection(|connection| {
                Ok(insert_item(
                    connection,
                    "music",
                    "Cancion",
                    snapshot,
                    r#"["description","favorite"]"#,
                ))
            })
            .unwrap();
        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET description = 'Ya importada' WHERE id = ?1",
                [id],
            )?;
            Ok(())
        })
        .unwrap();
        let mut change = request(id, "music", "Mia");
        change.description = "🎵".repeat(5000);
        change.base_description = "Otra".into();
        let ItemUpdateResult::Saved { detail } = update_item(&db, &change).unwrap() else {
            panic!("la descripción no bloquea un guardado de música");
        };
        assert_eq!(detail.title, "Mia");
        assert_eq!(detail.description, "Ya importada");
        assert_eq!(
            column(&db, id, "SELECT description FROM media_items WHERE id = ?1"),
            "Ya importada"
        );
        assert_eq!(
            column(
                &db,
                id,
                "SELECT imported_snapshot FROM media_items WHERE id = ?1"
            ),
            snapshot
        );
        let protected = names(&column(
            &db,
            id,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(protected.contains("description"));
        assert!(protected.contains("favorite"));
        assert!(protected.contains("title"));
    }

    #[test]
    fn a_video_description_keeps_lines_unicode_and_the_other_card() {
        let scratch = Scratch::new();
        let media = scratch.path.join("compartido.mp4");
        fs::write(&media, b"same-bytes").unwrap();
        let modified = fs::metadata(&media).unwrap().modified().unwrap();
        let db = database(&scratch);
        let snapshot = r#"{"title":"Cancion","description":"Notas"}"#;
        let text = "Línea uno\nÑandú 🎵";
        let (music, video) = db
            .with_connection(|connection| {
                connection
                    .execute(
                        "INSERT INTO stored_files (
                            storage, path, path_key, size_bytes, modified_at, container, status,
                            created_at, updated_at
                         ) VALUES ('managed', ?1, 'compartido-f53', 10, ?2, 'mp4', 'available', ?2, ?2)",
                        params![media.to_string_lossy(), WHEN],
                    )
                    .unwrap();
                let file = connection.last_insert_rowid();
                let music = insert_item(connection, "music", "Cancion", snapshot, r#"["description"]"#);
                let video = insert_item(connection, "video", "Personal", snapshot, r#"["title"]"#);
                connection
                    .execute("UPDATE media_items SET description = 'Del audio', favorite = 1 WHERE id = ?1", [music])
                    .unwrap();
                connection
                    .execute("UPDATE media_items SET description = 'Notas', favorite = 0 WHERE id = ?1", [video])
                    .unwrap();
                for (item, path) in [(music, "embedded/music.jpg"), (video, "embedded/video.jpg")] {
                    connection
                        .execute(
                            "INSERT INTO item_files (media_item_id, stored_file_id, role, created_at)
                             VALUES (?1, ?2, 'primary', ?3)",
                            params![item, file, WHEN],
                        )
                        .unwrap();
                    connection
                        .execute(
                            "INSERT INTO media_images (
                                media_item_id, source, relative_path, selected, created_at, updated_at
                             ) VALUES (?1, 'embedded', ?2, 1, ?3, ?3)",
                            params![item, path, WHEN],
                        )
                        .unwrap();
                }
                Ok((music, video))
            })
            .unwrap();

        let mut change = request(video, "video", "Personal");
        change.base_title = "Personal".into();
        change.description = format!("  {text}  ");
        let ItemUpdateResult::Saved { detail } = update_item(&db, &change).unwrap() else {
            panic!("tendría que guardar la descripción");
        };
        assert_eq!(detail.description, text);
        assert_eq!(detail.imported.description.as_deref(), Some("Notas"));
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            text
        );
        assert_eq!(
            column(
                &db,
                video,
                "SELECT imported_snapshot FROM media_items WHERE id = ?1"
            ),
            snapshot
        );
        assert_eq!(
            column(
                &db,
                music,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            "Del audio"
        );
        assert_eq!(
            column(&db, music, "SELECT title FROM media_items WHERE id = ?1"),
            "Cancion"
        );
        assert_eq!(
            column(
                &db,
                music,
                "SELECT CAST(favorite AS TEXT) FROM media_items WHERE id = ?1"
            ),
            "1"
        );
        assert_eq!(
            column(
                &db,
                music,
                "SELECT user_edited_fields FROM media_items WHERE id = ?1"
            ),
            r#"["description"]"#
        );
        let images: Vec<(i64, String)> = db
            .with_connection(|connection| {
                let mut statement = connection.prepare(
                    "SELECT media_item_id, relative_path FROM media_images ORDER BY media_item_id",
                )?;
                let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                rows.collect::<Result<Vec<_>, _>>()
            })
            .unwrap();
        assert_eq!(
            images,
            vec![
                (music, "embedded/music.jpg".into()),
                (video, "embedded/video.jpg".into())
            ]
        );
        let protected = names(&column(
            &db,
            video,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(protected.contains("description"));
        assert!(protected.contains("title"));
        assert_eq!(fs::read(&media).unwrap(), b"same-bytes");
        assert_eq!(fs::metadata(&media).unwrap().modified().unwrap(), modified);

        let edited = column(
            &db,
            video,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        );
        let current = CardDraft {
            title: "Cancion".into(),
            artist: "Artista".into(),
            album: "Disco".into(),
            genre: "Rock".into(),
            year: Some(1999),
            description: text.into(),
            duration_ms: Some(1000),
            snapshot: snapshot.into(),
            cover: None,
            tags_read: true,
        };
        let incoming = CardDraft {
            description: "Del archivo".into(),
            snapshot: snapshot.into(),
            ..current.clone()
        };
        let merged = tags::apply_protected(&current, &edited, &incoming);
        assert_eq!(merged.description, text);

        let mut empty = request(video, "video", "Personal");
        empty.base_title = "Personal".into();
        empty.base_description = text.into();
        empty.description = "   ".into();
        update_item(&db, &empty).unwrap();
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            ""
        );
        assert!(
            names(&column(
                &db,
                video,
                "SELECT user_edited_fields FROM media_items WHERE id = ?1"
            ))
            .contains("description")
        );

        let mut restore = request(video, "video", "Personal");
        restore.base_title = "Personal".into();
        restore.base_description = String::new();
        restore.description = "Notas".into();
        update_item(&db, &restore).unwrap();
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            "Notas"
        );
        let after = names(&column(
            &db,
            video,
            "SELECT user_edited_fields FROM media_items WHERE id = ?1",
        ));
        assert!(!after.contains("description"));
        assert!(after.contains("title"));

        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET description = 'Ajena' WHERE id = ?1",
                [video],
            )?;
            Ok(())
        })
        .unwrap();
        let mut raced = request(video, "video", "Personal");
        raced.base_title = "Personal".into();
        raced.base_description = "Notas".into();
        raced.description = "No llega".into();
        let ItemUpdateResult::Conflict { detail } = update_item(&db, &raced).unwrap() else {
            panic!("una descripción más nueva es un conflicto");
        };
        assert_eq!(detail.description, "Ajena");
        assert_eq!(
            column(&db, video, "SELECT title FROM media_items WHERE id = ?1"),
            "Personal"
        );
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            "Ajena"
        );

        db.with_connection(|connection| {
            connection.execute(
                "UPDATE media_items SET description = 'Notas', favorite = 1 WHERE id = ?1",
                [video],
            )?;
            Ok(())
        })
        .unwrap();
        let mut with_favorite = request(video, "video", "Personal");
        with_favorite.base_title = "Personal".into();
        with_favorite.description = "Con favorito".into();
        let ItemUpdateResult::Saved { detail } = update_item(&db, &with_favorite).unwrap() else {
            panic!("el favorito no es un conflicto");
        };
        assert!(detail.favorite);
        assert_eq!(detail.description, "Con favorito");

        let long = "á".repeat(DESCRIPTION_LIMIT);
        let mut accepted = request(video, "video", "Personal");
        accepted.base_title = "Personal".into();
        accepted.base_description = "Con favorito".into();
        accepted.description = long.clone();
        update_item(&db, &accepted).unwrap();
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            )
            .chars()
            .count(),
            DESCRIPTION_LIMIT
        );

        let mut rejected = request(video, "video", "Personal");
        rejected.base_title = "Personal".into();
        rejected.base_description = long;
        rejected.description = "á".repeat(DESCRIPTION_LIMIT + 1);
        let error = update_item(&db, &rejected).unwrap_err();
        assert_eq!(error, "La descripción es demasiado larga.");
        assert_eq!(
            column(
                &db,
                video,
                "SELECT description FROM media_items WHERE id = ?1"
            )
            .chars()
            .count(),
            DESCRIPTION_LIMIT
        );
        assert_eq!(
            column(
                &db,
                music,
                "SELECT description FROM media_items WHERE id = ?1"
            ),
            "Del audio"
        );
        assert_eq!(fs::read(&media).unwrap(), b"same-bytes");
        assert_eq!(fs::metadata(&media).unwrap().modified().unwrap(), modified);
    }
}
