use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path};

const DB_ERROR: &str = "Could not finish the database operation. Check available space and retry.";
const MISSING: &str = "The notebook changed. Reload and try again.";
type Result<T> = std::result::Result<T, String>;
trait DbResult<T> {
    fn checked(self) -> Result<T>;
}
impl<T> DbResult<T> for rusqlite::Result<T> {
    fn checked(self) -> Result<T> {
        self.map_err(|e| match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked) => {
                "Notebook busy. Retry in a moment.".into()
            }
            _ => DB_ERROR.into(),
        })
    }
}

pub fn initialize(db: &mut Connection) -> Result<()> {
    db.busy_timeout(std::time::Duration::from_millis(500))
        .checked()?;
    db.execute_batch("PRAGMA foreign_keys=ON;").checked()?;
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .checked()?;
    if version == 0 {
        db.execute_batch(include_str!("../migrations/001.sql"))
            .checked()?;
    }
    if version > 3 || version < 0 {
        return Err("Unsupported notebook version. Check your Mentora version.".into());
    }
    if version < 2 {
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .checked()?;
        tx.execute_batch(include_str!("../migrations/002.sql"))
            .checked()?;
        tx.commit().checked()?;
    }
    crate::documents::initialize(db, version)?;
    db.create_scalar_function(
        "fold",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC
            | rusqlite::functions::FunctionFlags::SQLITE_UTF8,
        |ctx| Ok(ctx.get::<String>(0)?.to_lowercase()),
    )
    .checked()?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Read,
    Create {
        name: String,
    },
    Select {
        id: i64,
    },
    Rename {
        id: i64,
        name: String,
    },
    Remove {
        id: i64,
        count: i64,
    },
    Compact {
        value: bool,
    },
    Save {
        subject: i64,
        id: Option<i64>,
        body: String,
    },
    Delete {
        subject: i64,
        id: i64,
    },
    Export {
        subject: i64,
    },
}
#[derive(Serialize)]
pub struct Subject {
    id: i64,
    name: String,
    count: i64,
}
#[derive(Serialize)]
pub struct Note {
    id: i64,
    body: String,
    updated: String,
}
#[derive(Serialize)]
pub struct View {
    subjects: Vec<Subject>,
    active: i64,
    compact: bool,
    notes: Vec<Note>,
    total: i64,
    page: u32,
    exported: Option<String>,
}
fn validate(value: &str, max: usize) -> Result<&str> {
    let value = value.trim();
    if value.is_empty() || value.contains('\0') || value.chars().count() > max {
        return Err(format!("Enter 1–{max} characters."));
    }
    Ok(value)
}
fn changed(rows: usize) -> Result<()> {
    if rows != 1 {
        return Err(MISSING.into());
    }
    Ok(())
}
fn export(db: &Connection, id: i64, dir: &Path) -> Result<String> {
    let name: String = db
        .query_row("SELECT name FROM subjects WHERE id=?", [id], |r| r.get(0))
        .checked()?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = dir.join(format!("Mentora-{id}-{stamp}.txt"));
    let mut file = std::fs::File::create_new(&path)
        .map_err(|_| "Cannot create export. Check folder permissions.")?;
    let result = (|| -> Result<()> {
        let err = "Export failed. Check free space.";
        writeln!(file, "{name}\n").map_err(|_| err)?;
        let mut stmt = db
            .prepare("SELECT updated_at,body FROM notes WHERE subject_id=? ORDER BY id DESC")
            .checked()?;
        let mut rows = stmt.query([id]).checked()?;
        while let Some(row) = rows.next().checked()? {
            writeln!(
                file,
                "{} UTC\n{}\n",
                row.get::<_, String>(0).checked()?,
                row.get::<_, String>(1).checked()?
            )
            .map_err(|_| err)?;
        }
        file.sync_all().map_err(|_| err)?;
        Ok(())
    })();
    drop(file);
    if let Err(e) = result {
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    Ok(path.to_string_lossy().into_owned())
}

pub fn apply(
    db: &mut Connection,
    action: Action,
    query: &str,
    page: u32,
    dir: &Path,
) -> Result<View> {
    use Action::*;
    let tx = db.transaction().checked()?;
    let active: i64 = tx
        .query_row("SELECT active FROM settings", [], |r| r.get(0))
        .checked()?;
    let mut exported = None;
    match action {
        Read => (),
        Create { ref name } | Rename { ref name, .. } => {
            let name = validate(name, 60)?;
            if name.chars().any(char::is_control) {
                return Err("Use a single line for the subject.".into());
            }
            let key = name.to_lowercase();
            let except = if let Rename { id, .. } = action {
                id
            } else {
                0
            };
            if tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM subjects WHERE name_key=? AND id<>?)",
                    params![key, except],
                    |r| r.get::<_, bool>(0),
                )
                .checked()?
            {
                return Err("That subject already exists.".into());
            }
            if matches!(action, Create { .. }) {
                tx.execute(
                    "INSERT INTO subjects(name,name_key) VALUES (?,?)",
                    params![name, key],
                )
                .checked()?;
                tx.execute("UPDATE settings SET active=?", [tx.last_insert_rowid()])
                    .checked()?;
            } else {
                changed(
                    tx.execute(
                        "UPDATE subjects SET name=?, name_key=? WHERE id=? AND id=?",
                        params![name, key, except, active],
                    )
                    .checked()?,
                )?;
            }
        }
        Select { id } => changed(
            tx.execute(
                "UPDATE settings SET active=? WHERE EXISTS(SELECT 1 FROM subjects WHERE id=?)",
                [id, id],
            )
            .checked()?,
        )?,
        Compact { value } => {
            tx.execute("UPDATE settings SET compact=?", [value])
                .checked()?;
        }
        Remove { id, count } => {
            if id != active {
                return Err(MISSING.into());
            }
            let next: Option<i64> = tx
                .query_row("SELECT min(id) FROM subjects WHERE id<>?", [id], |r| {
                    r.get(0)
                })
                .checked()?;
            tx.execute(
                "UPDATE settings SET active=?",
                [next.ok_or("Keep at least one subject.")?],
            )
            .checked()?;
            changed(tx.execute("DELETE FROM subjects WHERE id=? AND (SELECT count(*) FROM notes WHERE subject_id=?)=?", [id,id,count]).checked()?)?;
        }
        Save { subject, id, body } => {
            if subject != active {
                return Err(MISSING.into());
            }
            let text = validate(&body, 4000)?;
            if let Some(id) = id {
                changed(tx.execute("UPDATE notes SET body=?,updated_at=CURRENT_TIMESTAMP WHERE id=? AND subject_id=?",params![text,id,subject]).checked()?)?;
            } else {
                tx.execute(
                    "INSERT INTO notes(subject_id,body) VALUES(?,?)",
                    params![subject, text],
                )
                .checked()?;
            }
        }
        Delete { subject, id } => {
            if subject != active {
                return Err(MISSING.into());
            }
            changed(
                tx.execute(
                    "DELETE FROM notes WHERE id=? AND subject_id=?",
                    [id, subject],
                )
                .checked()?,
            )?;
        }
        Export { subject } => {
            if subject != active {
                return Err(MISSING.into());
            }
            exported = Some(export(&tx, active, dir)?);
        }
    }
    let (active, compact): (i64, bool) = tx
        .query_row("SELECT active,compact FROM settings", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .checked()?;
    let subjects=tx.prepare("SELECT s.id,s.name,count(n.id) FROM subjects s LEFT JOIN notes n ON n.subject_id=s.id GROUP BY s.id ORDER BY s.id").checked()?
        .query_map([],|r|Ok(Subject{id:r.get(0)?,name:r.get(1)?,count:r.get(2)?})).checked()?.collect::<rusqlite::Result<Vec<_>>>().checked()?;
    let term = query.trim().to_lowercase();
    let total: i64 = tx
        .query_row(
            "SELECT count(*) FROM notes WHERE subject_id=? AND (?='' OR instr(fold(body),?)>0)",
            params![active, term, term],
            |r| r.get(0),
        )
        .checked()?;
    let page = page.min(((total - 1).max(0) / 10) as u32);
    let notes=tx.prepare("SELECT id,body,updated_at FROM notes WHERE subject_id=? AND (?='' OR instr(fold(body),?)>0) ORDER BY id DESC LIMIT 10 OFFSET ?").checked()?
        .query_map(params![active,term,term,i64::from(page)*10],|r|Ok(Note{id:r.get(0)?,body:r.get(1)?,updated:r.get(2)?})).checked()?.collect::<rusqlite::Result<Vec<_>>>().checked()?;
    tx.commit().checked()?;
    Ok(View {
        active,
        compact,
        subjects,
        notes,
        total,
        page,
        exported,
    })
}
#[cfg(test)]
mod tests;
