//! 3MF (ZIP-Archiv): Vorschaubild + Metadaten (CLAUDE.md 10.1). Best effort –
//! fehlende oder kaputte Teile werden ignoriert. Einträge werden einzeln und
//! gestreamt gelesen, große Modelle nie komplett in den Speicher.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::ZipArchive;

use super::weight::PrintSettings;
use super::Analysis;

/// Größere Vorschaubilder ignorieren (Schutz vor kaputten/manipulierten Dateien).
const MAX_THUMBNAIL_BYTES: u64 = 10 * 1024 * 1024;
/// Größere Konfigurationsdateien nicht lesen.
const MAX_CONFIG_BYTES: u64 = 20 * 1024 * 1024;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

pub fn analyze(path: &Path) -> std::io::Result<Analysis> {
    let file = BufReader::new(File::open(path)?);
    let mut zip = ZipArchive::new(file).map_err(std::io::Error::other)?;
    let thumbnail_png = find_thumbnail(&mut zip);
    let mut meta = BTreeMap::new();
    read_meta(&mut zip, &mut meta);
    if !meta.contains_key("weight_g") {
        let settings = print_settings(&mut zip);
        // Nur schätzen, wenn die Einstellungen da sind; Fehler in der Geometrie ignorieren.
        let grams = settings.and_then(|s| s.estimate(&super::threemf_mesh::extract(path).ok()?));
        if let Some(g) = grams {
            meta.insert("weight_est_g".into(), format!("{g:.2}"));
        }
    }
    Ok(Analysis {
        meta,
        thumbnail_png,
    })
}

fn entry_names<R: Read + Seek>(zip: &ZipArchive<R>) -> Vec<String> {
    zip.file_names()
        .filter_map(Result::ok)
        .map(|n| n.into_owned())
        .collect()
}

fn read_entry<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str, max: u64) -> Option<Vec<u8>> {
    let mut entry = zip.by_name(name.trim_start_matches('/')).ok()?;
    if entry.size() > max {
        return None;
    }
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.by_ref().take(max).read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn read_png<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str) -> Option<Vec<u8>> {
    read_entry(zip, name, MAX_THUMBNAIL_BYTES).filter(|b| b.starts_with(PNG_SIGNATURE))
}

/// Reihenfolge: plate_1.png (Bambu/Orca) → thumbnail.png (Prusa/Standard) →
/// Beziehung aus `_rels/.rels`. `top_*`/`pick_*` sind technische Bilder.
fn find_thumbnail<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Option<Vec<u8>> {
    let names = entry_names(zip);
    let find = |wanted: &str| {
        names
            .iter()
            .find(|n| n.eq_ignore_ascii_case(wanted))
            .cloned()
    };
    for wanted in ["Metadata/plate_1.png", "Metadata/thumbnail.png"] {
        if let Some(name) = find(wanted) {
            if let Some(png) = read_png(zip, &name) {
                return Some(png);
            }
        }
    }
    let rels = read_entry(zip, "_rels/.rels", MAX_CONFIG_BYTES)?;
    let target = thumbnail_relationship(&rels)?;
    let name = find(target.trim_start_matches('/'))?;
    read_png(zip, &name)
}

fn attr(e: &BytesStart<'_>, key: &str) -> Option<String> {
    let a = e.try_get_attribute(key).ok()??;
    let raw = a.value.as_ref();
    Some(
        quick_xml::escape::unescape(raw)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| raw.to_string()),
    )
}

fn thumbnail_relationship(xml: &[u8]) -> Option<String> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf).ok()? {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == "Relationship" => {
                let ty = attr(&e, "Type").unwrap_or_default();
                if ty.ends_with("/metadata/thumbnail") {
                    return attr(&e, "Target");
                }
            }
            Event::Eof => return None,
            _ => {}
        }
        buf.clear();
    }
}

fn print_settings<R: Read + Seek>(zip: &mut ZipArchive<R>) -> Option<PrintSettings> {
    if let Some(json) = read_entry(zip, "Metadata/project_settings.config", MAX_CONFIG_BYTES) {
        return PrintSettings::from_bambu(&json);
    }
    let text = read_entry(zip, "Metadata/Slic3r_PE.config", MAX_CONFIG_BYTES)?;
    PrintSettings::from_prusa(&String::from_utf8_lossy(&text))
}

