mod parser;
use crate::Library;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    Manager,
    ipc::{InvokeBody, Request},
};

type Result<T> = std::result::Result<T, String>;
const ERROR: &str = "Document storage unavailable. Check disk space and retry.";
const GONE: &str = "The document was cancelled or removed.";
const MAX: usize = 16 * 1024 * 1024;
static BUSY: AtomicBool = AtomicBool::new(false);
struct Slot;
impl Drop for Slot {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::Release)
    }
}

pub fn initialize(db: &mut Connection, version: i64) -> Result<()> {
    let tx = db.transaction().map_err(|_| ERROR)?;
    if version < 3 {
        tx.execute_batch(include_str!("../migrations/003.sql"))
            .map_err(|_| ERROR)?
    }
    tx.execute_batch("DELETE FROM document_chunks WHERE document_id IN (SELECT id FROM documents WHERE status='indexing');
 UPDATE documents SET status='failed',error='Interrupted. Remove this entry and import again.' WHERE status='indexing';
 DELETE FROM indexing_jobs;").map_err(|_|ERROR)?;
    tx.commit().map_err(|_| ERROR.to_string())
}
fn locked<T>(lib: &Library, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
    let mut guard = lib.lock().map_err(|_| ERROR)?;
    f(guard.as_mut().ok_or("Open the notebook first.")?)
}
fn scope(db: &Connection, subject: i64) -> Result<()> {
    if db
        .query_row("SELECT active FROM settings", [], |r| r.get::<_, i64>(0))
        .map_err(|_| ERROR)?
        != subject
    {
        return Err("Select this subject again.".into());
    }
    Ok(())
}
fn start(db: &mut Connection, subject: i64, name: &str, data: &[u8]) -> Result<i64> {
    scope(db, subject)?;
    if name.is_empty()
        || name.len() > 1024
        || name.contains(['/', '\\'])
        || name.chars().any(char::is_control)
    {
        return Err("Invalid filename.".into());
    }
    if !matches!(
        suffix(name).as_str(),
        "pdf" | "txt" | "md" | "markdown" | "docx"
    ) {
        return Err("Choose TXT, Markdown, DOCX or PDF.".into());
    }
    if data.is_empty() || data.len() > MAX {
        return Err("Choose a nonempty file up to 16 MiB.".into());
    }
    let hash = format!("{:x}", Sha256::digest(data));
    let tx = db.transaction().map_err(|_| ERROR)?;
    if tx.execute("INSERT INTO documents(subject_id,name,digest,bytes,status) VALUES(?,?,?,?,'indexing') ON CONFLICT(subject_id,digest) DO NOTHING",params![subject,name,hash,data.len()]).map_err(|_|ERROR)?==0{
   return Err("This file already exists in this subject. Remove any failed copy before retrying.".into())
 }
    let id = tx.last_insert_rowid();
    tx.execute("INSERT INTO indexing_jobs(document_id) VALUES(?)", [id])
        .map_err(|_| ERROR)?;
    tx.commit().map_err(|_| ERROR.to_string())?;
    Ok(id)
}
fn suffix(name: &str) -> String {
    name.rsplit_once('.')
        .map(|x| x.1.to_ascii_lowercase())
        .unwrap_or_default()
}
fn live(db: &Connection, id: i64) -> Result<()> {
    if !db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM indexing_jobs WHERE document_id=?)",
            [id],
            |r| r.get::<_, bool>(0),
        )
        .map_err(|_| ERROR)?
    {
        return Err(GONE.into());
    }
    Ok(())
}
fn index(lib: &Library, id: i64, ext: &str, data: &[u8]) -> Result<()> {
    let chunks = parser::extract(ext, data, || locked(lib, |db| live(db, id)))?;
    for (batch, rows) in chunks.chunks(64).enumerate() {
        locked(lib, |db| {
            let tx = db.transaction().map_err(|_| ERROR)?;
            live(&tx, id)?;
            {
                let mut insert=tx.prepare("INSERT INTO document_chunks(document_id,ordinal,locator,body) VALUES(?,?,?,?)").map_err(|_|ERROR)?;
                for (i, (loc, text)) in rows.iter().enumerate() {
                    insert
                        .execute(params![id, batch * 64 + i, loc, text])
                        .map_err(|_| ERROR)?;
                }
            }
            tx.commit().map_err(|_| ERROR.to_string())
        })?;
    }
    Ok(())
}
fn finish(db: &mut Connection, id: i64, result: Result<()>) -> Result<()> {
    let tx = db.transaction().map_err(|_| ERROR)?;
    live(&tx, id)?;
    if let Err(error) = result {
        tx.execute("DELETE FROM document_chunks WHERE document_id=?", [id])
            .map_err(|_| ERROR)?;
        tx.execute(
            "UPDATE documents SET status='failed',error=? WHERE id=?",
            params![error, id],
        )
        .map_err(|_| ERROR)?;
    } else {
        tx.execute("UPDATE documents SET status='ready' WHERE id=?", [id])
            .map_err(|_| ERROR)?;
    }
    tx.execute("DELETE FROM indexing_jobs WHERE document_id=?", [id])
        .map_err(|_| ERROR)?;
    tx.commit().map_err(|_| ERROR.to_string())
}

