//! Gewicht einer 3MF schätzen, wenn der Slicer keines gespeichert hat.
//!
//! PrusaSlicer schreibt Gewicht und Druckzeit nie in die 3MF, Bambu Studio und
//! OrcaSlicer nur nach dem Slicen. Wände, Deckschichten, Füllung und Dichte
//! stehen aber in den Einstellungen; zusammen mit der Form ergibt das eine
//! brauchbare Näherung. Stützen, Rand und Reinigungsturm fehlen darin.

use std::collections::BTreeMap;

use super::threemf_mesh::MeshOut;

/// Druckeinstellungen, soweit sie fürs Gewicht zählen (mm, g/cm³ inkl. Materialfluss).
#[derive(Debug, Clone, PartialEq)]
pub struct PrintSettings {
    density: f64,
    infill: f64,
    wall: f64,
    top: f64,
    bottom: f64,
}

/// Erster Wert einer Liste („1.24,1.24“, „15%“ → 15).
fn number(v: &str) -> Option<f64> {
    v.split([',', ';'])
        .next()?
        .trim()
        .trim_end_matches('%')
        .parse()
        .ok()
        .filter(|n: &f64| n.is_finite() && *n >= 0.0)
}

impl PrintSettings {
    /// `get` liefert den Rohwert zu einem Schlüssel; je Angabe gilt der erste
    /// vorhandene Name (PrusaSlicer, dann Bambu Studio/OrcaSlicer).
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let num = |keys: [&str; 2]| keys.iter().find_map(|k| number(&get(k)?));
        let density = num(["filament_density", "filament_density"])?;
        let infill = num(["fill_density", "sparse_infill_density"])? / 100.0;
        let loops = num(["perimeters", "wall_loops"])?;
        let layer = num(["layer_height", "layer_height"])?;
        // 0 oder Prozentangabe: übliche Breite einer 0,4-mm-Düse.
        let width = [
            "perimeter_extrusion_width",
            "inner_wall_line_width",
            "line_width",
        ]
        .iter()
        .filter_map(|k| get(k))
        .filter(|v| !v.contains('%'))
        .find_map(|v| number(&v).filter(|w| *w > 0.0))
        .unwrap_or(0.45);
        // Bahnen haben runde Kanten und überlappen: Abstand statt Breite zählt.
        let spacing = (width - layer * (1.0 - std::f64::consts::FRAC_PI_4)).max(0.0);
        let flow = num(["extrusion_multiplier", "filament_flow_ratio"])
            .filter(|f| *f > 0.0)
            .unwrap_or(1.0);
        let skin = |layers: [&str; 2], min: [&str; 2]| match num(layers) {
            Some(n) if n > 0.0 => (n * layer).max(num(min).unwrap_or(0.0)),
            _ => 0.0,
        };
        let vase = num(["spiral_vase", "spiral_mode"]).is_some_and(|v| v > 0.0);
        (density > 0.0).then(|| Self {
            density: density * flow,
            infill: if vase { 0.0 } else { infill.min(1.0) },
            wall: spacing * if vase { 1.0 } else { loops },
            top: if vase {
                0.0
            } else {
                skin(
                    ["top_solid_layers", "top_shell_layers"],
                    ["top_solid_min_thickness", "top_shell_thickness"],
                )
            },
            bottom: skin(
                ["bottom_solid_layers", "bottom_shell_layers"],
                ["bottom_solid_min_thickness", "bottom_shell_thickness"],
            ),
        })
    }

    pub fn from_prusa(text: &str) -> Option<Self> {
        let values: BTreeMap<&str, &str> = text
            .lines()
            .filter_map(|l| l.trim().strip_prefix(';')?.split_once('='))
            .map(|(k, v)| (k.trim(), v.trim()))
            .collect();
        Self::read(|k| values.get(k).map(|v| v.to_string()))
    }

    pub fn from_bambu(json: &[u8]) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_slice(json).ok()?;
        Self::read(|k| {
            let v = v.get(k)?;
            let v = v.as_array().map_or(Some(v), |a| a.first())?;
            Some(v.as_str().map_or_else(|| v.to_string(), str::to_string))
        })
    }

    /// Gramm für alle Körper; `None` ohne messbares Volumen.
    pub fn estimate(&self, meshes: &[MeshOut]) -> Option<f64> {
        let mm3: f64 = meshes.iter().map(|m| self.material(m)).sum();
        let grams = mm3 / 1000.0 * self.density;
        (grams.is_finite() && grams > 0.0).then_some(grams)
    }

    /// Material eines Körpers in mm³: massive Hülle plus Füllung im Rest.
    fn material(&self, mesh: &MeshOut) -> f64 {
        let point = |i: u32| {
            let i = i as usize * 3;
            [0, 1, 2].map(|k| f64::from(mesh.positions[i + k]))
        };
        let (mut volume, mut shell) = (0.0, 0.0);
        for t in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(point);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            // Normale mit Länge = doppelte Dreiecksfläche
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            volume += (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]) / 6.0;
            let wall = n[0].hypot(n[1]) * self.wall;
            let skin = n[2].abs() * if n[2] > 0.0 { self.top } else { self.bottom };
            shell += wall.max(skin) / 2.0;
        }
        let volume = volume.abs();
        let shell = shell.min(volume);
        shell + (volume - shell) * self.infill
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(size: f32) -> MeshOut {
        let positions = [
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [1., 1., 1.],
            [0., 1., 1.],
        ];
        let quads = [
            [3, 2, 1, 0],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ];
        MeshOut {
            positions: positions.iter().flatten().map(|v: &f32| v * size).collect(),
            indices: quads
                .iter()
                .flat_map(|q: &[u32; 4]| [q[0], q[1], q[2], q[0], q[2], q[3]])
                .collect(),
            ..Default::default()
        }
    }

    const PRUSA: &str = "; filament_density = 1.24,1.27\n; fill_density = 15%\n; perimeters = 2\n\
        ; layer_height = 0.2\n; perimeter_extrusion_width = 0.45\n; top_solid_layers = 5\n\
        ; bottom_solid_layers = 3\n; top_solid_min_thickness = 0.7\n; bottom_solid_min_thickness = 0.5\n";

    #[test]
    fn prusa_cube() {
        let s = PrintSettings::from_prusa(PRUSA).unwrap();
        // Bahnabstand 0,407 mm: Hülle 1303 + 400 + 240 mm³, 15 % vom Rest → 2851 mm³
        let g = s.estimate(&[cube(20.0)]).unwrap();
        assert!((g - 2.851 * 1.24).abs() < 0.01, "{g}");
        // Weniger Materialfluss → entsprechend leichter
        let less = PrintSettings::from_prusa(&format!("{PRUSA}; extrusion_multiplier = 0.95\n"));
        let l = less.unwrap().estimate(&[cube(20.0)]).unwrap();
        assert!((l / g - 0.95).abs() < 1e-9, "{l}");
        // Sehr dünn: nie schwerer als massiv.
        let g = s.estimate(&[cube(1.0)]).unwrap();
        assert!((g - 0.00124).abs() < 1e-6, "{g}");
        assert_eq!(s.estimate(&[]), None);
    }

    #[test]
    fn bambu_settings_and_missing_values() {
        let json = br#"{"filament_density":["1.24"],"sparse_infill_density":"15%","wall_loops":"2",
            "layer_height":"0.2","inner_wall_line_width":"0.45","top_shell_layers":"5",
            "bottom_shell_layers":"3","top_shell_thickness":"0.8","bottom_shell_thickness":"0"}"#;
        assert_eq!(
            PrintSettings::from_bambu(json),
            PrintSettings::from_prusa(PRUSA)
        );
        assert_eq!(PrintSettings::from_prusa("; perimeters = 2"), None);
        assert_eq!(PrintSettings::from_bambu(b"kaputt"), None);
    }
}
