//! Geometrie aus 3MF für den Viewer: im Backend statt im Browser gelesen
//! (große Modelle haben 80 MB XML und mehr; im Browser friert dabei die
//! Oberfläche ein). Ergebnis ist ein kompaktes Binärformat (siehe `encode`).
//!
//! Unterstützt: Netze, Komponenten (auch in anderen Modelldateien über
//! `p:path`, wie bei Bambu Studio/OrcaSlicer), Transformationen,
//! Basismaterial-/Farbgruppen, Platten (`Metadata/model_settings.config`) und
//! Filamentfarben je Objekt (Bambu/Orca).

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek};
use std::path::Path;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::ZipArchive;

const DEFAULT_MODEL: &str = "3D/3dmodel.model";
const MAX_DEPTH: usize = 16;
const MAX_CONFIG_BYTES: u64 = 20 * 1024 * 1024;

/// Obergrenzen gegen präparierte Dateien („Komponenten-Bombe“: jedes Objekt
/// verweist vielfach auf das nächste → exponentiell viele Dreiecke).
#[derive(Debug, Clone, Copy)]
struct Limits {
    /// Gelesene Punkte + Dreiecke über alle Modelldateien zusammen
    parsed_elements: usize,
    /// Ausgegebene Dreiecke über alle Netze zusammen
    output_triangles: usize,
    /// Platzierte Objekte (Build-Einträge + Komponenten)
    instances: usize,
}

const LIMITS: Limits = Limits {
    parsed_elements: 100_000_000,
    output_triangles: 40_000_000,
    instances: 200_000,
};

fn too_large(what: &str) -> io::Error {
    io::Error::other(format!("Modell zu groß ({what})"))
}

/// Ein Netz je Build-Eintrag (alle Komponenten zusammengeführt).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshOut {
    /// x, y, z je Punkt (mm, Z oben)
    pub positions: Vec<f32>,
    /// drei Indizes je Dreieck
    pub indices: Vec<u32>,
    /// Normalen je Punkt (leer = nicht berechnet, siehe [`crease_normals`])
    pub normals: Vec<f32>,
    pub color: Option<[f32; 3]>,
    pub plate: Option<u32>,
}

/// Ab diesem Winkel zwischen zwei Dreiecken gilt eine Kante als scharf.
pub const CREASE_DEG: f32 = 40.0;

/// Berechnet Normalen je Punkt, glättet aber nicht über scharfe Kanten:
/// Ein Punkt, an dem Dreiecke mit stark abweichender Richtung hängen, wird
/// aufgeteilt (wie `toCreasedNormals` in three.js, aber indiziert und ohne
/// Verdreifachung der Punkte). Ohne das bekommen flache Flächen von
/// Druckteilen Fächer-Schatten und Kanten wirken verwaschen.
pub fn crease_normals(mesh: &mut MeshOut, crease_deg: f32) {
    let cos_limit = crease_deg.to_radians().cos();
    let pos = &mesh.positions;
    let idx = &mesh.indices;
    let vcount = pos.len() / 3;
    let fcount = idx.len() / 3;
    let p = |i: u32| {
        let i = i as usize * 3;
        [pos[i], pos[i + 1], pos[i + 2]]
    };
    // Flächennormalen (Länge = doppelte Fläche, zum Gewichten)
    let mut face_n = Vec::with_capacity(fcount);
    for t in idx.as_chunks::<3>().0 {
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        face_n.push([
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]);
    }
    let unit = |n: [f32; 3]| {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l > 0. {
            [n[0] / l, n[1] / l, n[2] / l]
        } else {
            [0., 0., 0.]
        }
    };
    // Ecken je Punkt (CSR)
    let mut start = vec![0u32; vcount + 1];
    for &v in idx {
        start[v as usize + 1] += 1;
    }
    for i in 0..vcount {
        start[i + 1] += start[i];
    }
    let mut fill = start.clone();
    let mut corners = vec![0u32; idx.len()];
    for (c, &v) in idx.iter().enumerate() {
        corners[fill[v as usize] as usize] = c as u32;
        fill[v as usize] += 1;
    }

    let mut new_pos = Vec::with_capacity(pos.len() + pos.len() / 4);
    let mut new_nrm = Vec::with_capacity(pos.len() + pos.len() / 4);
    let mut new_idx = vec![0u32; idx.len()];
    let mut clusters: Vec<([f32; 3], u32)> = Vec::new();
    for v in 0..vcount {
        clusters.clear();
        let base = (new_pos.len() / 3) as u32;
        for &corner in &corners[start[v] as usize..start[v + 1] as usize] {
            let fnorm = face_n[corner as usize / 3];
            let fu = unit(fnorm);
            let hit = clusters.iter().position(|(acc, _)| {
                let a = unit(*acc);
                a[0] * fu[0] + a[1] * fu[1] + a[2] * fu[2] >= cos_limit || fu == [0., 0., 0.]
            });
            let k = match hit {
                Some(k) => k,
                None => {
                    clusters.push(([0.; 3], base + clusters.len() as u32));
                    clusters.len() - 1
                }
            };
            let acc = &mut clusters[k].0;
            for i in 0..3 {
                acc[i] += fnorm[i];
            }
            new_idx[corner as usize] = clusters[k].1;
        }
        let at = v * 3;
        for (acc, _) in &clusters {
            new_pos.extend_from_slice(&pos[at..at + 3]);
            let n = unit(*acc);
            new_nrm.extend_from_slice(&if n == [0., 0., 0.] { [0., 0., 1.] } else { n });
        }
    }
    mesh.positions = new_pos;
    mesh.normals = new_nrm;
    mesh.indices = new_idx;
}

