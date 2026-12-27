#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod bundle;
mod zip_writer;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "exporter-plugin" });

    use craft::plugin::commands;
    use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
    use exports::craft::plugin::formats_provider::Guest;
    use serde_json::{Value, json};
    use std::collections::HashSet;

    use crate::bundle::{
        BodySummary, ExportOptions, build_bom_csv, build_manifest, build_print_notes,
        encode_binary_stl, encode_obj, mesh_tolerances, sanitize_stem,
    };
    use crate::zip_writer::{ZipEntry, build_stored_zip};

    struct BundleExporter;

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    fn run_json(cmd: &str, args: Value) -> Result<Value, PluginError> {
        let raw = commands::run(cmd, &args.to_string())?;
        serde_json::from_str(&raw).map_err(|e| {
            PluginError::CommandFailed(CommandFailure {
                command: cmd.into(),
                reason: format!("{cmd} returned invalid JSON: {e}"),
            })
        })
    }

    impl Guest for BundleExporter {
        fn export_file(slot: String, options_json: String) -> Result<Vec<u8>, PluginError> {
            if slot != "export" {
                return Err(PluginError::Unsupported(format!(
                    "unknown exporter slot '{slot}'"
                )));
            }

            let raw_opts: Value = if options_json.trim().is_empty() {
                Value::Object(Default::default())
            } else {
                serde_json::from_str(&options_json)
                    .map_err(|e| invalid("options", format!("invalid options JSON: {e}")))?
            };
            let opts = ExportOptions::from_json(&raw_opts);

            let doc = run_json("document.inspect", json!({}))?;
            let design_name = doc
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Untitled")
                .to_string();

            let measure = run_json("inspect.measure", json!({}))?;
            let raw_bodies = measure
                .get("bodies")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();

            if raw_bodies.is_empty() {
                return Err(PluginError::Unsupported(
                    "the design has no solid bodies to export".to_string(),
                ));
            }

            let mut used_names = HashSet::new();
            let mut summaries = Vec::with_capacity(raw_bodies.len());
            let mut entries = Vec::new();

            for b in &raw_bodies {
                let name = b
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Body")
                    .to_string();
                let safe_stem = sanitize_stem(&name, &mut used_names);

                let min = b
                    .get("bbox")
                    .and_then(|x| x.get("min"))
                    .and_then(Value::as_array);
                let max = b
                    .get("bbox")
                    .and_then(|x| x.get("max"))
                    .and_then(Value::as_array);
                let size_mm = if let (Some(mn), Some(mx)) = (min, max) {
                    let g = |a: &[Value], i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(0.0);
                    [
                        (g(mx, 0) - g(mn, 0)).abs(),
                        (g(mx, 1) - g(mn, 1)).abs(),
                        (g(mx, 2) - g(mn, 2)).abs(),
                    ]
                } else {
                    [0.0, 0.0, 0.0]
                };

                let volume_cm3 = b.get("volume_mm3").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0;
                let area_cm2 = b.get("area_mm2").and_then(Value::as_f64).unwrap_or(0.0) / 100.0;

                let mut coarser_mesh_mm = None;
                if opts.include_stl || opts.include_obj {
                    let tolerances = mesh_tolerances(&opts.mesh_quality);
                    let mut found = None;
                    for tolerance in &tolerances {
                        match run_json("model.mesh", json!({"body": name, "tolerance": tolerance})) {
                            Ok(mesh) => {
                                found = Some((mesh, *tolerance));
                                break;
                            }
                            Err(PluginError::CommandFailed(f)) if f.reason.contains("transfer budget") => {}
                            Err(e) => return Err(e),
                        }
                    }
                    let Some((mesh, tolerance)) = found else {
                        return Err(PluginError::Unsupported(format!(
                            "'{name}' is too detailed: even a coarse mesh has more than the 16384 triangles SolidCraft gives a plugin. Save that body with File › Export as STL, and turn off the meshes here to get the other files."
                        )));
                    };
                    if tolerance > tolerances[0] {
                        coarser_mesh_mm = Some(tolerance);
                    }
                    let positions: Vec<[f32; 3]> = mesh
                        .get("positions")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|p| {
                                    let pa = p.as_array()?;
                                    Some([
                                        pa.first()?.as_f64()? as f32,
                                        pa.get(1)?.as_f64()? as f32,
                                        pa.get(2)?.as_f64()? as f32,
                                    ])
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let triangles: Vec<[usize; 3]> = mesh
                        .get("triangles")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|t| {
                                    let ta = t.as_array()?;
                                    Some([
                                        ta.first()?.as_u64()? as usize,
                                        ta.get(1)?.as_u64()? as usize,
                                        ta.get(2)?.as_u64()? as usize,
                                    ])
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    if opts.include_stl {
                        entries.push(ZipEntry {
                            path: format!("stl/{safe_stem}.stl"),
                            data: encode_binary_stl(&name, &positions, &triangles),
                        });
                    }
                    if opts.include_obj {
                        entries.push(ZipEntry {
                            path: format!("obj/{safe_stem}.obj"),
                            data: encode_obj(&name, &positions, &triangles),
                        });
                    }
                }

                summaries.push(BodySummary {
                    name,
                    safe_stem,
                    size_mm,
                    volume_cm3,
                    area_cm2,
                    coarser_mesh_mm,
                });
            }

            if opts.include_bom_csv {
                entries.push(ZipEntry {
                    path: "BOM.csv".to_string(),
                    data: build_bom_csv(&summaries, &opts),
                });
            }
            if opts.include_print_notes {
                entries.push(ZipEntry {
                    path: "PRINT-NOTES.md".to_string(),
                    data: build_print_notes(&design_name, &summaries, &opts),
                });
            }
            entries.push(ZipEntry {
                path: "manifest.json".to_string(),
                data: build_manifest(&design_name, &summaries, &opts),
            });

            Ok(build_stored_zip(&entries))
        }
    }

    export!(BundleExporter);
}
