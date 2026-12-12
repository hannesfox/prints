//! PrusaSlicer 3.0 (macOS) verdirbt Nicht-ASCII-Zeichen in Pfaden, die per
//! `--single-instance` an eine laufende Instanz gehen: Die UTF-8-Bytes werden
//! dort als MacRoman gelesen („Würfel“ → „W√ºrfel“), die Datei wird nicht
//! gefunden und Prusa bleibt leer. Ausgleich: den Pfad in MacRoman kodiert
//! übergeben, dann kommt er nach der Fehldeutung richtig an.
//! Getestet mit PrusaSlicer 3.0.0-alpha15 (2026-12-12). Reine Logik, überall testbar.

use std::ffi::OsString;
use std::path::Path;

/// Hauptversion aus einer Versionskennung wie „PrusaSlicer-3.0.0-alpha15“ oder „2.9.2“.
pub fn major_version(version: &str) -> Option<u32> {
    let start = version.find(|c: char| c.is_ascii_digit())?;
    version[start..]
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// Braucht diese Prusa-Version den Ausgleich? Ab 3.0; unbekannte Version → ja
/// (die einzige Version mit dem Zwei-Schritt-Start, die wir kennen, ist 3.0).
pub fn needs_workaround(version: Option<&str>) -> bool {
    version.and_then(major_version).is_none_or(|m| m >= 3)
}

/// Fügt zerlegte Zeichen (Basis + Akzent) zusammen, soweit MacRoman sie kennt.
fn compose(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if let Some(prev) = out.chars().last() {
            if let Some(&(_, _, composed)) = COMPOSE
                .iter()
                .find(|(base, mark, _)| *base == prev && *mark == c)
            {
                out.pop();
                out.push(composed);
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Kodiert einen Text in MacRoman. Fehler = erstes nicht darstellbares Zeichen.
pub fn macroman_bytes(s: &str) -> Result<Vec<u8>, char> {
    compose(s)
        .chars()
        .map(|c| {
            if c.is_ascii() {
                Ok(c as u8)
            } else {
                HIGH.iter()
                    .position(|&h| h == c)
                    // Index < 128, passt also in ein Byte
                    .map(|i| 0x80 + i as u8)
                    .ok_or(c)
            }
        })
        .collect()
}

/// Argument für `--single-instance`, das PrusaSlicer 3.0 als `path` liest.
/// Fehler = Zeichen im Pfad, das sich so nicht übergeben lässt.
pub fn forward_arg(path: &Path) -> Result<OsString, char> {
    let Some(s) = path.to_str() else {
        return Ok(path.as_os_str().to_os_string());
    };
    if s.is_ascii() {
        return Ok(path.as_os_str().to_os_string());
    }
    let bytes = macroman_bytes(s)?;
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        // Nur unter macOS relevant; anderswo unverändert lassen.
        let _ = bytes;
        Ok(path.as_os_str().to_os_string())
    }
}

/// Zeichen 0x80–0xFF der Kodierung MacRoman (Index = Byte − 0x80).
const HIGH: [char; 128] = [
    '\u{00C4}', '\u{00C5}', '\u{00C7}', '\u{00C9}', '\u{00D1}', '\u{00D6}', '\u{00DC}', '\u{00E1}',
    '\u{00E0}', '\u{00E2}', '\u{00E4}', '\u{00E3}', '\u{00E5}', '\u{00E7}', '\u{00E9}', '\u{00E8}',
    '\u{00EA}', '\u{00EB}', '\u{00ED}', '\u{00EC}', '\u{00EE}', '\u{00EF}', '\u{00F1}', '\u{00F3}',
    '\u{00F2}', '\u{00F4}', '\u{00F6}', '\u{00F5}', '\u{00FA}', '\u{00F9}', '\u{00FB}', '\u{00FC}',
    '\u{2020}', '\u{00B0}', '\u{00A2}', '\u{00A3}', '\u{00A7}', '\u{2022}', '\u{00B6}', '\u{00DF}',
    '\u{00AE}', '\u{00A9}', '\u{2122}', '\u{00B4}', '\u{00A8}', '\u{2260}', '\u{00C6}', '\u{00D8}',
    '\u{221E}', '\u{00B1}', '\u{2264}', '\u{2265}', '\u{00A5}', '\u{00B5}', '\u{2202}', '\u{2211}',
    '\u{220F}', '\u{03C0}', '\u{222B}', '\u{00AA}', '\u{00BA}', '\u{03A9}', '\u{00E6}', '\u{00F8}',
    '\u{00BF}', '\u{00A1}', '\u{00AC}', '\u{221A}', '\u{0192}', '\u{2248}', '\u{2206}', '\u{00AB}',
    '\u{00BB}', '\u{2026}', '\u{00A0}', '\u{00C0}', '\u{00C3}', '\u{00D5}', '\u{0152}', '\u{0153}',
    '\u{2013}', '\u{2014}', '\u{201C}', '\u{201D}', '\u{2018}', '\u{2019}', '\u{00F7}', '\u{25CA}',
    '\u{00FF}', '\u{0178}', '\u{2044}', '\u{20AC}', '\u{2039}', '\u{203A}', '\u{FB01}', '\u{FB02}',
    '\u{2021}', '\u{00B7}', '\u{201A}', '\u{201E}', '\u{2030}', '\u{00C2}', '\u{00CA}', '\u{00C1}',
    '\u{00CB}', '\u{00C8}', '\u{00CD}', '\u{00CE}', '\u{00CF}', '\u{00CC}', '\u{00D3}', '\u{00D4}',
    '\u{F8FF}', '\u{00D2}', '\u{00DA}', '\u{00DB}', '\u{00D9}', '\u{0131}', '\u{02C6}', '\u{02DC}',
    '\u{00AF}', '\u{02D8}', '\u{02D9}', '\u{02DA}', '\u{00B8}', '\u{02DD}', '\u{02DB}', '\u{02C7}',
];

/// Zerlegte Formen (Basis + Akzent → Zeichen) der MacRoman-Zeichen,
/// z. B. „u“ + U+0308 → „ü“ (macOS-Dateinamen sind oft so zerlegt).
const COMPOSE: [(char, char, char); 53] = [
    ('A', '\u{0308}', '\u{00C4}'),
    ('A', '\u{030A}', '\u{00C5}'),
    ('C', '\u{0327}', '\u{00C7}'),
    ('E', '\u{0301}', '\u{00C9}'),
    ('N', '\u{0303}', '\u{00D1}'),
    ('O', '\u{0308}', '\u{00D6}'),
    ('U', '\u{0308}', '\u{00DC}'),
    ('a', '\u{0301}', '\u{00E1}'),
    ('a', '\u{0300}', '\u{00E0}'),
    ('a', '\u{0302}', '\u{00E2}'),
    ('a', '\u{0308}', '\u{00E4}'),
    ('a', '\u{0303}', '\u{00E3}'),
    ('a', '\u{030A}', '\u{00E5}'),
    ('c', '\u{0327}', '\u{00E7}'),
    ('e', '\u{0301}', '\u{00E9}'),
    ('e', '\u{0300}', '\u{00E8}'),
    ('e', '\u{0302}', '\u{00EA}'),
    ('e', '\u{0308}', '\u{00EB}'),
    ('i', '\u{0301}', '\u{00ED}'),
    ('i', '\u{0300}', '\u{00EC}'),
    ('i', '\u{0302}', '\u{00EE}'),
    ('i', '\u{0308}', '\u{00EF}'),
    ('n', '\u{0303}', '\u{00F1}'),
    ('o', '\u{0301}', '\u{00F3}'),
    ('o', '\u{0300}', '\u{00F2}'),
    ('o', '\u{0302}', '\u{00F4}'),
    ('o', '\u{0308}', '\u{00F6}'),
    ('o', '\u{0303}', '\u{00F5}'),
    ('u', '\u{0301}', '\u{00FA}'),
    ('u', '\u{0300}', '\u{00F9}'),
    ('u', '\u{0302}', '\u{00FB}'),
    ('u', '\u{0308}', '\u{00FC}'),
    ('=', '\u{0338}', '\u{2260}'),
    ('A', '\u{0300}', '\u{00C0}'),
    ('A', '\u{0303}', '\u{00C3}'),
    ('O', '\u{0303}', '\u{00D5}'),
    ('y', '\u{0308}', '\u{00FF}'),
    ('Y', '\u{0308}', '\u{0178}'),
    ('A', '\u{0302}', '\u{00C2}'),
    ('E', '\u{0302}', '\u{00CA}'),
    ('A', '\u{0301}', '\u{00C1}'),
    ('E', '\u{0308}', '\u{00CB}'),
    ('E', '\u{0300}', '\u{00C8}'),
    ('I', '\u{0301}', '\u{00CD}'),
    ('I', '\u{0302}', '\u{00CE}'),
    ('I', '\u{0308}', '\u{00CF}'),
    ('I', '\u{0300}', '\u{00CC}'),
    ('O', '\u{0301}', '\u{00D3}'),
    ('O', '\u{0302}', '\u{00D4}'),
    ('O', '\u{0300}', '\u{00D2}'),
    ('U', '\u{0301}', '\u{00DA}'),
    ('U', '\u{0302}', '\u{00DB}'),
    ('U', '\u{0300}', '\u{00D9}'),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(major_version("PrusaSlicer-3.0.0-alpha15"), Some(3));
        assert_eq!(
            major_version("PrusaSlicer PrusaSlicer-3.0.0-alpha15"),
            Some(3)
        );
        assert_eq!(major_version("2.9.2"), Some(2));
        assert_eq!(major_version("PrusaSlicer"), None);
        assert!(needs_workaround(Some("PrusaSlicer-3.0.0-alpha15")));
        assert!(needs_workaround(None));
        assert!(!needs_workaround(Some("2.9.2")));
    }

    #[test]
    fn ascii_stays_unchanged() {
        assert_eq!(
            macroman_bytes("Benchy_2026-12-10/Benchy.3mf").unwrap(),
            b"Benchy_2026-12-10/Benchy.3mf"
        );
        assert_eq!(
            forward_arg(Path::new("/lib/A/Teil.stl")).unwrap(),
            OsString::from("/lib/A/Teil.stl")
        );
    }

    #[test]
    fn umlauts_become_macroman() {
        // ü = 0x9F, Ä = 0x80, ß = 0xA7, é = 0x8E, € = 0xDB
        assert_eq!(macroman_bytes("Würfel").unwrap(), b"W\x9Frfel");
        assert_eq!(macroman_bytes("Äß é €").unwrap(), b"\x80\xA7 \x8E \xDB");
    }

    #[test]
    fn decomposed_umlauts_are_composed_first() {
        // macOS speichert Namen oft zerlegt: „u“ + U+0308
        assert_eq!(macroman_bytes("Wu\u{308}rfel").unwrap(), b"W\x9Frfel");
    }

    #[test]
    fn unsupported_characters_are_reported() {
        assert_eq!(macroman_bytes("Teil_ł.stl"), Err('ł'));
        assert_eq!(macroman_bytes("模型.3mf"), Err('模'));
    }

    #[cfg(unix)]
    #[test]
    fn forward_arg_has_macroman_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let arg = forward_arg(Path::new("/lib/Würfel_2026-12-12/Würfel.3mf")).unwrap();
        assert_eq!(arg.as_bytes(), b"/lib/W\x9Frfel_2026-12-12/W\x9Frfel.3mf");
    }
}