/// Affine 3MF-Transformation (Zeilenvektor · M), 12 Werte wie im XML.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Transform([f32; 12]);

impl Transform {
    const IDENTITY: Self = Self([1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]);

    fn parse(s: Option<&str>) -> Self {
        let Some(s) = s else { return Self::IDENTITY };
        let v: Vec<f32> = s
            .split_ascii_whitespace()
            .filter_map(|x| x.parse().ok())
            .collect();
        match <[f32; 12]>::try_from(v) {
            Ok(m) => Self(m),
            Err(_) => Self::IDENTITY,
        }
    }

    fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        [
            p[0] * m[0] + p[1] * m[3] + p[2] * m[6] + m[9],
            p[0] * m[1] + p[1] * m[4] + p[2] * m[7] + m[10],
            p[0] * m[2] + p[1] * m[5] + p[2] * m[8] + m[11],
        ]
    }

    /// Erst `self`, dann `outer`.
    fn then(&self, outer: &Self) -> Self {
        let a = &self.0;
        let b = &outer.0;
        let mut r = [0f32; 12];
        for row in 0..4 {
            for col in 0..3 {
                let mut v = if row == 3 { b[9 + col] } else { 0. };
                for k in 0..3 {
                    v += a[row * 3 + k] * b[k * 3 + col];
                }
                r[row * 3 + col] = v;
            }
        }
        Self(r)
    }
}

#[derive(Debug, Default)]
struct Object {
    positions: Vec<f32>,
    indices: Vec<u32>,
    components: Vec<Component>,
    /// (Ressourcen-ID, Index) für die Farbe
    material: Option<(String, usize)>,
}

#[derive(Debug)]
struct Component {
    object_id: String,
    path: Option<String>,
    transform: Transform,
}

#[derive(Debug)]
struct Item {
    object_id: String,
    path: Option<String>,
    transform: Transform,
}

#[derive(Debug, Default)]
struct ModelFile {
    objects: HashMap<String, Object>,
    /// Ressourcen-ID → Farben (basematerials / colorgroup)
    colors: HashMap<String, Vec<[f32; 3]>>,
    items: Vec<Item>,
}

fn attrs(e: &BytesStart<'_>) -> HashMap<String, String> {
    e.attributes()
        .filter_map(Result::ok)
        .map(|a| {
            let raw: &str = a.value.as_ref();
            let value = quick_xml::escape::unescape(raw)
                .map(|c| c.into_owned())
                .unwrap_or_else(|_| raw.to_string());
            (a.key.local_name().as_ref().to_string(), value)
        })
        .collect()
}

/// „#RRGGBB“ oder „#RRGGBBAA“ → RGB 0..1 (sRGB).
pub fn parse_color(s: &str) -> Option<[f32; 3]> {
    let hex = s.trim().strip_prefix('#')?;
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some([
        f32::from(c(0)?) / 255.,
        f32::from(c(2)?) / 255.,
        f32::from(c(4)?) / 255.,
    ])
}

