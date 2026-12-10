//! STL: Dreiecksanzahl und Bounding-Box (mm), ASCII und binär, gestreamt.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use super::Analysis;

pub fn analyze(path: &Path) -> std::io::Result<Analysis> {
    let mut reader = BufReader::new(File::open(path)?);
    let triangles = stl_io::create_stl_reader(&mut reader)?;
    let mut count = 0u64;
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for t in triangles {
        let t = t?;
        count += 1;
        for v in t.vertices {
            for i in 0..3 {
                min[i] = min[i].min(v.0[i]);
                max[i] = max[i].max(v.0[i]);
            }
        }
    }
    let mut meta = BTreeMap::new();
    meta.insert("triangles".into(), count.to_string());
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
    fn ascii_stl_bbox_and_count() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.stl");
        std::fs::write(
            &p,
            "solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 10 0 0\nvertex 0 20 5\nendloop\nendfacet\n\
             facet normal 0 0 1\nouter loop\nvertex -1 0 0\nvertex 0 0 0\nvertex 0 0 0\nendloop\nendfacet\nendsolid t\n",
        )
        .unwrap();
        let a = analyze(&p).unwrap();
        assert_eq!(a.meta["triangles"], "2");
        assert_eq!(a.meta["size_x_mm"], "11.00");
        assert_eq!(a.meta["size_y_mm"], "20.00");
        assert_eq!(a.meta["size_z_mm"], "5.00");
    }

    #[test]
    fn binary_stl() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("b.stl");
        let mut data = vec![0u8; 80];
        data.extend(1u32.to_le_bytes());
        data.extend([0u8; 12]); // Normale
        for v in [[0f32, 0., 0.], [2., 0., 0.], [0., 3., 4.]] {
            for c in v {
                data.extend(c.to_le_bytes());
            }
        }
        data.extend([0u8; 2]);
        std::fs::write(&p, data).unwrap();
        let a = analyze(&p).unwrap();
        assert_eq!(a.meta["triangles"], "1");
        assert_eq!(a.meta["size_z_mm"], "4.00");
    }
}
