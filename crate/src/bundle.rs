use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub include_stl: bool,
    pub include_obj: bool,
    pub include_bom_csv: bool,
    pub include_print_notes: bool,
    pub material: String,
    pub infill_factor: f64,
    pub cost_per_kg: f64,
    pub mesh_quality: String,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            include_stl: true,
            include_obj: false,
            include_bom_csv: true,
            include_print_notes: true,
            material: "pla".to_string(),
            infill_factor: 0.35,
            cost_per_kg: 20.0,
            mesh_quality: "standard".to_string(),
        }
    }
}

impl ExportOptions {
    pub fn from_json(v: &Value) -> Self {
        let mut o = Self::default();
        if let Some(b) = v.get("include_stl").and_then(Value::as_bool) {
            o.include_stl = b;
        }
        if let Some(b) = v.get("include_obj").and_then(Value::as_bool) {
            o.include_obj = b;
        }
        if let Some(b) = v.get("include_bom_csv").and_then(Value::as_bool) {
            o.include_bom_csv = b;
        }
        if let Some(b) = v.get("include_print_notes").and_then(Value::as_bool) {
            o.include_print_notes = b;
        }
        if let Some(s) = v.get("material").and_then(Value::as_str) {
            o.material = s.to_string();
        }
        if let Some(n) = v.get("infill_factor").and_then(Value::as_f64) {
            o.infill_factor = n.clamp(0.1, 1.0);
        }
        if let Some(n) = v.get("cost_per_kg").and_then(Value::as_f64) {
            o.cost_per_kg = n.clamp(0.0, 500.0);
        }
        if let Some(s) = v.get("mesh_quality").and_then(Value::as_str) {
            o.mesh_quality = s.to_string();
        }
        o
    }

    pub fn density_g_cm3(&self) -> f64 {
        match self.material.as_str() {
            "petg" => 1.27,
            "abs" => 1.04,
            "asa" => 1.07,
            "tpu" => 1.21,
            _ => 1.24,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BodySummary {
    pub name: String,
    pub safe_stem: String,
    pub size_mm: [f64; 3],
    pub volume_cm3: f64,
    pub area_cm2: f64,
    /// The chord tolerance of the exported mesh, when it had to be coarser than asked for.
    pub coarser_mesh_mm: Option<f64>,
}

/// SolidCraft hands a plugin at most 16384 triangles of a body, so a detailed body is tried again
/// with these tolerances. Beyond 0.2 mm the facets would show on a print.
pub fn mesh_tolerances(quality: &str) -> Vec<f64> {
    let wanted = match quality {
        "fine" => 0.015,
        "finest" => 0.005,
        _ => 0.05,
    };
    let coarser = [0.015, 0.05, 0.1, 0.2].into_iter().filter(|t| *t > wanted);
    std::iter::once(wanted).chain(coarser).collect()
}

/// The ASCII spelling of the letters German and its neighbours use, for file names.
fn ascii_letters(ch: char) -> Option<&'static str> {
    Some(match ch {
        'ä' | 'æ' => "ae",
        'ö' | 'ø' | 'œ' => "oe",
        'ü' => "ue",
        'Ä' | 'Æ' => "Ae",
        'Ö' | 'Ø' | 'Œ' => "Oe",
        'Ü' => "Ue",
        'ß' => "ss",
        'à' | 'á' | 'â' | 'ã' | 'å' => "a",
        'ç' => "c",
        'è' | 'é' | 'ê' | 'ë' => "e",
        'ì' | 'í' | 'î' | 'ï' => "i",
        'ñ' => "n",
        'ò' | 'ó' | 'ô' | 'õ' => "o",
        'ù' | 'ú' | 'û' => "u",
        _ => return None,
    })
}

pub fn sanitize_stem(name: &str, used_lower: &mut HashSet<String>) -> String {
    let mut base = String::new();
    let mut prev_sep = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            base.push(ch);
            prev_sep = false;
        } else if let Some(letters) = ascii_letters(ch) {
            base.push_str(letters);
            prev_sep = false;
        } else if !prev_sep && !base.is_empty() {
            base.push('_');
            prev_sep = true;
        }
    }
    let trimmed = base.trim_matches('_');
    let stem = if trimmed.is_empty() {
        "body".to_string()
    } else {
        trimmed.to_string()
    };

    let mut candidate = stem.clone();
    let mut suffix = 2usize;
    while !used_lower.insert(candidate.to_ascii_lowercase()) {
        candidate = format!("{stem}_{suffix}");
        suffix += 1;
    }
    candidate
}