/// Liest eine Modelldatei gestreamt (Punkte und Dreiecke direkt in Vektoren).
/// `budget`: wie viele Punkte + Dreiecke noch gelesen werden dürfen.
fn parse_model(read: impl BufRead, budget: &mut usize) -> io::Result<ModelFile> {
    let mut reader = Reader::from_reader(read);
    let mut buf = Vec::new();
    let mut model = ModelFile::default();
    let mut current: Option<(String, Object)> = None;
    let mut color_group: Option<String> = None;
    let mut in_build = false;

    loop {
        let event = reader.read_event_into(&mut buf).map_err(io::Error::other)?;
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(event, Event::Empty(_));
                match e.local_name().as_ref() {
                    // Heiße Pfade: ohne Zwischenobjekte (Millionen Einträge).
                    "vertex" => {
                        if let Some((_, o)) = current.as_mut() {
                            let mut p = [0f32; 3];
                            for a in e.attributes().with_checks(false).flatten() {
                                let slot = match a.key.local_name().as_ref() {
                                    "x" => 0,
                                    "y" => 1,
                                    "z" => 2,
                                    _ => continue,
                                };
                                p[slot] = a.value.trim().parse().unwrap_or(0.);
                            }
                            *budget = budget.checked_sub(1).ok_or_else(|| too_large("Punkte"))?;
                            o.positions.extend(p);
                        }
                    }
                    "triangle" => {
                        if let Some((_, o)) = current.as_mut() {
                            let mut v = [u32::MAX; 3];
                            for a in e.attributes().with_checks(false).flatten() {
                                let slot = match a.key.local_name().as_ref() {
                                    "v1" => 0,
                                    "v2" => 1,
                                    "v3" => 2,
                                    _ => continue,
                                };
                                v[slot] = a.value.trim().parse().unwrap_or(u32::MAX);
                            }
                            if !v.contains(&u32::MAX) {
                                *budget =
                                    budget.checked_sub(1).ok_or_else(|| too_large("Dreiecke"))?;
                                o.indices.extend(v);
                            }
                        }
                    }
                    "object" => {
                        let a = attrs(e);
                        let id = a.get("id").cloned().unwrap_or_default();
                        let material = a.get("pid").map(|pid| {
                            let index = a.get("pindex").and_then(|v| v.parse().ok()).unwrap_or(0);
                            (pid.clone(), index)
                        });
                        let obj = Object {
                            material,
                            ..Default::default()
                        };
                        if empty {
                            model.objects.insert(id, obj);
                        } else {
                            current = Some((id, obj));
                        }
                    }
                    "component" => {
                        if let Some((_, o)) = current.as_mut() {
                            let a = attrs(e);
                            o.components.push(Component {
                                object_id: a.get("objectid").cloned().unwrap_or_default(),
                                path: a.get("path").cloned(),
                                transform: Transform::parse(a.get("transform").map(String::as_str)),
                            });
                        }
                    }
                    "basematerials" | "colorgroup" => {
                        let a = attrs(e);
                        if let Some(id) = a.get("id") {
                            model.colors.entry(id.clone()).or_default();
                            if !empty {
                                color_group = Some(id.clone());
                            }
                        }
                    }
                    "base" | "color" => {
                        if let Some(group) = &color_group {
                            let a = attrs(e);
                            let c = a
                                .get("displaycolor")
                                .or_else(|| a.get("color"))
                                .and_then(|c| parse_color(c))
                                .unwrap_or([0.66, 0.70, 0.74]);
                            model.colors.entry(group.clone()).or_default().push(c);
                        }
                    }
                    "build" => in_build = !empty,
                    "item" if in_build => {
                        let a = attrs(e);
                        model.items.push(Item {
                            object_id: a.get("objectid").cloned().unwrap_or_default(),
                            path: a.get("path").cloned(),
                            transform: Transform::parse(a.get("transform").map(String::as_str)),
                        });
                    }
                    _ => {}
                }
            }
            Event::End(ref e) => match e.local_name().as_ref() {
                "object" => {
                    if let Some((id, o)) = current.take() {
                        model.objects.insert(id, o);
                    }
                }
                "basematerials" | "colorgroup" => color_group = None,
                "build" => in_build = false,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(model)
}

fn normalize_path(p: &str) -> String {
    p.trim_start_matches('/').to_string()
}

/// Zielpfad des Hauptmodells laut `_rels/.rels`.
fn root_model_path<R: Read + Seek>(zip: &mut ZipArchive<R>) -> String {
    let Ok(entry) = zip.by_name("_rels/.rels") else {
        return DEFAULT_MODEL.into();
    };
    let mut reader = Reader::from_reader(BufReader::new(entry));
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e))
                if e.local_name().as_ref() == "Relationship" =>
            {
                let a = attrs(e);
                if a.get("Type").is_some_and(|t| t.ends_with("/3dmodel")) {
                    if let Some(t) = a.get("Target") {
                        return normalize_path(t);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => return DEFAULT_MODEL.into(),
            _ => {}
        }
        buf.clear();
    }
}

