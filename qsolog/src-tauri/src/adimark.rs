use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;

pub const ANNOTATION_KEY: &str = "paper_qsl";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub fields: HashMap<String, String>,
    pub paper_qsl: String,
}

pub struct AdimarkState {
    pub entries: Mutex<Vec<Entry>>,
    pub manifest_path: PathBuf,
}

// ---------------------------------------------------------------------------
// ADI parsing (read-only import)
// ---------------------------------------------------------------------------

pub fn parse_adi_str(content: &str) -> Vec<HashMap<String, String>> {
    let body = match content.to_ascii_uppercase().find("<EOH>") {
        Some(i) => &content[i + 5..],
        None => content,
    };

    let mut records = Vec::new();
    let mut rest = body;
    while let Some(eor) = rest.to_ascii_uppercase().find("<EOR>") {
        let record = &rest[..eor];
        if !record.trim().is_empty() {
            records.push(parse_fields(record));
        }
        rest = &rest[eor + 5..];
    }
    if !rest.trim().is_empty() {
        records.push(parse_fields(rest));
    }
    records
}

fn parse_fields(record: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    let bytes = record.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < bytes.len() && bytes[j] != b'>' {
            j += 1;
        }
        if j >= bytes.len() {
            break;
        }
        let header = &record[i + 1..j];
        let parts: Vec<&str> = header.splitn(3, ':').collect();
        if parts.len() >= 2 {
            let tag = parts[0].to_ascii_uppercase();
            if let Ok(len) = parts[1].parse::<usize>() {
                let start = j + 1;
                let end = start + len;
                if end <= bytes.len() {
                    let value = record[start..end].to_string();
                    fields.insert(tag, value);
                    i = end;
                    continue;
                }
            }
        }
        i = j + 1;
    }
    fields
}

// ---------------------------------------------------------------------------
// Manifest (JSONL)
// ---------------------------------------------------------------------------

fn manifest_path(adi_path: &Path) -> PathBuf {
    adi_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(".adimark.manifest")
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct ManifestLine {
    #[serde(default)]
    adi: HashMap<String, String>,
    #[serde(default)]
    mark: HashMap<String, String>,
}

fn load_manifest(path: &Path) -> Result<Vec<ManifestLine>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let m: ManifestLine = serde_json::from_str(line).map_err(|e| e.to_string())?;
        lines.push(m);
    }
    Ok(lines)
}

fn save_manifest(path: &Path, lines: &[ManifestLine]) -> Result<(), String> {
    let mut content = String::new();
    for line in lines {
        content.push_str(&serde_json::to_string(line).map_err(|e| e.to_string())?);
        content.push('\n');
    }
    std::fs::write(path, content).map_err(|e| e.to_string())
}

/// A manifest line matches an ADI entry when call, date, time, mode and band
/// are identical; other ADIF fields are ignored. CALL/MODE/BAND are compared
/// case-insensitively.
const MATCH_KEYS: [&str; 5] = ["CALL", "QSO_DATE", "TIME_ON", "MODE", "BAND"];

fn matches(adi: &HashMap<String, String>, line: &ManifestLine) -> bool {
    MATCH_KEYS.iter().all(|k| match (adi.get(*k), line.adi.get(*k)) {
        (Some(a), Some(b)) => {
            if *k == "QSO_DATE" || *k == "TIME_ON" {
                a == b
            } else {
                a.eq_ignore_ascii_case(b)
            }
        }
        (None, None) => true,
        _ => false,
    })
}

// ---------------------------------------------------------------------------
// CLI file selection
// ---------------------------------------------------------------------------

