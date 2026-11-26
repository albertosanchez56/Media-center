//! Protocolo `cover`. Solo lee una imagen registrada dentro de la carpeta de imágenes.
//!
//! La ruta se comprueba después de decodificarla. Un enlace, un punto de unión
//! o un archivo de otra carpeta interna no se abre.

use std::path::Path;

use rusqlite::OptionalExtension;

use crate::db::Database;
use crate::import::win;
use crate::storage::is_reparse_point;

pub enum OpenedCover {
    MethodNotAllowed,
    NotFound,
    Ready {
        content_type: &'static str,
        bytes: Vec<u8>,
    },
}

pub fn open_cover(db: &Database, images: &Path, method: &str, raw_path: &str) -> OpenedCover {
    if method != "GET" {
        return OpenedCover::MethodNotAllowed;
    }
    let Some(relative) = relative_from_url(raw_path) else {
        return OpenedCover::NotFound;
    };
    let Some(content_type) = content_type_of(&relative) else {
        return OpenedCover::NotFound;
    };
    if !registered(db, &relative) {
        return OpenedCover::NotFound;
    }
    let Some(bytes) = read_registered_file(images, &relative) else {
        return OpenedCover::NotFound;
    };
    OpenedCover::Ready {
        content_type,
        bytes,
    }
}

pub fn respond(
    app: &tauri::AppHandle,
    method: &str,
    raw_path: &str,
) -> tauri::http::Response<Vec<u8>> {
    use tauri::Manager;
    let Some(database) = app.try_state::<Database>() else {
        return response(404, "text/plain", Vec::new());
    };
    let Ok(local) = app.path().app_local_data_dir() else {
        return response(404, "text/plain", Vec::new());
    };
    let images = crate::storage::InternalPaths::from_app_local_data(local).images;
    match open_cover(database.inner(), &images, method, raw_path) {
        OpenedCover::MethodNotAllowed => response(405, "text/plain", Vec::new()),
        OpenedCover::NotFound => response(404, "text/plain", Vec::new()),
        OpenedCover::Ready {
            content_type,
            bytes,
        } => response(200, content_type, bytes),
    }
}

fn response(status: u16, content_type: &str, body: Vec<u8>) -> tauri::http::Response<Vec<u8>> {
    let mut builder = tauri::http::Response::builder()
        .status(status)
        .header(tauri::http::header::CONTENT_TYPE, content_type)
        .header(tauri::http::header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    if status == 200 {
        builder = builder.header(tauri::http::header::CACHE_CONTROL, "private, max-age=3600");
    }
    builder
        .body(body)
        .expect("la respuesta de la portada es válida")
}

fn relative_from_url(raw_path: &str) -> Option<String> {
    let decoded = percent_decode(raw_path)?;
    let without_prefix = decoded.strip_prefix('/')?;
    if without_prefix.is_empty()
        || without_prefix.starts_with(['/', '\\'])
        || without_prefix.contains(['\\', ':', '\0', '%'])
    {
        return None;
    }
    let mut relative = String::new();
    for segment in without_prefix.split('/') {
        if !valid_segment(segment) {
            return None;
        }
        if !relative.is_empty() {
            relative.push('/');
        }
        relative.push_str(segment);
    }
    Some(relative)
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok()?;
            let value = u8::from_str_radix(hex, 16).ok()?;
            if value == 0 {
                return None;
            }
            decoded.push(value);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    let text = String::from_utf8(decoded).ok()?;
    if text.contains('%') { None } else { Some(text) }
}

fn valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
}

fn content_type_of(relative: &str) -> Option<&'static str> {
    let extension = relative.rsplit('.').next()?;
    if extension.eq_ignore_ascii_case("jpg") || extension.eq_ignore_ascii_case("jpeg") {
        Some("image/jpeg")
    } else if extension.eq_ignore_ascii_case("png") {
        Some("image/png")
    } else if extension.eq_ignore_ascii_case("gif") {
        Some("image/gif")
    } else if extension.eq_ignore_ascii_case("bmp") {
        Some("image/bmp")
    } else if extension.eq_ignore_ascii_case("tif") || extension.eq_ignore_ascii_case("tiff") {
        Some("image/tiff")
    } else {
        None
    }
}

fn registered(db: &Database, relative: &str) -> bool {
    db.with_connection(|connection| {
        connection
            .query_row(
                "SELECT 1 FROM media_images WHERE relative_path = ?1 LIMIT 1",
                [relative],
                |row| row.get::<_, i64>(0),
            )
            .optional()
    })
    .ok()
    .flatten()
    .is_some()
}

fn read_registered_file(images: &Path, relative: &str) -> Option<Vec<u8>> {
    if is_reparse_point(images) {
        return None;
    }
    let mut full = images.to_path_buf();
    for segment in relative.split('/') {
        full.push(segment);
        if is_reparse_point(&full) {
            return None;
        }
    }
    match win::is_inside(images, &full) {
        Ok(true) => read_regular_file(&full),
        _ => None,
    }
}

