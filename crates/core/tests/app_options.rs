use patachon_core::options::Options;
use serde_json::json;
use std::{fs, path::Path};

#[test]
fn patches_preserve_omitted_fields_and_persist_over_existing_settings() {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("app-options-{}", std::process::id()));
    let path = dir.join("options.json");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        &path,
        r#"{"windows":{"palette":false,"options":true},"preview_3d":{"grid_color":[0,0.2,0.3]}}"#,
    )
    .unwrap();

    let before = Options::load(&path).unwrap();
    let after = before
        .patched(json!({
            "windows": {"script": true},
            "colors": {"active_title": [0.1, 0.3, 0.4, 1.0]},
            "preview_3d": {"grid_line_thickness": 3.0, "mesh": "sphere", "show_grid": true},
            "mcp_enabled": false
        }))
        .unwrap();
    assert!(!after.windows.palette);
    assert!(after.windows.script);
    assert!(!after.mcp_enabled);
    assert!(after.preview_3d.show_grid);
    assert_eq!(after.preview_3d.grid_color, [0.0, 0.2, 0.3]);
    assert_eq!(
        after.preview_3d.grid_fill_color,
        Options::default().preview_3d.grid_fill_color
    );
    after.save(&path).unwrap();
    assert_eq!(Options::load(&path).unwrap(), after);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_unknown_options_invalid_types_and_out_of_range_values() {
    let original = Options::default();
    for patch in [
        json!({"mcp_enabled": "false"}),
        json!({"preview_3d": {"mesh": "imported"}}),
        json!({"windows": {"options": true}}),
        json!({"windows": {"script": null}}),
        json!({"windows": null}),
        json!({"windows": {"script": true}, "preview_3d": {"grid_line_thickness": 6}}),
        json!({"preview_3d": {"grid_fill_color": [0, -1, 0]}}),
        json!({"preview_3d": {"height_scale": -0.1}}),
        json!({"preview_3d": {"light": {"direction": [0,0,0]}}}),
        json!({"preview_3d": {"light": {"direction": [2,0,0]}}}),
        json!({"preview_3d": {"light": {"softness": 9}}}),
        json!({"preview_3d": {"light": {"intensity": -1}}}),
        json!({"preview_3d": {"light": {"color": [1,2,1]}}}),
        json!({"colors": {"window": [0, 0, 0]}}),
    ] {
        assert!(original.patched(patch.clone()).is_err(), "{patch}");
    }
}

#[test]
fn older_preview_options_gain_displacement_and_light_defaults_and_round_trip() {
    let older: Options =
        serde_json::from_value(json!({"preview_3d": {"show_grid": true}})).unwrap();
    assert_eq!(older.preview_3d.light, Options::default().preview_3d.light);
    let next = older
        .patched(json!({"preview_3d": {
            "height_scale": 0.6,
            "light": {"enabled": false, "direction": [-0.5,0.8,0.2], "softness": 5.0}
        }}))
        .unwrap();
    assert_eq!(next.preview_3d.height_scale, 0.6);
    assert!(!next.preview_3d.light.enabled);
    assert_eq!(
        next.preview_3d.light.intensity,
        older.preview_3d.light.intensity
    );
    let round_trip: Options = serde_json::from_slice(&serde_json::to_vec(&next).unwrap()).unwrap();
    assert_eq!(round_trip, next);
}

#[test]
fn mcp_schema_describes_every_persisted_option_as_an_optional_patch() {
    let schema = json!(Options::patch_schema());
    let defaults = serde_json::to_value(Options::default()).unwrap();
    assert_eq!(
        schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        defaults.as_object().unwrap().keys().collect::<Vec<_>>()
    );
    assert_eq!(schema["properties"]["mcp_enabled"]["type"], "boolean");
    for (group, leaves) in defaults.as_object().unwrap() {
        let Some(leaves) = leaves.as_object() else {
            continue;
        };
        let reference = schema["properties"][group]["$ref"].as_str().unwrap();
        let schema = schema
            .pointer(reference.strip_prefix('#').unwrap())
            .unwrap();
        assert_eq!(schema["additionalProperties"], false);
        assert!(schema.get("required").is_none(), "{group} must be partial");
        assert_eq!(
            schema["properties"]
                .as_object()
                .unwrap()
                .keys()
                .collect::<Vec<_>>(),
            leaves.keys().collect::<Vec<_>>()
        );
    }
    assert_eq!(schema["additionalProperties"], false);
    assert!(schema.get("required").is_none());
    assert_eq!(
        schema["$defs"]["Colors"]["properties"]["window"]["items"]["minimum"],
        0
    );
    assert_eq!(
        schema["$defs"]["Preview3d"]["properties"]["grid_line_thickness"]["maximum"],
        5
    );
    assert_eq!(
        schema["$defs"]["PreviewMesh"]["enum"],
        json!(["plane", "sphere", "box", "flat", "suzanne"])
    );
}
