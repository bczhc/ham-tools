use std::sync::Mutex;

use rusqlite::{params, Connection};

use crate::model::{Qso, SatQso};

pub type Db = Mutex<Connection>;

const COLUMNS: &str = "call, date, time, rst_sent, rst_rcvd, mode, freq, freq_rx, grid, \
     comment, note, qth, rig, ant, pwr, my_qth, my_rig, my_ant, my_pwr, my_grid, band, band_rx";

fn table_columns(conn: &Connection, t: &str) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", table_name(t)))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?;
    let mut cols = Vec::new();
    for r in rows {
        cols.push(r.map_err(|e| e.to_string())?);
    }
    Ok(cols)
}

fn validate_type(t: &str) -> Result<(), String> {
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("invalid QSO type name".to_string());
    }
    Ok(())
}

fn table_name(t: &str) -> String {
    format!("\"{}\"", t)
}

fn ensure_table(conn: &Connection, t: &str) -> Result<(), String> {
    let sql = format!(
        "CREATE TABLE IF NOT EXISTS {} (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            call TEXT NOT NULL,
            date TEXT NOT NULL,
            time TEXT NOT NULL,
            rst_sent TEXT NOT NULL DEFAULT '',
            rst_rcvd TEXT NOT NULL DEFAULT '',
            mode TEXT NOT NULL DEFAULT '',
            freq TEXT NOT NULL DEFAULT '',
            freq_rx TEXT NOT NULL DEFAULT '',
            grid TEXT NOT NULL DEFAULT '',
            comment TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            qth TEXT NOT NULL DEFAULT '',
            rig TEXT NOT NULL DEFAULT '',
            ant TEXT NOT NULL DEFAULT '',
            pwr TEXT NOT NULL DEFAULT '',
            my_qth TEXT NOT NULL DEFAULT '',
            my_rig TEXT NOT NULL DEFAULT '',
            my_ant TEXT NOT NULL DEFAULT '',
            my_pwr TEXT NOT NULL DEFAULT '',
            my_grid TEXT NOT NULL DEFAULT '',
            band TEXT NOT NULL DEFAULT '',
            band_rx TEXT NOT NULL DEFAULT ''
        )",
        table_name(t)
    );
    conn.execute(&sql, params![]).map_err(|e| e.to_string())?;

    // Migrate older tables that lack newly added columns.
    let cols = table_columns(conn, t)?;
    for (col, decl) in [
        ("my_grid", "my_grid TEXT NOT NULL DEFAULT ''"),
        ("band", "band TEXT NOT NULL DEFAULT ''"),
        ("band_rx", "band_rx TEXT NOT NULL DEFAULT ''"),
    ] {
        if !cols.iter().any(|c| c == col) {
            conn.execute(
                &format!("ALTER TABLE {} ADD COLUMN {}", table_name(t), decl),
                params![],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn row_to_qso(row: &rusqlite::Row<'_>) -> rusqlite::Result<Qso> {
    Ok(Qso {
        id: Some(row.get(0)?),
        call: row.get(1)?,
        date: row.get(2)?,
        time: row.get(3)?,
        rst_sent: row.get(4)?,
        rst_rcvd: row.get(5)?,
        mode: row.get(6)?,
        freq: row.get(7)?,
        freq_rx: row.get(8)?,
        grid: row.get(9)?,
        comment: row.get(10)?,
        note: row.get(11)?,
        qth: row.get(12)?,
        rig: row.get(13)?,
        ant: row.get(14)?,
        pwr: row.get(15)?,
        my_qth: row.get(16)?,
        my_rig: row.get(17)?,
        my_ant: row.get(18)?,
        my_pwr: row.get(19)?,
        my_grid: row.get(20)?,
        band: row.get(21)?,
        band_rx: row.get(22)?,
    })
}

pub fn insert(db: &Db, t: &str, q: &Qso) -> Result<i64, String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_table(&conn, t)?;
    let sql = format!(
        "INSERT INTO {} ({}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22)",
        table_name(t),
        COLUMNS
    );
    conn.execute(
        &sql,
        params![
            q.call,
            q.date,
            q.time,
            q.rst_sent,
            q.rst_rcvd,
            q.mode,
            q.freq,
            q.freq_rx,
            q.grid,
            q.comment,
            q.note,
            q.qth,
            q.rig,
            q.ant,
            q.pwr,
            q.my_qth,
            q.my_rig,
            q.my_ant,
            q.my_pwr,
            q.my_grid,
            q.band,
            q.band_rx
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

pub fn list(db: &Db, t: &str) -> Result<Vec<Qso>, String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_table(&conn, t)?;
    let sql = format!(
        "SELECT id, {} FROM {} ORDER BY date DESC, time DESC, id DESC",
        COLUMNS,
        table_name(t)
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], row_to_qso).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn list_types(db: &Db) -> Result<Vec<String>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn check_duplicate(db: &Db, t: &str, q: &Qso) -> Result<Vec<Qso>, String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_table(&conn, t)?;
    let sql = format!(
        "SELECT id, {} FROM {} WHERE call = ?1 COLLATE NOCASE AND date = ?2",
        COLUMNS,
        table_name(t)
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![q.call, q.date], row_to_qso)
        .map_err(|e| e.to_string())?;
    let mut dups = Vec::new();
    for r in rows {
        let e = r.map_err(|e| e.to_string())?;
        if is_duplicate(&e, q) {
            dups.push(e);
        }
    }
    Ok(dups)
}

fn parse_time_minutes(t: &str) -> Option<i32> {
    if t.len() != 4 || !t.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let h: i32 = t[0..2].parse().ok()?;
    let m: i32 = t[2..4].parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(h * 60 + m)
}

fn parse_freq(f: &str) -> Option<f64> {
    let f = f.trim();
    if f.is_empty() {
        return None;
    }
    f.parse::<f64>().ok()
}

/// Call and date are already filtered by the SQL query (case-insensitive call,
/// exact date); this checks the remaining criteria: time within 15 minutes,
/// equal frequency, and equal mode.
fn is_duplicate(a: &Qso, b: &Qso) -> bool {
    match (parse_time_minutes(&a.time), parse_time_minutes(&b.time)) {
        (Some(x), Some(y)) => {
            if (x - y).abs() > 15 {
                return false;
            }
        }
        (None, None) => {
            if a.time != b.time {
                return false;
            }
        }
        _ => return false,
    }

    match (parse_freq(&a.freq), parse_freq(&b.freq)) {
        (Some(x), Some(y)) => {
            if (x - y).abs() > 1e-4 {
                return false;
            }
        }
        (None, None) => {}
        _ => return false,
    }

    a.mode.trim().eq_ignore_ascii_case(b.mode.trim())
}

pub fn delete(db: &Db, t: &str, id: i64) -> Result<(), String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_table(&conn, t)?;
    conn.execute(
        &format!("DELETE FROM {} WHERE id = ?1", table_name(t)),
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update(db: &Db, t: &str, q: &Qso) -> Result<(), String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_table(&conn, t)?;
    let id = q.id.ok_or("missing QSO id")?;
    let sql = format!(
        "UPDATE {} SET call=?1, date=?2, time=?3, rst_sent=?4, rst_rcvd=?5, mode=?6, \
         freq=?7, freq_rx=?8, grid=?9, comment=?10, note=?11, qth=?12, rig=?13, ant=?14, \
         pwr=?15, my_qth=?16, my_rig=?17, my_ant=?18, my_pwr=?19, my_grid=?20, \
         band=?21, band_rx=?22 WHERE id=?23",
        table_name(t)
    );
    conn.execute(
        &sql,
        params![
            q.call,
            q.date,
            q.time,
            q.rst_sent,
            q.rst_rcvd,
            q.mode,
            q.freq,
            q.freq_rx,
            q.grid,
            q.comment,
            q.note,
            q.qth,
            q.rig,
            q.ant,
            q.pwr,
            q.my_qth,
            q.my_rig,
            q.my_ant,
            q.my_pwr,
            q.my_grid,
            q.band,
            q.band_rx,
            id
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Satellite QSOs (separate schema)
// ---------------------------------------------------------------------------

const SAT_COLUMNS: &str =
    "call, date, time, mode, sat_name, uplink_band, downlink_band, my_grid, their_grid, note";

fn ensure_sat_table(conn: &Connection, t: &str) -> Result<(), String> {
    // Drop a legacy "satellite" table that was created with the general schema.
    let cols = table_columns(conn, t)?;
    if !cols.is_empty() && !cols.iter().any(|c| c == "sat_name") {
        conn.execute(&format!("DROP TABLE {}", table_name(t)), params![])
            .map_err(|e| e.to_string())?;
    }

    let sql = format!(
        "CREATE TABLE IF NOT EXISTS {} (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            call TEXT NOT NULL,
            date TEXT NOT NULL,
            time TEXT NOT NULL,
            mode TEXT NOT NULL DEFAULT '',
            sat_name TEXT NOT NULL DEFAULT '',
            uplink_band TEXT NOT NULL DEFAULT '',
            downlink_band TEXT NOT NULL DEFAULT '',
            my_grid TEXT NOT NULL DEFAULT '',
            their_grid TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT ''
        )",
        table_name(t)
    );
    conn.execute(&sql, params![]).map_err(|e| e.to_string())?;

    // Migrate older satellite tables that lack the `mode` column.
    if !table_columns(conn, t)?.iter().any(|c| c == "mode") {
        conn.execute(
            &format!(
                "ALTER TABLE {} ADD COLUMN mode TEXT NOT NULL DEFAULT ''",
                table_name(t)
            ),
            params![],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn sat_row_to_qso(row: &rusqlite::Row<'_>) -> rusqlite::Result<SatQso> {
    Ok(SatQso {
        id: Some(row.get(0)?),
        call: row.get(1)?,
        date: row.get(2)?,
        time: row.get(3)?,
        mode: row.get(4)?,
        sat_name: row.get(5)?,
        uplink_band: row.get(6)?,
        downlink_band: row.get(7)?,
        my_grid: row.get(8)?,
        their_grid: row.get(9)?,
        note: row.get(10)?,
    })
}

pub fn insert_sat(db: &Db, t: &str, q: &SatQso) -> Result<i64, String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_sat_table(&conn, t)?;
    let sql = format!(
        "INSERT INTO {} ({}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        table_name(t),
        SAT_COLUMNS
    );
    conn.execute(
        &sql,
        params![
            q.call,
            q.date,
            q.time,
            q.mode,
            q.sat_name,
            q.uplink_band,
            q.downlink_band,
            q.my_grid,
            q.their_grid,
            q.note
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

pub fn list_sat(db: &Db, t: &str) -> Result<Vec<SatQso>, String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_sat_table(&conn, t)?;
    let sql = format!(
        "SELECT id, {} FROM {} ORDER BY date DESC, time DESC, id DESC",
        SAT_COLUMNS,
        table_name(t)
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], sat_row_to_qso).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn update_sat(db: &Db, t: &str, q: &SatQso) -> Result<(), String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_sat_table(&conn, t)?;
    let id = q.id.ok_or("missing QSO id")?;
    let sql = format!(
        "UPDATE {} SET call=?1, date=?2, time=?3, mode=?4, sat_name=?5, uplink_band=?6, downlink_band=?7, \
         my_grid=?8, their_grid=?9, note=?10 WHERE id=?11",
        table_name(t)
    );
    conn.execute(
        &sql,
        params![
            q.call,
            q.date,
            q.time,
            q.mode,
            q.sat_name,
            q.uplink_band,
            q.downlink_band,
            q.my_grid,
            q.their_grid,
            q.note,
            id
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_sat(db: &Db, t: &str, id: i64) -> Result<(), String> {
    validate_type(t)?;
    let conn = db.lock().map_err(|e| e.to_string())?;
    ensure_sat_table(&conn, t)?;
    conn.execute(
        &format!("DELETE FROM {} WHERE id = ?1", table_name(t)),
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Qso;

    fn mem_db() -> Db {
        Mutex::new(Connection::open_in_memory().unwrap())
    }

    fn qso(call: &str, date: &str, time: &str, freq: &str, mode: &str) -> Qso {
        Qso {
            call: call.into(),
            date: date.into(),
            time: time.into(),
            freq: freq.into(),
            mode: mode.into(),
            ..Default::default()
        }
    }

    #[test]
    fn insert_and_list() {
        let db = mem_db();
        let q = qso("W1AW", "2026-09-08", "1930", "14.074", "FT8");
        let id = insert(&db, "general", &q).unwrap();
        assert!(id > 0);
        let rows = list(&db, "general").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].call, "W1AW");
    }

    #[test]
    fn duplicate_within_15min() {
        let db = mem_db();
        insert(&db, "general", &qso("W1AW", "2026-09-08", "1930", "14.074", "FT8")).unwrap();
        let near = qso("w1aw", "2026-09-08", "1940", "14.074", "ft8");
        assert_eq!(check_duplicate(&db, "general", &near).unwrap().len(), 1);
    }

    #[test]
    fn not_duplicate_beyond_15min() {
        let db = mem_db();
        insert(&db, "general", &qso("W1AW", "2026-09-08", "1930", "14.074", "FT8")).unwrap();
        let far = qso("W1AW", "2026-09-08", "1946", "14.074", "FT8");
        assert_eq!(check_duplicate(&db, "general", &far).unwrap().len(), 0);
    }

    #[test]
    fn not_duplicate_different_mode() {
        let db = mem_db();
        insert(&db, "general", &qso("W1AW", "2026-09-08", "1930", "14.074", "FT8")).unwrap();
        let other = qso("W1AW", "2026-09-08", "1930", "14.074", "SSB");
        assert_eq!(check_duplicate(&db, "general", &other).unwrap().len(), 0);
    }
}
