use serde::Deserialize;
use std::io::Write;
use std::path::PathBuf;
use std::time::SystemTime;
use tauri_plugin_dialog::DialogExt;

#[derive(Deserialize)]
struct FileData {
    name: String,
    data: Vec<u8>,
}

/// Get current time as zip::DateTime
fn now_zip_datetime() -> zip::DateTime {
    let now = time::OffsetDateTime::now_utc();
    zip::DateTime::from_date_and_time(
        now.year() as u16,
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
    )
    .unwrap_or_default()
}

/// Get the default Downloads directory path
#[tauri::command]
fn get_downloads_dir() -> Result<String, String> {
    dirs::download_dir()
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| "无法获取下载目录".to_string())
}

/// Open a directory in Finder
#[tauri::command]
fn open_directory(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err("目录不存在".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Save a single file directly to the specified directory
#[tauri::command]
async fn save_file_to_dir(dir: String, name: String, data: Vec<u8>) -> Result<String, String> {
    let dir_path = PathBuf::from(&dir);
    if !dir_path.exists() {
        std::fs::create_dir_all(&dir_path).map_err(|e| e.to_string())?;
    }
    let file_path = dir_path.join(&name);
    let mut f = std::fs::File::create(&file_path).map_err(|e| e.to_string())?;
    f.write_all(&data).map_err(|e| e.to_string())?;
    // Ensure file has current timestamp
    let now = filetime::FileTime::from_system_time(SystemTime::now());
    filetime::set_file_mtime(&file_path, now).ok();
    Ok(file_path.to_string_lossy().to_string())
}

/// Save multiple files as ZIP directly to the specified directory
#[tauri::command]
async fn save_zip_to_dir(
    dir: String,
    files: Vec<FileData>,
    zip_name: String,
) -> Result<String, String> {
    let dir_path = PathBuf::from(&dir);
    if !dir_path.exists() {
        std::fs::create_dir_all(&dir_path).map_err(|e| e.to_string())?;
    }

    let file_path = dir_path.join(&zip_name);
    let out_file = std::fs::File::create(&file_path).map_err(|e| e.to_string())?;
    let mut zip_writer = zip::ZipWriter::new(out_file);

    let dt = now_zip_datetime();
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .last_modified_time(dt);

    for file in &files {
        zip_writer
            .start_file(&file.name, options)
            .map_err(|e| e.to_string())?;
        zip_writer.write_all(&file.data).map_err(|e| e.to_string())?;
    }
    zip_writer.finish().map_err(|e| e.to_string())?;

    // Ensure ZIP file has current timestamp
    let now = filetime::FileTime::from_system_time(SystemTime::now());
    filetime::set_file_mtime(&file_path, now).ok();

    Ok(file_path.to_string_lossy().to_string())
}

/// Pick a directory via native dialog
#[tauri::command]
async fn pick_directory(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |path| {
        let result = path.and_then(|p| p.as_path().map(|pp| pp.to_string_lossy().to_string()));
        let _ = tx.send(result);
    });
    rx.recv()
        .map_err(|e: std::sync::mpsc::RecvError| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_downloads_dir,
            open_directory,
            save_file_to_dir,
            save_zip_to_dir,
            pick_directory
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
