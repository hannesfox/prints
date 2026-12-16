//! Namens-/Datumslogik und Sanitizing (CLAUDE.md 8.8).

use std::path::{Component, Path};

use chrono::NaiveDate;

/// Maximale Länge eines Projektordnernamens in Zeichen.
pub const MAX_FOLDER_CHARS: usize = 100;

const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Macht einen Namen für alle Dateisysteme (v. a. Windows) gültig.
/// Unicode (Umlaute) bleibt erhalten.
pub fn sanitize(name: &str) -> String {
    let replaced: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    // Führende Punkte/Tilden würden den Ordner verstecken bzw. für die
    // Überwachung unsichtbar machen (siehe `formats::is_ignored_name`).
    let mut out = replaced
        .trim_end_matches(['.', ' '])
        .trim_start_matches(|c: char| c == '.' || c == '~' || c.is_whitespace())
        .to_string();
    if out.is_empty() {
        out = "Projekt".to_string();
    }
    // Reservierte Gerätenamen – auch mit Endung („CON.txt“) problematisch.
    let base = out.split('.').next().unwrap_or("").trim_end();
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(base)) {
        out.push('_');
    }
    // Endungen, die die Überwachung als Temp-Datei überspringt.
    let lower = out.to_lowercase();
    if [".tmp", ".part", ".icloud"]
        .iter()
        .any(|e| lower.ends_with(e))
    {
        out.push('_');
    }
    out
}

/// Ist `name` genau ein gewöhnlicher Ordner-/Dateiname (kein `..`, kein
/// Trenner, kein Laufwerk)? Schützt davor, dass Namen aus einer fremden oder
/// manipulierten `library.db` Pfade außerhalb der Bibliothek ergeben.
pub fn is_safe_component(name: &str) -> bool {
    if name.is_empty() || name.contains(['/', '\0']) {
        return false;
    }
    let mut parts = Path::new(name).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    )
}

/// Relativer Pfad innerhalb eines Projekts (Teile mit `/` getrennt).
pub fn is_safe_relative_path(path: &str) -> bool {
    path.split('/').all(is_safe_component)
}