fn select_adi_file(arg: Option<String>) -> Result<PathBuf, String> {
    if let Some(a) = arg {
        let p = PathBuf::from(&a);
        if p.is_file() {
            return Ok(p);
        }
        return Err(format!("ADI file not found: {}", a));
    }

    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut adi_files = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&cwd) {
        for entry in rd.flatten() {
            let p = entry.path();
            let is_adi = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("adi"))
                .unwrap_or(false);
            if is_adi {
                adi_files.push(p);
            }
        }
    }

    match adi_files.len() {
        0 => Err("No .adi file found in the current directory".to_string()),
        1 => Ok(adi_files.remove(0)),
        _ => Err(
            "Multiple .adi files found in the current directory; specify one: qsolog --adimark <file.adi>"
                .to_string(),
        ),
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn adimark_load(state: State<'_, AdimarkState>) -> Vec<Entry> {
    state.entries.lock().unwrap().clone()
}

#[tauri::command]
pub fn adimark_set_paper_qsl(
    state: State<'_, AdimarkState>,
    index: usize,
    value: String,
) -> Result<(), String> {
    let mut entries = state.entries.lock().unwrap();
    if index >= entries.len() {
        return Err("invalid entry index".to_string());
    }
    entries[index].paper_qsl = value.clone();

    let mut lines = load_manifest(&state.manifest_path)?;
    let fields = &entries[index].fields;
    let mut found = false;
    for m in &mut lines {
        if matches(fields, m) {
            m.mark.insert(ANNOTATION_KEY.to_string(), value.clone());
            found = true;
            break;
        }
    }
    if !found {
        let mut mark = HashMap::new();
        mark.insert(ANNOTATION_KEY.to_string(), value);
        lines.push(ManifestLine {
            adi: fields.clone(),
            mark,
        });
    }
    save_manifest(&state.manifest_path, &lines)
}

#[tauri::command]
pub fn adimark_save_calls(calls: Vec<String>) -> Result<String, String> {
    let home = std::env::var("HOME").map_err(|e| e.to_string())?;
    let mut content = String::new();
    for c in &calls {
        content.push_str(c);
        content.push('\n');
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = std::path::Path::new(&home).join(format!("qsolog_calls_{}.txt", ts));
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn run(file_arg: Option<String>) {
    let adi_path = match select_adi_file(file_arg) {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    let content = match std::fs::read_to_string(&adi_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to read ADI: {}", e);
            std::process::exit(1);
        }
    };

    let manifest_path = manifest_path(&adi_path);
    let manifest_lines = load_manifest(&manifest_path).unwrap_or_default();

    let mut entries = Vec::new();
    for fields in parse_adi_str(&content) {
        let mut paper_qsl = String::new();
        for m in &manifest_lines {
            if matches(&fields, m) {
                paper_qsl = m.mark.get(ANNOTATION_KEY).cloned().unwrap_or_default();
                break;
            }
        }
        entries.push(Entry { fields, paper_qsl });
    }

    // Newest first: sort by QSO_DATE then TIME_ON, descending (both are
    // fixed-width strings, so lexicographic order is chronological order).
    entries.sort_by(|a, b| {
        let a_date = a.fields.get("QSO_DATE").map(String::as_str).unwrap_or("");
        let b_date = b.fields.get("QSO_DATE").map(String::as_str).unwrap_or("");
        b_date.cmp(a_date).then_with(|| {
            let a_time = a.fields.get("TIME_ON").map(String::as_str).unwrap_or("");
            let b_time = b.fields.get("TIME_ON").map(String::as_str).unwrap_or("");
            b_time.cmp(a_time)
        })
    });

    let state = AdimarkState {
        entries: Mutex::new(entries),
        manifest_path,
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            crate::get_mode,
            crate::open_url,
            adimark_load,
            adimark_set_paper_qsl,
            adimark_save_calls
        ])
        .run(tauri::generate_context!())
        .expect("error while running adimark");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_adi_basic() {
        let content = "Generated\n<EOH>\n\
            <CALL:4>W1AW<QSO_DATE:8>20260908<TIME_ON:4>1930<EOR>\n\
            <CALL:4>K1ZZ<QSO_DATE:8>20260908<TIME_ON:4>1940<EOR>\n";
        let records = parse_adi_str(content);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].get("CALL").map(String::as_str), Some("W1AW"));
        assert_eq!(records[0].get("QSO_DATE").map(String::as_str), Some("20260908"));
        assert_eq!(records[1].get("CALL").map(String::as_str), Some("K1ZZ"));
    }

    #[test]
    fn matches_on_five_keys() {
        let mk = |call: &str, date: &str, time: &str, mode: &str, band: &str| {
            let mut m = HashMap::new();
            m.insert("CALL".to_string(), call.to_string());
            m.insert("QSO_DATE".to_string(), date.to_string());
            m.insert("TIME_ON".to_string(), time.to_string());
            m.insert("MODE".to_string(), mode.to_string());
            m.insert("BAND".to_string(), band.to_string());
            m
        };

        let adi = mk("W1AW", "20261003", "095456", "CW", "40m");
        let line = ManifestLine {
            adi: mk("w1aw", "20261003", "095456", "cw", "40m"), // case-insensitive
            mark: HashMap::new(),
        };
        assert!(matches(&adi, &line));

        // extra ADIF fields do not break the match
        let mut adi2 = adi.clone();
        adi2.insert("RST_SENT".to_string(), "599".to_string());
        assert!(matches(&adi2, &line));

        // different MODE -> no match
        let line2 = ManifestLine {
            adi: mk("W1AW", "20261003", "095456", "SSB", "40m"),
            mark: HashMap::new(),
        };
        assert!(!matches(&adi, &line2));

        // missing key on one side -> no match
        let mut line3 = line.clone();
        line3.adi.remove("BAND");
        assert!(!matches(&adi, &line3));
    }
}
