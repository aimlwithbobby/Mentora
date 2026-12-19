use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{Manager, State};

type Library = Mutex<Connection>;

fn initialize(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch("PRAGMA foreign_keys=ON;")?;
    match db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? {
        0 => db.execute_batch(include_str!("../migrations/001.sql")),
        1 => Ok(()),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

#[tauri::command]
fn recent_notes(db: State<'_, Library>) -> Result<Vec<String>, String> {
    let conn = db.lock().map_err(|_| "Library unavailable")?;
    let mut stmt = conn
        .prepare("SELECT body FROM notes ORDER BY id DESC LIMIT 20")
        .map_err(|_| "Cannot open notes")?;
    let rows = stmt
        .query_map([], |row| row.get(0))
        .map_err(|_| "Cannot read notes")?;
    rows.collect::<rusqlite::Result<Vec<String>>>()
        .map_err(|_| "Unreadable note".into())
}

#[tauri::command]
fn save_note(body: String, db: State<'_, Library>) -> Result<(), String> {
    let text = body.trim();
    if text.is_empty() || text.chars().count() > 4000 || text.contains('\0') {
        return Err("Enter between 1 and 4000 characters".into());
    }
    let conn = db.lock().map_err(|_| "Library unavailable")?;
    conn.execute("INSERT INTO notes(body) VALUES (?1)", [text])
        .map_err(|_| "Could not save. Check disk space and try again.")?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = Connection::open(dir.join("study.sqlite3"))?;
            initialize(&db)?;
            app.manage(Mutex::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![recent_notes, save_note])
        .run(tauri::generate_context!())
        .expect("Mentora could not start");
}

#[test]
fn notes_schema_is_repeatable() {
    let db = Connection::open_in_memory().unwrap();
    initialize(&db).unwrap();
    db.execute("INSERT INTO notes(body) VALUES ('revision')", [])
        .unwrap();
    initialize(&db).unwrap();
    assert!(
        db.execute("INSERT INTO notes(body) VALUES ('  ')", [])
            .is_err()
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM notes", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
}