/// Vergleich, wie ihn macOS/Windows-Dateisysteme meist machen.
pub fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Kürzt auf höchstens `max` Zeichen (nicht Bytes) und entfernt danach
/// wieder Punkte/Leerzeichen am Ende.
fn truncate_chars(s: &str, max: usize) -> String {
    let cut: String = s.chars().take(max).collect();
    let trimmed = cut.trim_end_matches(['.', ' ']);
    if trimmed.is_empty() {
        "Projekt".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Ordnername `<Stamm>_<JJJJ-MM-TT>` bzw. mit Suffix `_2`, `_3`, … bei Konflikten.
/// `taken` prüft (case-insensitive), ob ein Name schon vergeben ist.
pub fn project_folder_name(stem: &str, date: NaiveDate, taken: impl Fn(&str) -> bool) -> String {
    let date = date.format("%Y-%m-%d").to_string();
    let clean = sanitize(stem);
    let mut n = 1u32;
    loop {
        let suffix = if n == 1 {
            format!("_{date}")
        } else {
            format!("_{date}_{n}")
        };
        let room = MAX_FOLDER_CHARS.saturating_sub(suffix.chars().count());
        let candidate = format!("{}{suffix}", truncate_chars(&clean, room));
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    #[test]
    fn replaces_forbidden_characters() {
        assert_eq!(sanitize(r#"a<b>c:d"e/f\g|h?i*j"#), "a_b_c_d_e_f_g_h_i_j");
        assert_eq!(sanitize("tab\there\u{7}"), "tab_here_");
    }

    #[test]
    fn trims_trailing_dots_and_spaces() {
        assert_eq!(sanitize("Halter. . "), "Halter");
        assert_eq!(sanitize("  Halter"), "Halter");
        assert_eq!(sanitize("..."), "Projekt");
        assert_eq!(sanitize(""), "Projekt");
    }

    #[test]
    fn leading_dots_and_tildes_are_removed() {
        assert_eq!(sanitize(".versteckt"), "versteckt");
        assert_eq!(sanitize(" ..~test"), "test");
        assert_eq!(sanitize("~$Kopie"), "$Kopie");
        assert_eq!(sanitize(".."), "Projekt");
        assert_eq!(sanitize("a.b"), "a.b");
    }

    #[test]
    fn temp_like_endings_get_suffix() {
        assert_eq!(sanitize("Halter.tmp"), "Halter.tmp_");
        assert_eq!(sanitize("x.PART"), "x.PART_");
        assert_eq!(sanitize("y.icloud"), "y.icloud_");
        assert_eq!(sanitize("tmp"), "tmp");
    }

    #[test]
    fn sanitized_names_are_never_ignored_by_watcher() {
        for n in [".a", "~b", "c.tmp", " .d.part", "...", "~", "e.icloud"] {
            let s = sanitize(n);
            assert!(!crate::formats::is_ignored_name(&s), "{n} → {s}");
            assert!(is_safe_component(&s), "{n} → {s}");
        }
    }

    #[test]
    fn safe_component_rejects_traversal() {
        assert!(is_safe_component("Benchy_2026-12-10"));
        assert!(is_safe_component("Größe ü"));
        assert!(is_safe_component("a..b"));
        for bad in ["", ".", "..", "a/b", "/etc", "../x", "a\0b"] {
            assert!(!is_safe_component(bad), "{bad:?}");
        }
        #[cfg(windows)]
        for bad in ["C:", "C:x", "a\\b", "\\\\server\\share"] {
            assert!(!is_safe_component(bad), "{bad:?}");
        }
    }

    #[test]
    fn safe_relative_path() {
        assert!(is_safe_relative_path("Benchy.3mf"));
        assert!(is_safe_relative_path("Teile/Rumpf.stl"));
        for bad in [
            "",
            "../x.stl",
            "a/../../x.stl",
            "/abs.stl",
            "a//b.stl",
            "a/./b.stl",
        ] {
            assert!(!is_safe_relative_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn reserved_names_get_suffix() {
        assert_eq!(sanitize("CON"), "CON_");
        assert_eq!(sanitize("lpt1"), "lpt1_");
        assert_eq!(sanitize("nul.stl"), "nul.stl_");
        assert_eq!(sanitize("CONSOLE"), "CONSOLE");
        assert_eq!(sanitize("COM10"), "COM10");
    }

    #[test]
    fn keeps_unicode() {
        assert_eq!(
            sanitize("Größenänderung Überhang"),
            "Größenänderung Überhang"
        );
        assert_eq!(sanitize("工具架"), "工具架");
    }

    #[test]
    fn folder_name_with_date_and_conflicts() {
        assert_eq!(
            project_folder_name("Benchy", day(), |_| false),
            "Benchy_2026-12-10"
        );
        let taken = ["benchy_2026-12-10", "BENCHY_2026-12-10_2"];
        let name = project_folder_name("Benchy", day(), |n| {
            taken.iter().any(|t| eq_ignore_case(t, n))
        });
        assert_eq!(name, "Benchy_2026-12-10_3");
    }

    #[test]
    fn folder_name_is_limited_to_100_chars() {
        let long = "ä".repeat(150);
        let name = project_folder_name(&long, day(), |_| false);
        assert_eq!(name.chars().count(), MAX_FOLDER_CHARS);
        assert!(name.ends_with("_2026-12-10"));

        let name = project_folder_name(&long, day(), |n| n.ends_with("_2026-12-10"));
        assert_eq!(name.chars().count(), MAX_FOLDER_CHARS);
        assert!(name.ends_with("_2026-12-10_2"));
    }

    #[test]
    fn case_insensitive_compare() {
        assert!(eq_ignore_case("ÄRGER.stl", "ärger.STL"));
        assert!(!eq_ignore_case("a.stl", "b.stl"));
    }
}