fn read_regular_file(path: &Path) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_BASIC_INFO, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ, FILE_SHARE_READ,
        FileBasicInfo, GetFileInformationByHandleEx, OPEN_EXISTING, ReadFile,
    };
    use windows::core::PCWSTR;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_READ,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )
    }
    .ok()?;
    let mut info = FILE_BASIC_INFO::default();
    let info_ok = unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            &mut info as *mut FILE_BASIC_INFO as *mut _,
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
    };
    let attributes = info.FileAttributes;
    let rejected = info_ok.is_err()
        || (attributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0
        || (attributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
    if rejected {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return None;
    }
    let mut data = Vec::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let mut read = 0u32;
        let result = unsafe { ReadFile(handle, Some(&mut buffer), Some(&mut read), None) };
        if result.is_err() {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return None;
        }
        if read == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..read as usize]);
    }
    unsafe {
        let _ = CloseHandle(handle);
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::initialize;
    use rusqlite::params;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    const WHEN: &str = "2026-11-26T00:00:00Z";

    struct Scratch {
        path: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "mc-f41-cover-{}-{}",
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

    fn junction(link: &Path, target: &Path) {
        let status = Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(link)
            .arg(target)
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J");
    }

    fn register(db: &Database, relative: &str) {
        db.with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO media_items (
                        library, title, artist, album, genre, description, favorite,
                        imported_snapshot, user_edited_fields, created_at, updated_at
                     ) VALUES ('music', 'Cancion', '', '', '', '', 0, '{}', '{}', ?1, ?1)",
                    [WHEN],
                )
                .unwrap();
            let item = connection.last_insert_rowid();
            connection
                .execute(
                    "INSERT INTO media_images (
                        media_item_id, source, relative_path, selected, created_at, updated_at
                     ) VALUES (?1, 'embedded', ?2, 1, ?3, ?3)",
                    params![item, relative, WHEN],
                )
                .unwrap();
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn encoded_missing_and_unauthorized_paths_are_rejected() {
        let scratch = Scratch::new();
        let images = scratch.child("images");
        fs::create_dir_all(images.join("embedded")).unwrap();
        fs::write(images.join("embedded").join("ok.jpg"), b"PORTADA").unwrap();
        fs::write(images.join("loose.jpg"), b"SUELTA").unwrap();
        fs::write(images.join("embedded").join("nota.txt"), b"TEXTO").unwrap();
        fs::write(scratch.child("secret.txt"), b"SECRETO").unwrap();
        let outside = scratch.child("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.jpg"), b"FUERA").unwrap();
        let link = images.join("link");
        junction(&link, &outside);

        let real_images = scratch.child("real-images");
        fs::create_dir_all(real_images.join("embedded")).unwrap();
        fs::write(real_images.join("embedded").join("ok.jpg"), b"ENLACE").unwrap();
        let linked_root = scratch.child("images-link");
        junction(&linked_root, &real_images);

        let db = initialize(&scratch.child("library.db")).unwrap();
        register(&db, "embedded/ok.jpg");
        register(&db, "embedded/missing.jpg");
        register(&db, "link/secret.jpg");
        register(&db, "embedded/nota.txt");
        register(&db, "embedded/ok.tiff");
        fs::write(images.join("embedded").join("ok.tiff"), b"TIFF").unwrap();

        match open_cover(&db, &images, "GET", "/embedded/ok.jpg") {
            OpenedCover::Ready {
                content_type,
                bytes,
            } => {
                assert_eq!(content_type, "image/jpeg");
                assert_eq!(bytes, b"PORTADA");
            }
            _ => panic!("la portada registrada tiene que leerse"),
        }
        match open_cover(&db, &images, "GET", "/embedded/o%6b.jpg") {
            OpenedCover::Ready { bytes, .. } => assert_eq!(bytes, b"PORTADA"),
            _ => panic!("una ruta codificada válida tiene que resolverse después de decodificar"),
        }
        match open_cover(&db, &images, "GET", "/embedded/ok.tiff") {
            OpenedCover::Ready {
                content_type,
                bytes,
            } => {
                assert_eq!(content_type, "image/tiff");
                assert_eq!(bytes, b"TIFF");
            }
            _ => panic!("un TIFF registrado se entrega; la interfaz decide si puede mostrarlo"),
        }

        for raw in [
            "/%2e%2e/secret.txt",
            "/%2e%2e%2fsecret.txt",
            "/%252e%252e%252fsecret.txt",
            "/..\\secret.txt",
            "/C:/Windows/notepad.exe",
            "/embedded/%2e%2e/secret.txt",
            "/link/secret.jpg",
            "/embedded/missing.jpg",
            "/loose.jpg",
            "/embedded/nota.txt",
            "/embedded/loose.jpg",
        ] {
            assert!(
                matches!(open_cover(&db, &images, "GET", raw), OpenedCover::NotFound),
                "{raw}"
            );
        }
        assert!(matches!(
            open_cover(&db, &images, "POST", "/embedded/ok.jpg"),
            OpenedCover::MethodNotAllowed
        ));
        assert!(matches!(
            open_cover(&db, &linked_root, "GET", "/embedded/ok.jpg"),
            OpenedCover::NotFound
        ));

        fs::remove_dir(&link).unwrap();
        fs::remove_dir(&linked_root).unwrap();
    }
}
