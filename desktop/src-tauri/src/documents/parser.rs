use quick_xml::{Reader, events::Event};
use std::io::{Cursor, Read};

const TEXT_LIMIT: usize = 8 * 1024 * 1024;
const BAD_DOCX: &str = "Invalid or damaged DOCX. Save a new copy in Word and retry.";
const BAD_PDF: &str = "Cannot read this PDF. Check for damage or password protection.";
pub type Passage = (String, String);

#[derive(Default)]
struct Output {
    parts: Vec<Passage>,
    size: usize,
}
impl Output {
    fn add(&mut self, locator: &str, text: &str) -> Result<(), String> {
        let mut rest = text.trim();
        while !rest.is_empty() {
            let mut end = rest.len().min(2400);
            while !rest.is_char_boundary(end) {
                end -= 1;
            }
            if end < rest.len() {
                if let Some(space) = rest[..end].rfind(char::is_whitespace).filter(|&i| i > 1200) {
                    end = space;
                }
            }
            self.size += end;
            if self.size > TEXT_LIMIT || self.parts.len() >= 20_000 {
                return Err("Too much extracted text. Import a shorter section.".into());
            }
            self.parts
                .push((locator.to_owned(), rest[..end].to_owned()));
            rest = rest[end..].trim_start();
        }
        Ok(())
    }
}
fn docx(
    data: &[u8],
    out: &mut Output,
    check: &mut impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| BAD_DOCX)?;
    if archive.len() > 4096 || archive.by_name("[Content_Types].xml").is_err() {
        return Err(BAD_DOCX.into());
    }
    let entry = archive.by_name("word/document.xml").map_err(|_| BAD_DOCX)?;
    let limit = 16 * 1024 * 1024;
    if entry.size() > limit {
        return Err("DOCX text exceeds the 16 MiB XML limit.".into());
    }
    let mut xml = String::new();
    entry
        .take(limit + 1)
        .read_to_string(&mut xml)
        .map_err(|_| BAD_DOCX)?;
    if xml.len() as u64 > limit {
        return Err(BAD_DOCX.into());
    }
    let mut r = Reader::from_str(&xml);
    let (mut inside, mut paragraph, mut n) = (false, String::new(), 0);
    let mut depth = 0usize;
    let mut root = false;
    loop {
        match r.read_event().map_err(|_| BAD_DOCX)? {
            Event::Start(tag) => {
                if depth == 0 {
                    if root || tag.local_name().as_ref() != b"document" {
                        return Err(BAD_DOCX.into());
                    }
                    root = true;
                }
                depth += 1;
                if depth > 256 {
                    return Err(BAD_DOCX.into());
                }
                match tag.local_name().as_ref() {
                    b"p" => {
                        n += 1;
                        if n % 100 == 0 {
                            check()?
                        }
                    }
                    b"t" => inside = true,
                    _ => (),
                }
            }
            Event::Text(t) if inside => paragraph.push_str(&t.decode().map_err(|_| BAD_DOCX)?),
            Event::GeneralRef(t) if inside => {
                let name = t.decode().map_err(|_| BAD_DOCX)?;
                let escaped = format!("&{name};");
                paragraph.push_str(&quick_xml::escape::unescape(&escaped).map_err(|_| BAD_DOCX)?);
            }
            Event::Empty(t) if matches!(t.local_name().as_ref(), b"tab" | b"br" | b"cr") => {
                paragraph.push(' ')
            }
            Event::End(tag) => {
                depth = depth.checked_sub(1).ok_or(BAD_DOCX)?;
                match tag.local_name().as_ref() {
                    b"t" => inside = false,
                    b"p" => {
                        out.add(&format!("Paragraph {n}"), &paragraph)?;
                        paragraph.clear()
                    }
                    _ => (),
                }
            }
            Event::DocType(_) => return Err(BAD_DOCX.into()),
            Event::Eof => break,
            _ => (),
        }
    }
    if depth != 0 || !root {
        return Err(BAD_DOCX.into());
    }
    Ok(())
}
pub fn extract(
    ext: &str,
    data: &[u8],
    mut check: impl FnMut() -> Result<(), String>,
) -> Result<Vec<Passage>, String> {
    let mut out = Output::default();
    check()?;
    match ext {
        "txt" | "md" | "markdown" => {
            let text = std::str::from_utf8(data)
                .map_err(|_| "Choose a UTF-8 text file.")?
                .trim_start_matches('\u{feff}');
            if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
                return Err("This file contains binary data.".into());
            }
            let mut block = String::new();
            let mut start = 1;
            for (index, line) in text.lines().enumerate() {
                if index % 256 == 0 {
                    check()?
                }
                if line.trim().is_empty()
                    || block.len() + line.len() > 2400
                    || (ext != "txt" && line.starts_with('#'))
                {
                    out.add(&format!("Line {start}"), &block)?;
                    block.clear();
                }
                if line.trim().is_empty() {
                    continue;
                }
                if block.is_empty() {
                    start = index + 1;
                }
                block.push_str(line);
                block.push('\n');
            }
            out.add(&format!("Line {start}"), &block)?;
        }
        "docx" => docx(data, &mut out, &mut check)?,
        "pdf" => {
            if !data.starts_with(b"%PDF-") {
                return Err(BAD_PDF.into());
            }
            let pdf = lopdf::Document::load_mem(data).map_err(|_| BAD_PDF)?;
            if pdf.is_encrypted() || pdf.trailer.has(b"Encrypt") {
                return Err("Password-protected PDF. Import an unlocked copy.".into());
            }
            let pages = pdf.get_pages();
            if pages.len() > 600 {
                return Err("PDF exceeds 600 pages. Import a shorter section.".into());
            }
            for page in pages.keys() {
                check()?;
                let text = pdf.extract_text(&[*page]).map_err(|_| BAD_PDF)?;
                out.add(&format!("Page {page}"), &text)?;
            }
        }
        _ => return Err("Choose TXT, Markdown, DOCX or PDF.".into()),
    }
    if out.parts.is_empty() {
        return Err(if ext == "pdf" {
            "No readable PDF text. Scanned pages need OCR."
        } else {
            "No readable text found."
        }
        .into());
    }
    check()?;
    Ok(out.parts)
}