/// Modelldateien werden bei Bedarf geladen und gemerkt.
struct Loader<R: Read + Seek> {
    zip: ZipArchive<R>,
    files: HashMap<String, ModelFile>,
    limits: Limits,
    /// Noch erlaubte Punkte + Dreiecke beim Lesen
    parse_budget: usize,
    /// Bisher ausgegebene Dreiecke / platzierte Objekte
    triangles: usize,
    instances: usize,
}

impl<R: Read + Seek> Loader<R> {
    fn load(&mut self, path: &str) -> io::Result<()> {
        if self.files.contains_key(path) {
            return Ok(());
        }
        let model = match self.zip.by_name(path) {
            Ok(entry) => parse_model(
                BufReader::with_capacity(256 * 1024, entry),
                &mut self.parse_budget,
            )?,
            Err(_) => ModelFile::default(), // fehlende Teildatei → leer
        };
        self.files.insert(path.to_string(), model);
        Ok(())
    }

    /// Hängt das (transformierte) Objekt an `out` an.
    fn flatten(
        &mut self,
        path: &str,
        object_id: &str,
        transform: Transform,
        out: &mut MeshOut,
        depth: usize,
    ) -> io::Result<()> {
        if depth > MAX_DEPTH {
            return Ok(());
        }
        self.instances += 1;
        if self.instances > self.limits.instances {
            return Err(too_large("zu viele Objekte"));
        }
        self.load(path)?;
        let file = &self.files[path];
        let Some(obj) = file.objects.get(object_id) else {
            return Ok(());
        };
        if out.color.is_none() {
            if let Some((pid, idx)) = &obj.material {
                out.color = file.colors.get(pid).and_then(|c| c.get(*idx)).copied();
            }
        }
        if !obj.positions.is_empty() {
            self.triangles += obj.indices.len() / 3;
            if self.triangles > self.limits.output_triangles {
                return Err(too_large("zu viele Dreiecke"));
            }
            let base = (out.positions.len() / 3) as u32;
            let count = (obj.positions.len() / 3) as u32;
            out.positions.reserve(obj.positions.len());
            for p in obj.positions.as_chunks::<3>().0 {
                out.positions.extend(transform.apply([p[0], p[1], p[2]]));
            }
            out.indices.reserve(obj.indices.len());
            // Dreiecke mit ungültigen Indizes ganz verwerfen (nicht einzelne
            // Indizes, sonst verrutschen alle folgenden Dreiecke).
            for t in obj.indices.as_chunks::<3>().0 {
                if t.iter().all(|&i| i < count) {
                    out.indices.extend(t.iter().map(|i| i + base));
                }
            }
        }
        let components: Vec<(String, String, Transform)> = obj
            .components
            .iter()
            .map(|c| {
                (
                    c.path
                        .as_deref()
                        .map(normalize_path)
                        .unwrap_or_else(|| path.to_string()),
                    c.object_id.clone(),
                    c.transform,
                )
            })
            .collect();
        for (cpath, cid, ct) in components {
            self.flatten(&cpath, &cid, ct.then(&transform), out, depth + 1)?;
        }
        Ok(())
    }
}

/// Bambu/Orca: Platte und Extruder je Objekt-ID des Hauptmodells.
#[derive(Debug, Default)]
struct BambuSettings {
    plates_by_object: HashMap<String, Vec<u32>>,
    extruder_by_object: HashMap<String, usize>,
}

