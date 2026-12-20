use super::{Action::*, *};
fn act(db: &mut Connection, a: Action) -> Result<View> {
    apply(db, a, "", 0, Path::new("."))
}
fn memory() -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    initialize(&mut db).unwrap();
    db
}
#[test]
fn migration_and_restart() {
    let dir = std::env::temp_dir().join(format!(
        "mentora-day2-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("test.sqlite3");
    let mut db = Connection::open(&file).unwrap();
    db.execute_batch(include_str!("../../migrations/001.sql"))
        .unwrap();
    db.execute(
        "INSERT INTO notes(id,body,created_at) VALUES(42,'Day one','2025-02-03 12:00:00')",
        [],
    )
    .unwrap();
    initialize(&mut db).unwrap();
    let old = act(&mut db, Read).unwrap();
    assert_eq!(
        (old.notes[0].id, old.notes[0].updated.as_str()),
        (42, "2025-02-03 12:00:00")
    );
    assert_eq!(old.subjects[0].name, "General");
    let s = act(
        &mut db,
        Create {
            name: "Math".into(),
        },
    )
    .unwrap()
    .active;
    assert!(
        act(
            &mut db,
            Create {
                name: " mATH ".into()
            }
        )
        .is_err()
    );
    act(
        &mut db,
        Rename {
            id: s,
            name: "Algebra".into(),
        },
    )
    .unwrap();
    for i in 1..=25 {
        act(
            &mut db,
            Save {
                subject: s,
                id: None,
                body: format!("Note {i} %"),
            },
        )
        .unwrap();
    }
    act(&mut db, Compact { value: true }).unwrap();
    drop(db);
    let mut db = Connection::open(&file).unwrap();
    initialize(&mut db).unwrap();
    let last = apply(&mut db, Read, "", 2, &dir).unwrap();
    assert!(last.compact && last.active == s && last.total == 25 && last.notes.len() == 5);
    let found = apply(&mut db, Read, "NOTE 1 %", 0, &dir).unwrap();
    assert_eq!(found.total, 1);
    let id = found.notes[0].id;
    assert!(act(&mut db, Delete { subject: s, id: 42 }).is_err());
    act(
        &mut db,
        Save {
            subject: s,
            id: Some(id),
            body: "Revised".into(),
        },
    )
    .unwrap();
    let path = apply(&mut db, Export { subject: s }, "Revised", 0, &dir)
        .unwrap()
        .exported
        .unwrap();
    let export = std::fs::read_to_string(&path).unwrap();
    assert!(
        export.contains("Revised") && export.contains("Note 25") && !export.contains("Day one")
    );
    act(&mut db, Delete { subject: s, id }).unwrap();
    drop(db);
    let mut db = Connection::open(&file).unwrap();
    initialize(&mut db).unwrap();
    assert_eq!(apply(&mut db, Read, "Revised", 0, &dir).unwrap().total, 0);
    assert!(act(&mut db, Remove { id: s, count: 25 }).is_err());
    assert_eq!(act(&mut db, Read).unwrap().active, s);
    let general = act(&mut db, Remove { id: s, count: 24 }).unwrap();
    assert_eq!(general.notes[0].body, "Day one");
    assert_eq!(
        db.query_row("SELECT count(*) FROM notes", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(act(&mut db, Remove { id: 1, count: 1 }).is_err());
    drop(db);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn migration_failure_rolls_back() {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/001.sql"))
        .unwrap();
    db.execute_batch("INSERT INTO notes(body) VALUES('keep'); CREATE TABLE notes_v2(x);")
        .unwrap();
    assert!(initialize(&mut db).is_err());
    assert_eq!(
        db.query_row("SELECT body FROM notes", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "keep"
    );
    assert!(db.prepare("SELECT * FROM subjects").is_err());
    db.execute_batch("PRAGMA user_version=99").unwrap();
    assert!(initialize(&mut db).is_err());
}
#[test]
fn rejects_bad_input() {
    let mut db = memory();
    for body in [" ".to_string(), "a".repeat(4001)] {
        assert!(
            act(
                &mut db,
                Save {
                    subject: 1,
                    id: None,
                    body
                }
            )
            .is_err()
        )
    }
    assert!(act(&mut db, Create { name: " ".into() }).is_err());
    assert!(act(&mut db, Select { id: 99 }).is_err());
    assert_eq!(act(&mut db, Read).unwrap().total, 0);
}
