mod documents;
mod notebook;

use notebook::{Action, View};
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{Manager, State};

type Library = Mutex<Option<Connection>>;

#[tauri::command]
fn workspace(
    app: tauri::AppHandle,
    state: State<'_, Library>,
    action: Action,
    query: String,
    page: u32,
) -> Result<View, String> {
    let mut guard = state
        .lock()
        .map_err(|_| "Restart Mentora to reopen the notebook.")?;
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Local storage unavailable.")?;
    if guard.is_none() {
        std::fs::create_dir_all(&dir).map_err(|_| "Could not create the library folder.")?;
        let mut db = Connection::open(dir.join("study.sqlite3"))
            .map_err(|_| "Could not open the notebook. Check folder permissions.")?;
        notebook::initialize(&mut db)?;
        *guard = Some(db);
    }
    let exports = if matches!(action, Action::Export { .. }) {
        if app.config().identifier == "org.mentora.smoketest" {
            dir
        } else {
            app.path()
                .download_dir()
                .map_err(|_| "Downloads folder unavailable.")?
        }
    } else {
        dir
    };
    notebook::apply(
        guard.as_mut().ok_or("Library unavailable")?,
        action,
        &query,
        page,
        &exports,
    )
}

pub fn run() {
    tauri::Builder::default()
        .manage(Library::default())
        .invoke_handler(tauri::generate_handler![
            workspace,
            documents::import_document,
            documents::documents
        ])
        .run(tauri::generate_context!())
        .expect("Mentora could not start");
}