fn model_settings(xml: &[u8]) -> BambuSettings {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut s = BambuSettings::default();
    // Kontext: aktuelles <object id> bzw. <plate> mit plater_id, aktuelle Instanz
    let mut object: Option<String> = None;
    let mut plate: Option<u32> = None;
    let mut in_instance = false;
    let mut instance_object: Option<String> = None;
    let mut depth_in_object = 0usize;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.local_name().as_ref() {
                "object" => {
                    object = attrs(e).get("id").cloned();
                    depth_in_object = 0;
                }
                "plate" => plate = None,
                "model_instance" => {
                    in_instance = true;
                    instance_object = None;
                }
                _ => {
                    if object.is_some() {
                        depth_in_object += 1;
                    }
                }
            },
            Ok(Event::Empty(ref e)) if e.local_name().as_ref() == "metadata" => {
                let a = attrs(e);
                let key = a.get("key").map(String::as_str);
                let value = a.get("value");
                match (key, value) {
                    // nur die Extruder-Angabe direkt am Objekt, nicht an Teilen
                    (Some("extruder"), Some(v)) if depth_in_object == 0 => {
                        if let (Some(o), Ok(n)) = (&object, v.parse::<usize>()) {
                            s.extruder_by_object.insert(o.clone(), n);
                        }
                    }
                    (Some("plater_id"), Some(v)) => plate = v.parse().ok(),
                    (Some("object_id"), Some(v)) if in_instance => {
                        instance_object = Some(v.clone())
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => match e.local_name().as_ref() {
                "object" => object = None,
                "model_instance" => {
                    in_instance = false;
                    if let (Some(o), Some(p)) = (instance_object.take(), plate) {
                        s.plates_by_object.entry(o).or_default().push(p);
                    }
                }
                "plate" => plate = None,
                _ => {
                    if object.is_some() && depth_in_object > 0 {
                        depth_in_object -= 1;
                    }
                }
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    s
}

/// Filamentfarben aus `Metadata/project_settings.config` (JSON).
fn filament_colors(json: &[u8]) -> Vec<[f32; 3]> {
    serde_json::from_slice::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v.get("filament_colour").cloned())
        .and_then(|v| v.as_array().cloned())
        .map(|a| {
            a.iter()
                .filter_map(|c| c.as_str().and_then(parse_color))
                .collect()
        })
        .unwrap_or_default()
}

fn read_small<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str) -> Option<Vec<u8>> {
    let entry = zip.by_name(name).ok()?;
    if entry.size() > MAX_CONFIG_BYTES {
        return None;
    }
    let mut buf = Vec::new();
    entry.take(MAX_CONFIG_BYTES).read_to_end(&mut buf).ok()?;
    Some(buf)
}

/// Alle Build-Einträge als Netze.
pub fn extract(path: &Path) -> io::Result<Vec<MeshOut>> {
    let zip = ZipArchive::new(BufReader::new(File::open(path)?)).map_err(io::Error::other)?;
    extract_from(zip, LIMITS)
}

fn extract_from<R: Read + Seek>(
    mut zip: ZipArchive<R>,
    limits: Limits,
) -> io::Result<Vec<MeshOut>> {
    let root = root_model_path(&mut zip);
    let settings = read_small(&mut zip, "Metadata/model_settings.config")
        .map(|x| model_settings(&x))
        .unwrap_or_default();
    let filaments = read_small(&mut zip, "Metadata/project_settings.config")
        .map(|x| filament_colors(&x))
        .unwrap_or_default();

    let mut loader = Loader {
        zip,
        files: HashMap::new(),
        limits,
        parse_budget: limits.parsed_elements,
        triangles: 0,
        instances: 0,
    };
    loader.load(&root)?;
    let items: Vec<(String, String, Transform)> = loader.files[&root]
        .items
        .iter()
        .map(|i| {
            (
                i.path
                    .as_deref()
                    .map(normalize_path)
                    .unwrap_or_else(|| root.clone()),
                i.object_id.clone(),
                i.transform,
            )
        })
        .collect();

    let mut used: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::with_capacity(items.len());
    for (path, id, transform) in items {
        let mut mesh = MeshOut::default();
        loader.flatten(&path, &id, transform, &mut mesh, 0)?;
        if mesh.indices.is_empty() {
            continue;
        }
        if let Some(plates) = settings.plates_by_object.get(&id) {
            let n = used.entry(id.clone()).or_insert(0);
            mesh.plate = plates.get(*n).or(plates.last()).copied();
            *n += 1;
        }
        if let Some(ext) = settings.extruder_by_object.get(&id) {
            if let Some(c) = ext.checked_sub(1).and_then(|i| filaments.get(i)) {
                mesh.color = Some(*c);
            }
        }
        out.push(mesh);
    }
    Ok(out)
}

/// Binärformat (Little Endian, alles 4-Byte-ausgerichtet):
/// `"PVM2"`, u32 Anzahl; je Netz: u32 Punkte, u32 Indizes, i32 Platte (−1),
/// u32 Flags (Bit 0 Farbe, Bit 1 Normalen), f32 r, g, b, dann f32 Positionen
/// (3 je Punkt), ggf. f32 Normalen (3 je Punkt), u32 Indizes.
pub fn encode(meshes: &[MeshOut]) -> Vec<u8> {
    let size: usize = 8 + meshes
        .iter()
        .map(|m| 28 + (m.positions.len() + m.normals.len() + m.indices.len()) * 4)
        .sum::<usize>();
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"PVM2");
    out.extend_from_slice(&(meshes.len() as u32).to_le_bytes());
    for m in meshes {
        out.extend_from_slice(&((m.positions.len() / 3) as u32).to_le_bytes());
        out.extend_from_slice(&(m.indices.len() as u32).to_le_bytes());
        out.extend_from_slice(&m.plate.map_or(-1i32, |p| p as i32).to_le_bytes());
        let has_normals = !m.normals.is_empty() && m.normals.len() == m.positions.len();
        let flags = u32::from(m.color.is_some()) | (u32::from(has_normals) << 1);
        out.extend_from_slice(&flags.to_le_bytes());
        for c in m.color.unwrap_or([0.; 3]) {
            out.extend_from_slice(&c.to_le_bytes());
        }
        for p in &m.positions {
            out.extend_from_slice(&p.to_le_bytes());
        }
        if has_normals {
            for n in &m.normals {
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        for i in &m.indices {
            out.extend_from_slice(&i.to_le_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::write_zip;

    const TRI: &str = r#"<mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="10" y="0" z="0"/><vertex x="0" y="10" z="5"/></vertices><triangles><triangle v1="0" v2="1" v3="2"/></triangles></mesh>"#;

    #[test]
    fn simple_model_with_transform_and_material() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.3mf");
        let model = format!(
            r##"<?xml version="1.0"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
 <resources>
  <basematerials id="5"><base name="Rot" displaycolor="#FF0000FF"/><base name="Blau" displaycolor="#0000FF"/></basematerials>
  <object id="1" type="model" pid="5" pindex="1">{TRI}</object>
 </resources>
 <build><item objectid="1" transform="1 0 0 0 1 0 0 0 1 100 200 0"/></build>
</model>"##
        );
        write_zip(&p, &[("3D/3dmodel.model", model.as_bytes())]);
        let meshes = extract(&p).unwrap();
        assert_eq!(meshes.len(), 1);
        let m = &meshes[0];
        assert_eq!(
            m.positions,
            vec![100., 200., 0., 110., 200., 0., 100., 210., 5.]
        );
        assert_eq!(m.indices, vec![0, 1, 2]);
        assert_eq!(m.color, Some([0., 0., 1.]));
        assert_eq!(m.plate, None);
    }

    fn model_with(resources: &str, build: &str) -> String {
        format!(
            r#"<?xml version="1.0"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
 <resources>{resources}</resources>
 <build>{build}</build>
</model>"#
        )
    }

    fn zip_with_model(dir: &Path, model: &str) -> ZipArchive<File> {
        let p = dir.join("m.3mf");
        write_zip(&p, &[("3D/3dmodel.model", model.as_bytes())]);
        ZipArchive::new(File::open(&p).unwrap()).unwrap()
    }

    #[test]
    fn component_bomb_is_rejected_quickly() {
        // Objekt n verweist 10-mal auf Objekt n-1 → 10^10 Dreiecke ohne Grenze.
        let mut res = format!(r#"<object id="1" type="model">{TRI}</object>"#);
        for id in 2..=11 {
            let comps = format!(r#"<component objectid="{}"/>"#, id - 1).repeat(10);
            res.push_str(&format!(
                r#"<object id="{id}" type="model"><components>{comps}</components></object>"#
            ));
        }
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bomb.3mf");
        let model = model_with(&res, r#"<item objectid="11"/>"#);
        write_zip(&p, &[("3D/3dmodel.model", model.as_bytes())]);
        let started = std::time::Instant::now();
        let err = extract(&p).unwrap_err();
        assert!(err.to_string().contains("zu groß"), "{err}");
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn output_triangle_limit_applies_across_items() {
        let dir = tempfile::tempdir().unwrap();
        let res = format!(r#"<object id="1" type="model">{TRI}</object>"#);
        let zip = zip_with_model(
            dir.path(),
            &model_with(&res, &r#"<item objectid="1"/>"#.repeat(4)),
        );
        let limits = Limits {
            output_triangles: 3,
            ..LIMITS
        };
        assert!(extract_from(zip, limits).is_err());
        let zip = zip_with_model(
            dir.path(),
            &model_with(&res, &r#"<item objectid="1"/>"#.repeat(3)),
        );
        assert_eq!(extract_from(zip, limits).unwrap().len(), 3);
    }

    #[test]
    fn parse_limit_stops_huge_model_files() {
        let dir = tempfile::tempdir().unwrap();
        let res = format!(r#"<object id="1" type="model">{TRI}</object>"#);
        let model = model_with(&res, r#"<item objectid="1"/>"#);
        // TRI: 3 Punkte + 1 Dreieck = 4 Elemente
        let small = Limits {
            parsed_elements: 3,
            ..LIMITS
        };
        assert!(extract_from(zip_with_model(dir.path(), &model), small).is_err());
        let exact = Limits {
            parsed_elements: 4,
            ..LIMITS
        };
        assert!(extract_from(zip_with_model(dir.path(), &model), exact).is_ok());
    }

    #[test]
    fn invalid_triangle_is_dropped_without_shifting_others() {
        let dir = tempfile::tempdir().unwrap();
        let mesh = r#"<mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices><triangles><triangle v1="0" v2="1" v3="2"/><triangle v1="0" v2="1" v3="9"/><triangle v1="2" v2="1" v3="0"/></triangles></mesh>"#;
        let res = format!(r#"<object id="1" type="model">{mesh}</object>"#);
        let zip = zip_with_model(dir.path(), &model_with(&res, r#"<item objectid="1"/>"#));
        let meshes = extract_from(zip, LIMITS).unwrap();
        assert_eq!(meshes[0].indices, vec![0, 1, 2, 2, 1, 0]);
    }

    #[test]
    fn bambu_components_in_other_files_plates_and_filament_colors() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("b.3mf");
        let root = r#"<?xml version="1.0"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:p="http://schemas.microsoft.com/3dmanufacturing/production/2015/06">
 <resources>
  <object id="2" type="model"><components>
   <component p:path="/3D/Objects/object_1.model" objectid="1" transform="1 0 0 0 1 0 0 0 1 0 0 1"/>
  </components></object>
  <object id="4" type="model"><components>
   <component p:path="/3D/Objects/object_1.model" objectid="1"/>
  </components></object>
 </resources>
 <build>
  <item objectid="2" transform="2 0 0 0 2 0 0 0 2 0 0 0"/>
  <item objectid="4" transform="1 0 0 0 1 0 0 0 1 300 0 0"/>
 </build>
</model>"#;
        let part = format!(
            r#"<?xml version="1.0"?><model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><resources><object id="1" type="model">{TRI}</object></resources><build/></model>"#
        );
        let settings = r#"<?xml version="1.0"?>
<config>
  <object id="2"><metadata key="name" value="A"/><metadata key="extruder" value="2"/>
    <part id="1"><metadata key="extruder" value="1"/></part></object>
  <object id="4"><metadata key="extruder" value="1"/></object>
  <plate><metadata key="plater_id" value="1"/>
    <model_instance><metadata key="object_id" value="2"/><metadata key="instance_id" value="0"/></model_instance></plate>
  <plate><metadata key="plater_id" value="2"/>
    <model_instance><metadata key="object_id" value="4"/></model_instance></plate>
</config>"#;
        let project = br##"{"filament_colour": ["#FFFFFF", "#00FF00"]}"##;
        write_zip(
            &p,
            &[
                ("3D/3dmodel.model", root.as_bytes()),
                ("3D/Objects/object_1.model", part.as_bytes()),
                ("Metadata/model_settings.config", settings.as_bytes()),
                ("Metadata/project_settings.config", project),
            ],
        );
        let meshes = extract(&p).unwrap();
        assert_eq!(meshes.len(), 2);
        // Komponente (z + 1) dann Build-Eintrag (× 2)
        assert_eq!(meshes[0].positions[..3], [0., 0., 2.]);
        assert_eq!(meshes[0].positions[6..9], [0., 20., 12.]);
        assert_eq!(meshes[0].plate, Some(1));
        assert_eq!(meshes[0].color, Some([0., 1., 0.]));
        assert_eq!(meshes[1].positions[..3], [300., 0., 0.]);
        assert_eq!(meshes[1].plate, Some(2));
        assert_eq!(meshes[1].color, Some([1., 1., 1.]));
    }

    #[test]
    fn same_object_on_two_plates_is_distributed_in_order() {
        let s = model_settings(
            br#"<config>
  <plate><metadata key="plater_id" value="1"/><model_instance><metadata key="object_id" value="2"/></model_instance></plate>
  <plate><metadata key="plater_id" value="2"/><model_instance><metadata key="object_id" value="2"/></model_instance></plate>
</config>"#,
        );
        assert_eq!(s.plates_by_object["2"], vec![1, 2]);
    }

    #[test]
    fn invalid_indices_and_missing_parts_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("c.3mf");
        let model = r#"<model><resources>
 <object id="1"><mesh><vertices><vertex x="0" y="0" z="0"/></vertices><triangles><triangle v1="0" v2="5" v3="0"/></triangles></mesh></object>
 <object id="2"><components><component p:path="/3D/fehlt.model" objectid="1"/></components></object>
</resources><build><item objectid="1"/><item objectid="2"/><item objectid="99"/></build></model>"#;
        write_zip(&p, &[("3D/3dmodel.model", model.as_bytes())]);
        assert!(extract(&p).unwrap().is_empty());
    }

    #[test]
    fn transform_composition() {
        let scale = Transform([2., 0., 0., 0., 2., 0., 0., 0., 2., 0., 0., 0.]);
        let shift = Transform([1., 0., 0., 0., 1., 0., 0., 0., 1., 1., 2., 3.]);
        // erst verschieben, dann skalieren
        assert_eq!(shift.then(&scale).apply([0., 0., 0.]), [2., 4., 6.]);
        assert_eq!(scale.then(&shift).apply([1., 1., 1.]), [3., 4., 5.]);
    }

    /// Würfel mit geteilten Eckpunkten (8 Punkte, 12 Dreiecke).
    fn cube() -> MeshOut {
        let positions = (0..8)
            .flat_map(|i| [(i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32])
            .collect();
        let indices = vec![
            0, 2, 1, 1, 2, 3, // z = 0
            4, 5, 6, 5, 7, 6, // z = 1
            0, 1, 4, 1, 5, 4, // y = 0
            2, 6, 3, 3, 6, 7, // y = 1
            0, 4, 2, 2, 4, 6, // x = 0
            1, 3, 5, 3, 7, 5, // x = 1
        ];
        MeshOut {
            positions,
            indices,
            ..Default::default()
        }
    }

    #[test]
    fn crease_splits_sharp_corners_and_keeps_smooth_ones() {
        let mut m = cube();
        crease_normals(&mut m, CREASE_DEG);
        // jede Ecke gehört zu 3 Seiten → 24 Punkte, Normalen achsparallel
        assert_eq!(m.positions.len() / 3, 24);
        assert_eq!(m.normals.len(), m.positions.len());
        assert_eq!(m.indices.len(), 36);
        for n in m.normals.as_chunks::<3>().0 {
            let ones = n.iter().filter(|c| (c.abs() - 1.).abs() < 1e-6).count();
            assert_eq!(ones, 1, "{n:?}");
        }
        // Normale des Dreiecks zeigt wie die Punktnormale nach außen
        let t = &m.indices[6..9];
        assert!((m.normals[t[0] as usize * 3 + 2] - 1.).abs() < 1e-6);

        // Grenzwinkel über 90° → nichts wird geteilt, Normalen gemittelt
        let mut flat = cube();
        crease_normals(&mut flat, 120.);
        assert_eq!(flat.positions.len() / 3, 8);
    }

    #[test]
    fn encoding_layout() {
        let m = MeshOut {
            positions: vec![1., 2., 3.],
            indices: vec![0, 0, 0],
            normals: vec![0., 0., 1.],
            color: Some([1., 0., 0.]),
            plate: Some(2),
        };
        let b = encode(&[m]);
        assert_eq!(&b[..4], b"PVM2");
        assert_eq!(b.len(), 8 + 28 + 12 + 12 + 12);
        assert_eq!(u32::from_le_bytes(b[20..24].try_into().unwrap()), 0b11);
        assert_eq!(i32::from_le_bytes(b[16..20].try_into().unwrap()), 2);
        assert_eq!(b.len() % 4, 0);
    }
}

/// Manuelle Messung: `PV_3MF=/pfad/a.3mf cargo test --release threemf_bench -- --ignored --nocapture`
#[cfg(test)]
#[test]
#[ignore]
fn threemf_bench() {
    let Ok(paths) = std::env::var("PV_3MF") else {
        return;
    };
    for p in paths.split(':') {
        let t = std::time::Instant::now();
        let mut meshes = extract(Path::new(p)).unwrap();
        meshes
            .iter_mut()
            .for_each(|m| crease_normals(m, CREASE_DEG));
        let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        let bytes = encode(&meshes).len();
        println!(
            "{p}: {} Netze, {tris} Dreiecke, {} MB, {} ms, Platten {:?}",
            meshes.len(),
            bytes / 1_000_000,
            t.elapsed().as_millis(),
            meshes.iter().map(|m| m.plate).collect::<Vec<_>>()
        );
        let meta = super::threemf::analyze(Path::new(p)).unwrap().meta;
        println!("  {meta:?}");
    }
}
