//! STEP: nur Header-Metadaten (FILE_NAME, FILE_DESCRIPTION, Ursprungssoftware)
//! per Textsuche in den ersten 64 KB. Geometrie lädt ausschließlich das Frontend.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use super::Analysis;

const HEADER_BYTES: u64 = 64 * 1024;

pub fn analyze(path: &Path) -> std::io::Result<Analysis> {
    let mut buf = Vec::new();
    File::open(path)?.take(HEADER_BYTES).read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let mut meta = BTreeMap::new();

    if let Some(args) = entity_args(&text, "FILE_NAME") {
        // FILE_NAME(name, time_stamp, (author), (organization), preprocessor, originating_system, authorization)
        if let Some(name) = args.first().filter(|s| !s.is_empty()) {
            meta.insert("step_name".into(), name.clone());
        }
        if let Some(sys) = args.get(5).filter(|s| !s.is_empty()) {
            meta.insert("step_system".into(), sys.clone());
        } else if let Some(pre) = args.get(4).filter(|s| !s.is_empty()) {
            meta.insert("step_system".into(), pre.clone());
        }
    }
    if let Some(args) = entity_args(&text, "FILE_DESCRIPTION") {
        if let Some(desc) = args.first().filter(|s| !s.is_empty()) {
            meta.insert("step_description".into(), desc.clone());
        }
    }
    Ok(Analysis {
        meta,
        thumbnail_png: None,
    })
}

/// Liefert die String-Argumente (in Hochkommas) eines Header-Eintrags; verschachtelte
/// Listen werden zu ihrem ersten String zusammengefasst.
fn entity_args(text: &str, entity: &str) -> Option<Vec<String>> {
    let start = text.find(&format!("{entity}("))? + entity.len() + 1;
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut current: Option<String> = None;
    let mut in_str = false;
    let mut chars = text[start..].chars().peekable();
    let mut pending: Option<String> = None;
    while let Some(c) = chars.next() {
        if in_str {
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    current.get_or_insert_with(String::new).push('\'');
                } else {
                    in_str = false;
                    if pending.is_none() {
                        pending = current.take();
                    }
                    current = None;
                }
            } else {
                current.get_or_insert_with(String::new).push(c);
            }
            continue;
        }
        match c {
            '\'' => {
                in_str = true;
                current = Some(String::new());
            }
            '(' => depth += 1,
            ')' if depth == 0 => {
                args.push(pending.take().unwrap_or_default());
                return Some(args);
            }
            ')' => depth -= 1,
            ',' if depth == 0 => args.push(pending.take().unwrap_or_default()),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_header() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("h.step");
        std::fs::write(
            &p,
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Halterung f''ür Kamera'),'2;1');\n\
             FILE_NAME('Halterung.step','2026-12-10T10:00:00',('Anna'),(''),'ST-DEVELOPER','Fusion 360','');\n\
             FILE_SCHEMA(('AP214'));\nENDSEC;\nDATA;\n",
        )
        .unwrap();
        let a = analyze(&p).unwrap();
        assert_eq!(a.meta["step_name"], "Halterung.step");
        assert_eq!(a.meta["step_system"], "Fusion 360");
        assert_eq!(a.meta["step_description"], "Halterung f'ür Kamera");
    }

    #[test]
    fn missing_header_gives_empty_meta() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.stp");
        std::fs::write(&p, "kein step").unwrap();
        assert!(analyze(&p).unwrap().meta.is_empty());
    }
}
