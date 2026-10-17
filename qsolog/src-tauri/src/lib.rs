mod adi;
mod config;
mod db;
mod model;
mod profiles;

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::State;

use model::{Config, Qso};

struct AppState {
    db: db::Db,
}

const QSO_TYPE: &str = "general";

#[tauri::command]
fn list_profiles() -> Result<Vec<profiles::StationProfile>, String> {
    profiles::list_profiles()
}

#[tauri::command]
fn save_profile(profile: profiles::StationProfile) -> Result<(), String> {
    profiles::save_profile(&profile)
}

#[tauri::command]
fn delete_profile(id: String) -> Result<(), String> {
    profiles::delete_profile(&id)
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_config() -> Config {
    config::load_config()
}

#[tauri::command]
fn save_config(info: Config) -> Result<(), String> {
    config::save_config(&info)
}

#[tauri::command]
fn list_qsos(state: State<'_, AppState>) -> Result<Vec<Qso>, String> {
    db::list(&state.db, QSO_TYPE)
}

#[tauri::command]
fn insert_qso(state: State<'_, AppState>, qso: Qso) -> Result<i64, String> {
    db::insert(&state.db, QSO_TYPE, &qso)
}

#[tauri::command]
fn check_duplicate(state: State<'_, AppState>, qso: Qso) -> Result<Vec<Qso>, String> {
    db::check_duplicate(&state.db, QSO_TYPE, &qso)
}

#[tauri::command]
fn build_adi(qso: Qso) -> String {
    adi::record(&qso)
}

#[tauri::command]
fn delete_qso(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    db::delete(&state.db, QSO_TYPE, id)
}

#[tauri::command]
fn update_qso(state: State<'_, AppState>, qso: Qso) -> Result<(), String> {
    db::update(&state.db, QSO_TYPE, &qso)
}

#[tauri::command]
async fn export_adi(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let all = db::list(&state.db, QSO_TYPE)?;
    let content = adi::export(&all);

    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_file_name("qsolog.adi".to_string())
        .add_filter("ADIF", &["adi", "adif"])
        .blocking_save_file();

    match picked {
        Some(p) => {
            let path = p.into_path().map_err(|e| e.to_string())?;
            std::fs::write(&path, content).map_err(|e| e.to_string())?;
            Ok(Some(path.to_string_lossy().into_owned()))
        }
        None => Ok(None),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_path = config::db_path();
    if let Some(parent) = db_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(&db_path).expect("failed to open QSO database");
    let state = AppState {
        db: Mutex::new(conn),
    };

    std::env::set_var("GDK_BACKEND", "wayland");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            list_profiles,
            save_profile,
            delete_profile,
            get_config,
            save_config,
            open_url,
            list_qsos,
            insert_qso,
            check_duplicate,
            build_adi,
            delete_qso,
            update_qso,
            export_adi
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