fn read_meta<R: Read + Seek>(zip: &mut ZipArchive<R>, meta: &mut BTreeMap<String, String>) {
    let names = entry_names(zip);
    let plates_png = names
        .iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("metadata/plate_") && l.ends_with(".png") && !l.contains("_small")
        })
        .count();

    // 3D/3dmodel.model: Titel, Designer, Anwendung (nur Kopf bis <resources>).
    if let Some(model) = names
        .iter()
        .find(|n| n.eq_ignore_ascii_case("3D/3dmodel.model"))
        .cloned()
    {
        if let Ok(entry) = zip.by_name(&model) {
            // Kopf begrenzt lesen: ein präparierter Riesen-Text würde sonst
            // komplett im Speicher landen.
            model_metadata(BufReader::new(entry.take(MAX_CONFIG_BYTES)), meta);
        }
    }
    // Bambu Studio / OrcaSlicer
    if let Some(xml) = read_entry(zip, "Metadata/slice_info.config", MAX_CONFIG_BYTES) {
        slice_info(&xml, meta);
    }
    if let Some(json) = read_entry(zip, "Metadata/project_settings.config", MAX_CONFIG_BYTES) {
        project_settings(&json, meta);
    }
    // PrusaSlicer
    if let Some(text) = read_entry(zip, "Metadata/Slic3r_PE.config", MAX_CONFIG_BYTES) {
        prusa_config(&String::from_utf8_lossy(&text), meta);
    }
    if !meta.contains_key("plates") && plates_png > 0 {
        meta.insert("plates".into(), plates_png.to_string());
    }
}

/// Normalisiert „BambuStudio-01.09.07.52“ → „Bambu Studio“ usw.
pub fn slicer_name(application: &str) -> String {
    let l = application.to_ascii_lowercase();
    if l.contains("bambu") {
        "Bambu Studio".into()
    } else if l.contains("orca") {
        "OrcaSlicer".into()
    } else if l.contains("prusa") {
        "PrusaSlicer".into()
    } else if l.contains("superslicer") {
        "SuperSlicer".into()
    } else if l.contains("cura") {
        "Cura".into()
    } else {
        application
            .split('-')
            .next()
            .unwrap_or(application)
            .trim()
            .to_string()
    }
}

fn model_metadata(read: impl std::io::BufRead, meta: &mut BTreeMap<String, String>) {
    let mut reader = Reader::from_reader(read);
    let mut buf = Vec::new();
    let mut current: Option<String> = None;
    let mut text = String::new();
    loop {
        let ev = match reader.read_event_into(&mut buf) {
            Ok(ev) => ev,
            Err(_) => return,
        };
        match ev {
            Event::Start(e) if e.local_name().as_ref() == "resources" => return,
            Event::Start(e) if e.local_name().as_ref() == "metadata" => {
                current = attr(&e, "name");
                text.clear();
            }
            Event::Text(t) if current.is_some() => {
                text.push_str(t.as_ref());
            }
            Event::GeneralRef(r) if current.is_some() => {
                let entity = format!("&{};", AsRef::<str>::as_ref(&r));
                text.push_str(
                    &quick_xml::escape::unescape(&entity)
                        .map(|c| c.into_owned())
                        .unwrap_or(entity),
                );
            }
            Event::End(e) if e.local_name().as_ref() == "metadata" => {
                if let Some(name) = current.take() {
                    let value = text.trim().to_string();
                    if !value.is_empty() {
                        let key = match name.to_ascii_lowercase().as_str() {
                            "title" => Some("title"),
                            "designer" => Some("designer"),
                            "application" => Some("application"),
                            _ => None,
                        };
                        if let Some(key) = key {
                            if key == "application" {
                                meta.entry("slicer".into())
                                    .or_insert_with(|| slicer_name(&value));
                            } else {
                                meta.insert(key.into(), value);
                            }
                        }
                    }
                }
            }
            Event::Eof => return,
            _ => {}
        }
        buf.clear();
    }
}

