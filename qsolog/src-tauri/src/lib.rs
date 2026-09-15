mod adi;
mod config;
mod db;
mod model;

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::State;

use model::{Config, Qso, SatQso};

struct AppState {
    db: db::Db,
}

const SATELLITE_TYPE: &str = "satellite";

#[tauri::command]
fn get_config() -> Config {
    config::load_config()
}

#[tauri::command]
fn save_config(info: Config) -> Result<(), String> {
    config::save_config(&info)
}

#[tauri::command]
fn list_qsos(state: State<'_, AppState>, qso_type: String) -> Result<Vec<Qso>, String> {
    db::list(&state.db, &qso_type)
}

#[tauri::command]
fn insert_qso(state: State<'_, AppState>, qso_type: String, qso: Qso) -> Result<i64, String> {
    db::insert(&state.db, &qso_type, &qso)
}

#[tauri::command]
fn check_duplicate(
    state: State<'_, AppState>,
    qso_type: String,
    qso: Qso,
) -> Result<Vec<Qso>, String> {
    db::check_duplicate(&state.db, &qso_type, &qso)
}

#[tauri::command]
fn build_adi(qso: Qso) -> String {
    adi::record(&qso)
}

#[tauri::command]
fn delete_qso(state: State<'_, AppState>, qso_type: String, id: i64) -> Result<(), String> {
    db::delete(&state.db, &qso_type, id)
}

#[tauri::command]
fn update_qso(state: State<'_, AppState>, qso_type: String, qso: Qso) -> Result<(), String> {
    db::update(&state.db, &qso_type, &qso)
}

#[tauri::command]
fn list_sat_qsos(state: State<'_, AppState>) -> Result<Vec<SatQso>, String> {
    db::list_sat(&state.db, SATELLITE_TYPE)
}

#[tauri::command]
fn insert_sat_qso(state: State<'_, AppState>, qso: SatQso) -> Result<i64, String> {
    db::insert_sat(&state.db, SATELLITE_TYPE, &qso)
}

#[tauri::command]
fn update_sat_qso(state: State<'_, AppState>, qso: SatQso) -> Result<(), String> {
    db::update_sat(&state.db, SATELLITE_TYPE, &qso)
}

#[tauri::command]
fn delete_sat_qso(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    db::delete_sat(&state.db, SATELLITE_TYPE, id)
}

#[tauri::command]
fn build_sat_adi(qso: SatQso) -> String {
    adi::sat_record(&qso)
}

#[tauri::command]
async fn export_adi(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    qso_type: Option<String>,
) -> Result<Option<String>, String> {
    let label = qso_type.as_deref().unwrap_or("all").to_string();

    let mut general: Vec<Qso> = Vec::new();
    let mut sat: Vec<SatQso> = Vec::new();
    match qso_type {
        Some(t) => {
            if t == SATELLITE_TYPE {
                sat.extend(db::list_sat(&state.db, &t)?);
            } else {
                general.extend(db::list(&state.db, &t)?);
            }
        }
        None => {
            for t in db::list_types(&state.db)? {
                if t == SATELLITE_TYPE {
                    sat.extend(db::list_sat(&state.db, &t)?);
                } else {
                    general.extend(db::list(&state.db, &t)?);
                }
            }
        }
    }

    let mut content = adi::header();
    for q in &general {
        content.push_str(&adi::record(q));
        content.push_str("<EOR>\n");
    }
    for q in &sat {
        content.push_str(&adi::sat_record(q));
        content.push_str("<EOR>\n");
    }

    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_file_name(format!("qsolog_{}.adi", label))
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

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            list_qsos,
            insert_qso,
            check_duplicate,
            build_adi,
            delete_qso,
            update_qso,
            list_sat_qsos,
            insert_sat_qso,
            update_sat_qso,
            delete_sat_qso,
            build_sat_adi,
            export_adi
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
