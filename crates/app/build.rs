use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    let dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../docs/nodes/images");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut source = String::from("&[\n");
    if dir.is_dir() {
        let mut paths = fs::read_dir(dir)?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        for path in paths {
            let Some(name) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_suffix("-thumb"))
            else {
                continue;
            };
            if path.extension().and_then(|s| s.to_str()) != Some("png") {
                continue;
            }
            let path = path.canonicalize()?;
            println!("cargo:rerun-if-changed={}", path.display());
            source.push_str(&format!(
                "({name:?}, include_bytes!({:?})),\n",
                path.to_string_lossy()
            ));
        }
    }
    source.push_str("]\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("thumbnails.rs"),
        source,
    )
}