// Binary envelope: two little-endian u32 fields (subject and name length), UTF-8 basename, file bytes.
#[tauri::command]
pub fn import_document(app: tauri::AppHandle, request: Request<'_>) -> Result<i64> {
    let InvokeBody::Raw(raw) = request.body() else {
        return Err("Expected file bytes.".into());
    };
    if raw.len() < 8 || raw.len() > MAX + 1032 {
        return Err("Invalid upload or file over 16 MiB.".into());
    }
    let subject = u32::from_le_bytes(raw[..4].try_into().unwrap()) as i64;
    let end = 8 + u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
    let name = std::str::from_utf8(raw.get(8..end).ok_or("Missing filename.")?)
        .map_err(|_| "Invalid filename.")?;
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err("One file is still processing. Try again shortly.".into());
    }
    let slot = Slot;
    let data = raw[end..].to_vec();
    let ext = suffix(name);
    let id = locked(&app.state::<Library>(), |db| {
        start(db, subject, name, &data)
    })?;
    tauri::async_runtime::spawn_blocking(move || {
        let lib = app.state::<Library>();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            index(&lib, id, &ext, &data)
        }))
        .unwrap_or_else(|_| Err("Parser could not read this file.".into()));
        if let Err(e) = locked(&lib, |db| finish(db, id, result)) {
            if e != GONE {
                eprintln!("Index completion failed: {e}")
            }
        }
        drop(slot);
    });
    Ok(id)
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    List,
    Search {
        query: String,
        document: Option<i64>,
    },
    Preview {
        id: i64,
        ordinal: i64,
    },
    Remove {
        id: i64,
    },
    Cancel {
        id: i64,
    },
}
fn rows(
    db: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
    read: impl FnMut(&rusqlite::Row) -> rusqlite::Result<Value>,
) -> Result<Value> {
    let mut stmt = db.prepare(sql).map_err(|_| ERROR)?;
    let data = stmt
        .query_map(args, read)
        .map_err(|_| ERROR)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|_| ERROR)?;
    Ok(Value::Array(data))
}
fn run(db: &Connection, subject: i64, action: Action) -> Result<Value> {
    use Action::*;
    scope(db, subject)?;
    match action {
  List=>rows(db,"SELECT d.id,d.name,d.bytes,d.status,d.error,count(c.id) FROM documents d LEFT JOIN document_chunks c ON c.document_id=d.id WHERE d.subject_id=? GROUP BY d.id ORDER BY d.id DESC",[subject],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"name":r.get::<_,String>(1)?,"bytes":r.get::<_,i64>(2)?,"status":r.get::<_,String>(3)?,"error":r.get::<_,Option<String>>(4)?,"count":r.get::<_,i64>(5)?}))),
  Search{query,document}=>{
    if query.len()>1024{return Err("Shorten your search.".into())}
    let words=query.split_whitespace().map(|s|format!("\"{}\"",s.replace('"',"\"\""))).collect::<Vec<_>>();
    if words.is_empty(){return Ok(json!([]))}
    if words.len()>32{return Err("Search up to 32 words at a time.".into())}
    rows(db,"SELECT d.id,d.name,c.ordinal,c.locator,snippet(document_chunks_fts,0,'','',' … ',24)
    FROM document_chunks_fts JOIN document_chunks c ON c.id=document_chunks_fts.rowid JOIN documents d ON d.id=c.document_id
    WHERE document_chunks_fts MATCH ? AND d.subject_id=? AND d.status='ready' AND (? IS NULL OR d.id=?) ORDER BY rank,c.id LIMIT 50",
    params![words.join(" AND "),subject,document,document],|r|Ok(json!({"id":r.get::<_,i64>(0)?,"name":r.get::<_,String>(1)?,"ordinal":r.get::<_,i64>(2)?,"locator":r.get::<_,String>(3)?,"snippet":r.get::<_,String>(4)?})))
  },
  Preview{id,ordinal}=>db.query_row("SELECT locator,body FROM document_chunks c JOIN documents d ON d.id=c.document_id WHERE d.subject_id=? AND d.id=? AND d.status='ready' AND c.ordinal=?",params![subject,id,ordinal],|r|Ok(json!({"locator":r.get::<_,String>(0)?,"body":r.get::<_,String>(1)?}))).map_err(|_|GONE.into()),
  Remove{id}|Cancel{id}=>{
    let cancel=matches!(action,Cancel{..});
    if db.execute("DELETE FROM documents WHERE subject_id=? AND id=? AND (?=0 OR status='indexing')",params![subject,id,cancel]).map_err(|_|ERROR)?!=1{return Err("Document changed. Refresh and try again.".into())}
    Ok(Value::Null)
  }
 }
}
#[tauri::command]
pub fn documents(state: tauri::State<'_, Library>, subject: i64, action: Action) -> Result<Value> {
    locked(&state, |db| run(db, subject, action))
}
#[cfg(test)]
mod tests;
