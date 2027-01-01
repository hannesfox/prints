//! OBJ (Wavefront): Punkte und Flächen als ein Netz. Materialien (`.mtl`) und
//! Texturen werden ignoriert. Wie bei STL gilt: Millimeter, Z zeigt nach oben.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use super::threemf_mesh::MeshOut;
use super::Analysis;

/// Obergrenze für Punkte + Dreiecke (wie bei 3MF).
const MAX_ELEMENTS: usize = 40_000_000;

/// Ruft `vertex` je Punkt und `triangle` je Dreieck auf (0-basierte Indizes).
fn parse(
    path: &Path,
    mut vertex: impl FnMut([f32; 3]),
    mut triangle: impl FnMut([u32; 3]),
) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(1 << 20, File::open(path)?);
    let mut line = Vec::new();
    let (mut vertices, mut elements) = (0i64, 0usize);
    let mut face: Vec<u32> = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        // Kommentare oder Gruppennamen dürfen beliebig kodiert sein.
        let text = String::from_utf8_lossy(&line);
        let mut parts = text.split_ascii_whitespace();
        match parts.next() {
            Some("v") => {
                let mut v = [0f32; 3];
                for c in &mut v {
                    *c = parts
                        .next()
                        .and_then(|p| p.parse().ok())
                        .filter(|f: &f32| f.is_finite())
                        .ok_or_else(|| io::Error::other("OBJ: ungültiger Punkt"))?;
                }
                vertices += 1;
                elements += 1;
                vertex(v);
            }
            Some("f") => {
                face.clear();
                for p in parts {
                    // „12/3/4“ → 12; negative Indizes zählen vom Ende.
                    let i: i64 = p
                        .split('/')
                        .next()
                        .and_then(|i| i.parse().ok())
                        .unwrap_or(0);
                    let i = if i < 0 { vertices + i } else { i - 1 };
                    if (0..vertices).contains(&i) {
                        face.push(i as u32);
                    } else {
                        face.clear(); // ungültige Fläche als Ganzes verwerfen
                        break;
                    }
                }
                for k in 2..face.len() {
                    elements += 1;
                    triangle([face[0], face[k - 1], face[k]]);
                }
            }
            _ => {}
        }
        if elements > MAX_ELEMENTS {
            return Err(io::Error::other("Modell zu groß (OBJ)"));
        }
    }
}

pub fn extract(path: &Path) -> io::Result<Vec<MeshOut>> {
    let mut mesh = MeshOut::default();
    parse(
        path,
        |v| mesh.positions.extend_from_slice(&v),
        |t| mesh.indices.extend_from_slice(&t),
    )?;
    if mesh.indices.is_empty() {
        return Err(io::Error::other("OBJ enthält keine Flächen"));
    }
    Ok(vec![mesh])
}

pub fn analyze(path: &Path) -> io::Result<Analysis> {
    let (mut min, mut max) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    let mut count = 0u64;
    parse(
        path,
        |v| {
            for i in 0..3 {
                min[i] = min[i].min(v[i]);
                max[i] = max[i].max(v[i]);
            }
        },
        |_| count += 1,
    )?;
    let mut meta = BTreeMap::from([("triangles".to_string(), count.to_string())]);
    if count > 0 {
        for (i, key) in ["size_x_mm", "size_y_mm", "size_z_mm"].iter().enumerate() {
            meta.insert((*key).into(), format!("{:.2}", max[i] - min[i]));
        }
    }
    Ok(Analysis {
        meta,
        thumbnail_png: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quads_negative_indices_and_invalid_faces() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.obj");
        std::fs::write(
            &p,
            "# Kommentar\nmtllib x.mtl\nv 0 0 0 1 0 0\nv 10 0 0\nv 10 20 0\nv 0 20 5\n\
             vn 0 0 1\nf 1/1/1 2//1 3 4\nf -4 -3 -2\nf 1 2 99\n",
        )
        .unwrap();
        let m = extract(&p).unwrap().remove(0);
        assert_eq!(m.positions.len(), 12);
        assert_eq!(m.indices, [0, 1, 2, 0, 2, 3, 0, 1, 2]);
        let a = analyze(&p).unwrap();
        assert_eq!(a.meta["triangles"], "3");
        assert_eq!(a.meta["size_y_mm"], "20.00");

        std::fs::write(&p, "keine Geometrie").unwrap();
        assert!(extract(&p).is_err());
        assert_eq!(analyze(&p).unwrap().meta["triangles"], "0");
    }
}