pub fn encode_binary_stl(name: &str, positions: &[[f32; 3]], triangles: &[[usize; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(84 + triangles.len() * 50);
    let mut header = [0u8; 80];
    let banner = format!("SolidCraft Project Bundle - {name}");
    let bytes = banner.as_bytes();
    let n = bytes.len().min(80);
    header[..n].copy_from_slice(&bytes[..n]);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(triangles.len() as u32).to_le_bytes());

    for &[i0, i1, i2] in triangles {
        let p0 = positions.get(i0).copied().unwrap_or([0.0; 3]);
        let p1 = positions.get(i1).copied().unwrap_or([0.0; 3]);
        let p2 = positions.get(i2).copied().unwrap_or([0.0; 3]);
        let ux = p1[0] - p0[0];
        let uy = p1[1] - p0[1];
        let uz = p1[2] - p0[2];
        let vx = p2[0] - p0[0];
        let vy = p2[1] - p0[1];
        let vz = p2[2] - p0[2];
        let mut nx = uy * vz - uz * vy;
        let mut ny = uz * vx - ux * vz;
        let mut nz = ux * vy - uy * vx;
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        if len > 1e-12 {
            nx /= len;
            ny /= len;
            nz /= len;
        }
        for c in [nx, ny, nz] {
            out.extend_from_slice(&c.to_le_bytes());
        }
        for p in [p0, p1, p2] {
            for c in p {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

pub fn encode_obj(name: &str, positions: &[[f32; 3]], triangles: &[[usize; 3]]) -> Vec<u8> {
    use std::fmt::Write;
    let mut s = String::new();
    let _ = writeln!(s, "# SolidCraft Project Bundle");
    let _ = writeln!(s, "o {name}");
    for p in positions {
        let _ = writeln!(s, "v {:.6} {:.6} {:.6}", p[0], p[1], p[2]);
    }
    for &[i0, i1, i2] in triangles {
        let _ = writeln!(s, "f {} {} {}", i0 + 1, i1 + 1, i2 + 1);
    }
    s.into_bytes()
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn build_bom_csv(bodies: &[BodySummary], opts: &ExportOptions) -> Vec<u8> {
    use std::fmt::Write;
    // Group equal dimensions (to 0.1 mm), volume (to 0.01 cm3) and surface (to 0.1 cm2)
    #[derive(Ord, PartialOrd, Eq, PartialEq)]
    struct GroupKey(i64, i64, i64, i64, i64);

    let mut groups: BTreeMap<GroupKey, (Vec<String>, [f64; 3], f64)> = BTreeMap::new();
    for b in bodies {
        let mut dims = b.size_mm;
        dims.sort_by(|a, c| c.total_cmp(a));
        let key = GroupKey(
            (dims[0] * 10.0).round() as i64,
            (dims[1] * 10.0).round() as i64,
            (dims[2] * 10.0).round() as i64,
            (b.volume_cm3 * 100.0).round() as i64,
            (b.area_cm2 * 10.0).round() as i64,
        );
        let entry = groups
            .entry(key)
            .or_insert_with(|| (Vec::new(), dims, b.volume_cm3));
        entry.0.push(b.name.clone());
    }

    let density = opts.density_g_cm3();
    // The byte order mark makes Excel read the names as UTF-8.
    let mut csv = String::from(
        "\u{feff}Item,Bodies,Qty,Length_mm,Width_mm,Height_mm,Volume_cm3_each,Est_Mass_g_total,Est_Cost_total\n",
    );
    for (idx, (_k, (names, dims, vol))) in groups.into_iter().enumerate() {
        let qty = names.len();
        // All names, because a left and a right part measure the same.
        let label = names.join("; ");
        let mass_total = vol * (qty as f64) * density * opts.infill_factor;
        let cost_total = (mass_total / 1000.0) * opts.cost_per_kg;
        let _ = writeln!(
            csv,
            "{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
            idx + 1,
            csv_escape(&label),
            qty,
            dims[0],
            dims[1],
            dims[2],
            vol,
            mass_total,
            cost_total
        );
    }
    csv.into_bytes()
}

pub fn build_print_notes(design_name: &str, bodies: &[BodySummary], opts: &ExportOptions) -> Vec<u8> {
    use std::fmt::Write;
    let density = opts.density_g_cm3();
    let total_vol: f64 = bodies.iter().map(|b| b.volume_cm3).sum();
    let total_mass = total_vol * density * opts.infill_factor;
    let total_cost = (total_mass / 1000.0) * opts.cost_per_kg;

    let mut md = String::new();
    let title = if design_name.trim().is_empty() {
        "SolidCraft Project"
    } else {
        design_name.trim()
    };
    let _ = writeln!(md, "# Print Notes — {title}\n");
    let _ = writeln!(md, "- **Bodies:** {}", bodies.len());
    let _ = writeln!(md, "- **Material:** {} ({:.2} g/cm³)", opts.material.to_uppercase(), density);
    let _ = writeln!(md, "- **Effective fill factor:** {:.0}%", opts.infill_factor * 100.0);
    let _ = writeln!(md, "- **Total solid volume:** {:.2} cm³", total_vol);
    let _ = writeln!(md, "- **Estimated filament:** {:.1} g (~{:.2} cost units)\n", total_mass, total_cost);
    let _ = writeln!(md, "## Parts\n");
    let _ = writeln!(md, "| Body | Size (mm) | Volume (cm³) | Est. Filament (g) |");
    let _ = writeln!(md, "|---|---|---:|---:|");
    for b in bodies {
        let g = b.volume_cm3 * density * opts.infill_factor;
        let _ = writeln!(
            md,
            "| {} | {:.1} × {:.1} × {:.1} | {:.2} | {:.1} |",
            markdown_cell(&b.name), b.size_mm[0], b.size_mm[1], b.size_mm[2], b.volume_cm3, g
        );
    }
    let coarser: Vec<_> = bodies.iter().filter_map(|b| Some((b, b.coarser_mesh_mm?))).collect();
    if !coarser.is_empty() {
        let _ = writeln!(md, "\n## Coarser meshes\n");
        let _ = writeln!(
            md,
            "These bodies are too detailed for the chosen mesh quality. Their mesh stays within the given distance of the true shape:\n"
        );
        for (b, tolerance) in coarser {
            let _ = writeln!(md, "- {}: {tolerance} mm", b.name);
        }
    }
    md.into_bytes()
}

fn markdown_cell(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

pub fn build_manifest(design_name: &str, bodies: &[BodySummary], opts: &ExportOptions) -> Vec<u8> {
    let items: Vec<Value> = bodies
        .iter()
        .map(|b| {
            json!({
                "name": b.name,
                "stl": if opts.include_stl { Some(format!("stl/{}.stl", b.safe_stem)) } else { None },
                "obj": if opts.include_obj { Some(format!("obj/{}.obj", b.safe_stem)) } else { None },
                "size_mm": b.size_mm,
                "volume_cm3": b.volume_cm3,
                "area_cm2": b.area_cm2,
                "coarser_mesh_mm": b.coarser_mesh_mm
            })
        })
        .collect();
    let v = json!({
        "schema": 1,
        "exporter": "project-bundle-export",
        "design_name": design_name,
        "material": opts.material,
        "mesh_quality": opts.mesh_quality,
        "bodies": items
    });
    serde_json::to_vec_pretty(&v).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_avoids_case_collisions() {
        let mut used = HashSet::new();
        assert_eq!(sanitize_stem("Bracket A", &mut used), "Bracket_A");
        assert_eq!(sanitize_stem("bracket a", &mut used), "bracket_a_2");
        assert_eq!(sanitize_stem("///", &mut used), "body");
    }

    #[test]
    fn umlauts_stay_readable_in_file_names() {
        let mut used = HashSet::new();
        assert_eq!(sanitize_stem("Größe | Träger", &mut used), "Groesse_Traeger");
        assert_eq!(sanitize_stem("Ø20 Bolzen", &mut used), "Oe20_Bolzen");
    }

    fn body(name: &str) -> BodySummary {
        BodySummary {
            name: name.to_string(),
            safe_stem: name.to_string(),
            size_mm: [80.0, 20.0, 5.0],
            volume_cm3: 8.0,
            area_cm2: 42.0,
            coarser_mesh_mm: None,
        }
    }

    #[test]
    fn bom_names_every_part_of_a_group() {
        let csv = build_bom_csv(&[body("Left, long"), body("Right")], &ExportOptions::default());
        let csv = String::from_utf8(csv).unwrap();
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("\n1,\"Left, long; Right\",2,80.00,20.00,5.00,"), "{csv}");
    }

    #[test]
    fn notes_name_coarser_meshes_and_escape_pipes() {
        let mut detailed = body("A|B");
        detailed.coarser_mesh_mm = Some(0.1);
        let notes = build_print_notes("Test", &[detailed, body("C")], &ExportOptions::default());
        let notes = String::from_utf8(notes).unwrap();
        assert!(notes.contains("| A\\|B |") && notes.contains("- A|B: 0.1 mm") && !notes.contains("- C:"), "{notes}");
    }

    #[test]
    fn meshes_only_get_coarser() {
        assert_eq!(mesh_tolerances("standard"), [0.05, 0.1, 0.2]);
        assert_eq!(mesh_tolerances("finest"), [0.005, 0.015, 0.05, 0.1, 0.2]);
    }

    #[test]
    fn binary_stl_size_matches_triangles() {
        let pos = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]];
        let tris = [[0, 1, 2]];
        let stl = encode_binary_stl("Tri", &pos, &tris);
        assert_eq!(stl.len(), 84 + 50);
    }
}
