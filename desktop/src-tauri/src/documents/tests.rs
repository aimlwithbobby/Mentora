use super::*;
use Action::*;

fn setup() -> Library {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/001.sql"))
        .unwrap();
    db.execute_batch(include_str!("../../migrations/002.sql"))
        .unwrap();
    db.execute_batch(
        "INSERT INTO notes(subject_id,body) VALUES(1,'legacy');
 INSERT INTO subjects(name,name_key) VALUES('Biology','biology');",
    )
    .unwrap();
    crate::notebook::initialize(&mut db).unwrap();
    assert_eq!(
        db.query_row("SELECT body FROM notes", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "legacy"
    );
    Library::new(Some(db))
}
fn add(lib: &Library, name: &str, bytes: &[u8]) -> i64 {
    let id = locked(lib, |db| start(db, 1, name, bytes)).unwrap();
    index(lib, id, &suffix(name), bytes).unwrap();
    locked(lib, |db| finish(db, id, Ok(()))).unwrap();
    id
}
fn search(db: &Connection, subject: i64, word: &str) -> usize {
    run(
        db,
        subject,
        Search {
            query: word.into(),
            document: None,
        },
    )
    .unwrap()
    .as_array()
    .unwrap()
    .len()
}
#[test]
fn formats_and_locations() {
    let lib = setup();
    let pdf = add(
        &lib,
        "notes.PDF",
        include_bytes!("../../fixtures/lesson.pdf.fixture"),
    );
    let docx = add(
        &lib,
        "notes.docx",
        include_bytes!("../../fixtures/lesson.docx.fixture"),
    );
    let md = add(&lib, "notes.md", b"# plants\n\nOrchid example");
    let txt = add(&lib, "notes.txt", "सूरज Orchid".as_bytes());
    locked(&lib, |db| {
        assert_eq!(search(db, 1, "orchid"), 4);
        assert_eq!(search(db, 1, "सूरज"), 1);
        for (id, loc) in [
            (pdf, "Page 2"),
            (docx, "Paragraph 2"),
            (md, "Line 3"),
            (txt, "Line 1"),
        ] {
            let hits = run(
                db,
                1,
                Search {
                    query: "Orchid".into(),
                    document: Some(id),
                },
            )?;
            assert_eq!(hits.as_array().unwrap().len(), 1);
            let row = &hits[0];
            assert_eq!(row["locator"], loc);
            let text = run(
                db,
                1,
                Preview {
                    id,
                    ordinal: row["ordinal"].as_i64().unwrap(),
                },
            )?;
            assert!(text["body"].as_str().unwrap().contains("Orchid"));
            if id == docx {
                assert!(text["body"].as_str().unwrap().contains("& ecology"))
            }
        }
        Ok(())
    })
    .unwrap();
}
#[test]
fn bad_inputs() {
    for (ext, data, expected) in [
        (
            "pdf",
            include_bytes!("../../fixtures/locked.pdf.fixture").as_slice(),
            "assword",
        ),
        (
            "pdf",
            include_bytes!("../../fixtures/blank.pdf.fixture").as_slice(),
            "OCR",
        ),
        ("docx", b"junk".as_slice(), "DOCX"),
        ("pdf", b"junk", "PDF"),
        ("txt", &[0xff], "UTF-8"),
        ("md", b"   ", "readable"),
    ] {
        let error = parser::extract(ext, data, || Ok(())).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
    let lib = setup();
    locked(&lib, |db| {
        assert!(start(db, 1, "../a.txt", b"x").is_err());
        assert!(start(db, 1, "a.exe", b"x").is_err());
        assert!(start(db, 1, "a.txt", b"").is_err());
        assert!(start(db, 1, "a.txt", &vec![0; MAX + 1]).is_err());
        Ok(())
    })
    .unwrap();
}
#[test]
fn delete_isolation_and_reimport() {
    let lib = setup();
    let data = b"Orchid 742";
    let id = add(&lib, "a.txt", data);
    add(&lib, "a.txt", b"Cedar 918");
    locked(&lib, |db| {
        assert!(start(db, 1, "copy.md", data).is_err());
        db.execute("UPDATE settings SET active=2", []).unwrap();
        assert_eq!(search(db, 2, "orchid"), 0);
        assert!(run(db, 2, Preview { id, ordinal: 0 }).is_err());
        assert!(run(db, 2, Remove { id }).is_err());
        let other = start(db, 2, "other.txt", data)?;
        run(db, 2, Cancel { id: other })?;
        db.execute("UPDATE settings SET active=1", []).unwrap();
        run(db, 1, Remove { id })?;
        assert_eq!(search(db, 1, "orchid"), 0);
        assert_eq!(search(db, 1, "cedar"), 1);
        Ok(())
    })
    .unwrap();
    for _ in 0..20 {
        let id = add(&lib, "a.txt", data);
        locked(&lib, |db| {
            run(db, 1, Remove { id })?;
            assert_eq!(search(db, 1, "orchid"), 0);
            Ok(())
        })
        .unwrap();
    }
    locked(&lib, |db| {
        db.execute_batch("UPDATE settings SET active=2; DELETE FROM subjects WHERE id=1;")
            .unwrap();
        for table in ["document_chunks", "indexing_jobs", "documents"] {
            assert_eq!(
                db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }
        db.execute_batch(
            "INSERT INTO document_chunks_fts(document_chunks_fts,rank) VALUES('integrity-check',1)",
        )
        .unwrap();
        Ok(())
    })
    .unwrap();
}
#[test]
fn cancellation_and_recovery() {
    let lib = setup();
    let data = b"Orchid 742";
    for cancel in [true, false] {
        let id = locked(&lib, |db| start(db, 1, "a.txt", data)).unwrap();
        index(&lib, id, "txt", data).unwrap();
        locked(&lib, |db| {
            assert_eq!(search(db, 1, "orchid"), 0);
            if cancel {
                run(db, 1, Cancel { id })?;
            } else {
                crate::notebook::initialize(db)?;
                assert_eq!(run(db, 1, List)?[0]["status"], "failed");
            }
            assert!(finish(db, id, Ok(())).is_err());
            assert_eq!(search(db, 1, "orchid"), 0);
            Ok(())
        })
        .unwrap();
        assert!(index(&lib, id, "txt", data).is_err());
    }
}