/// Bambu/Orca `slice_info.config`: Druckzeit, Gewicht, Filament, Drucker – je Platte.
fn slice_info(xml: &[u8], meta: &mut BTreeMap<String, String>) {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut plates = 0u32;
    let mut seconds = 0f64;
    let mut weight = 0f64;
    let mut has_time = false;
    let mut has_weight = false;
    let mut filaments = BTreeSet::new();
    let mut printer_id = None;
    while let Ok(ev) = reader.read_event_into(&mut buf) {
        match ev {
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                "plate" => plates += 1,
                "metadata" => {
                    let key = attr(&e, "key").unwrap_or_default();
                    let value = attr(&e, "value").unwrap_or_default();
                    match key.as_str() {
                        "prediction" => {
                            if let Ok(v) = value.parse::<f64>() {
                                seconds += v;
                                has_time = true;
                            }
                        }
                        "weight" => {
                            if let Ok(v) = value.parse::<f64>() {
                                weight += v;
                                has_weight = true;
                            }
                        }
                        "printer_model_id" if !value.is_empty() => printer_id = Some(value),
                        _ => {}
                    }
                }
                "filament" => {
                    if let Some(t) = attr(&e, "type").filter(|t| !t.is_empty()) {
                        filaments.insert(t);
                    }
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    if plates > 0 {
        meta.insert("plates".into(), plates.to_string());
    }
    if has_time {
        meta.insert("print_time_s".into(), (seconds.round() as i64).to_string());
    }
    if has_weight {
        meta.insert("weight_g".into(), format!("{weight:.2}"));
    }
    if !filaments.is_empty() {
        meta.insert(
            "filament_type".into(),
            filaments.into_iter().collect::<Vec<_>>().join(", "),
        );
    }
    if let Some(id) = printer_id {
        meta.entry("printer".into()).or_insert(id);
    }
    meta.entry("slicer".into())
        .or_insert_with(|| "Bambu Studio".into());
}

/// Bambu/Orca `project_settings.config` (JSON).
fn project_settings(json: &[u8], meta: &mut BTreeMap<String, String>) {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(json) else {
        return;
    };
    if let Some(p) = v
        .get("printer_model")
        .and_then(|p| p.as_str())
        .filter(|p| !p.is_empty())
    {
        // Klartextname schlägt die interne ID aus slice_info.
        meta.insert("printer".into(), p.to_string());
    }
    if !meta.contains_key("filament_type") {
        let types: BTreeSet<String> = match v.get("filament_type") {
            Some(serde_json::Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(str::to_string)
                .collect(),
            Some(serde_json::Value::String(s)) => [s.clone()].into(),
            _ => BTreeSet::new(),
        };
        if !types.is_empty() {
            meta.insert(
                "filament_type".into(),
                types.into_iter().collect::<Vec<_>>().join(", "),
            );
        }
    }
}

/// PrusaSlicer `Slic3r_PE.config`: Zeilen `; key = value`.
fn prusa_config(text: &str, meta: &mut BTreeMap<String, String>) {
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix(';') else {
            continue;
        };
        if let Some((k, v)) = rest.split_once('=') {
            values.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let printer = values
        .get("printer_model")
        .filter(|v| !v.is_empty())
        .or_else(|| values.get("printer_settings_id"));
    if let Some(p) = printer.filter(|v| !v.is_empty()) {
        meta.entry("printer".into()).or_insert_with(|| p.clone());
    }
    if let Some(f) = values.get("filament_type").filter(|v| !v.is_empty()) {
        let types: BTreeSet<&str> = f
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        meta.entry("filament_type".into())
            .or_insert_with(|| types.into_iter().collect::<Vec<_>>().join(", "));
    }
    meta.entry("slicer".into())
        .or_insert_with(|| "PrusaSlicer".into());
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    /// Minimales gültiges PNG (1×1).
    pub const PNG_1X1: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    pub fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, data) in entries {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }

    fn model(app: &str, title: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
 <metadata name="Application">{app}</metadata>
 <metadata name="Title">{title}</metadata>
 <metadata name="Designer">Anna &amp; Ben</metadata>
 <resources><object id="1"><mesh/></object></resources>
</model>"#
        )
    }

    pub fn bambu_fixture(path: &Path) {
        let slice = br##"<?xml version="1.0" encoding="UTF-8"?>
<config>
  <header><header_item key="X-BBL-Client-Version" value="01.09.07.52"/></header>
  <plate>
    <metadata key="index" value="1"/>
    <metadata key="printer_model_id" value="C11"/>
    <metadata key="prediction" value="5025"/>
    <metadata key="weight" value="14.48"/>
    <filament id="1" type="PLA" color="#FFFFFF" used_m="4.8" used_g="14.48"/>
  </plate>
  <plate>
    <metadata key="index" value="2"/>
    <metadata key="prediction" value="1000"/>
    <metadata key="weight" value="2.02"/>
    <filament id="2" type="PETG" color="#000000" used_m="0.7" used_g="2.02"/>
  </plate>
</config>"##;
        let settings =
            br#"{"printer_model": "Bambu Lab X1 Carbon", "filament_type": ["PLA", "PETG"]}"#;
        write_zip(
            path,
            &[
                (
                    "3D/3dmodel.model",
                    model("BambuStudio-01.09.07.52", "3DBenchy").as_bytes(),
                ),
                ("Metadata/plate_1.png", PNG_1X1),
                ("Metadata/plate_2.png", PNG_1X1),
                ("Metadata/top_1.png", b"not used"),
                ("Metadata/pick_1.png", b"not used"),
                ("Metadata/slice_info.config", slice),
                ("Metadata/project_settings.config", settings),
            ],
        );
    }

    pub fn orca_fixture(path: &Path) {
        let slice = br#"<config><plate><metadata key="prediction" value="600"/><metadata key="weight" value="3"/><filament id="1" type="ASA"/></plate></config>"#;
        let settings = br#"{"printer_model": "Voron 2.4 350", "filament_type": ["ASA"]}"#;
        write_zip(
            path,
            &[
                (
                    "3D/3dmodel.model",
                    model("OrcaSlicer-2.1.1", "Halterung").as_bytes(),
                ),
                ("Metadata/plate_1.png", PNG_1X1),
                ("Metadata/slice_info.config", slice),
                ("Metadata/project_settings.config", settings),
            ],
        );
    }

    pub fn prusa_fixture(path: &Path) {
        let rels = br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
 <Relationship Target="/Metadata/thumbnail.png" Id="rel-2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/>
</Relationships>"#;
        let cfg = b"; generated by PrusaSlicer 2.7.1\n; printer_model = MK4\n; printer_settings_id = Original Prusa MK4 0.4 nozzle\n; filament_type = PETG;PETG\n";
        write_zip(
            path,
            &[
                ("_rels/.rels", rels),
                (
                    "3D/3dmodel.model",
                    model("PrusaSlicer-2.7.1+win64", "Clip").as_bytes(),
                ),
                ("Metadata/thumbnail.png", PNG_1X1),
                ("Metadata/Slic3r_PE.config", cfg),
            ],
        );
    }

    #[test]
    fn bambu_thumbnail_and_meta() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("b.3mf");
        bambu_fixture(&p);
        let a = analyze(&p).unwrap();
        assert_eq!(a.thumbnail_png.as_deref(), Some(PNG_1X1));
        let m = &a.meta;
        assert_eq!(m["print_time_s"], "6025");
        assert_eq!(m["weight_g"], "16.50");
        assert_eq!(m["filament_type"], "PETG, PLA");
        assert_eq!(m["printer"], "Bambu Lab X1 Carbon");
        assert_eq!(m["slicer"], "Bambu Studio");
        assert_eq!(m["plates"], "2");
        assert_eq!(m["title"], "3DBenchy");
        assert_eq!(m["designer"], "Anna & Ben");
    }

    #[test]
    fn orca_meta() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("o.3mf");
        orca_fixture(&p);
        let a = analyze(&p).unwrap();
        assert!(a.thumbnail_png.is_some());
        assert_eq!(a.meta["slicer"], "OrcaSlicer");
        assert_eq!(a.meta["printer"], "Voron 2.4 350");
        assert_eq!(a.meta["print_time_s"], "600");
        assert_eq!(a.meta["weight_g"], "3.00");
        assert_eq!(a.meta["plates"], "1");
    }

    #[test]
    fn prusa_thumbnail_via_rels_and_meta() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("p.3mf");
        prusa_fixture(&p);
        let a = analyze(&p).unwrap();
        assert_eq!(a.thumbnail_png.as_deref(), Some(PNG_1X1));
        assert_eq!(a.meta["slicer"], "PrusaSlicer");
        assert_eq!(a.meta["printer"], "MK4");
        assert_eq!(a.meta["filament_type"], "PETG");
        assert_eq!(a.meta["title"], "Clip");
        assert!(!a.meta.contains_key("print_time_s"));
    }

    #[test]
    fn thumbnail_only_from_rels_target() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.3mf");
        let rels = br#"<Relationships><Relationship Target="/Metadata/Vorschau.png" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/></Relationships>"#;
        write_zip(
            &p,
            &[
                ("_rels/.rels", rels),
                ("Metadata/Vorschau.png", PNG_1X1),
                ("Metadata/top_1.png", PNG_1X1),
            ],
        );
        assert_eq!(analyze(&p).unwrap().thumbnail_png.as_deref(), Some(PNG_1X1));
    }

    #[test]
    fn technical_images_and_non_png_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.3mf");
        write_zip(
            &p,
            &[
                ("Metadata/top_1.png", PNG_1X1),
                ("Metadata/pick_1.png", PNG_1X1),
                ("Metadata/thumbnail.png", b"kein png"),
            ],
        );
        let a = analyze(&p).unwrap();
        assert_eq!(a.thumbnail_png, None);
        assert!(a.meta.is_empty());
    }

    #[test]
    fn not_a_zip_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.3mf");
        std::fs::write(&p, b"kaputt").unwrap();
        assert!(analyze(&p).is_err());
    }
}
