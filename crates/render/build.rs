fn main() {
    for path in ["vendor/mesh_import.c", "vendor/cgltf.h"] {
        println!("cargo:rerun-if-changed={path}");
    }
    // wasm32-unknown-unknown has no libc; the web build reads GLB data in Rust instead.
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return;
    }
    cc::Build::new()
        .file("vendor/mesh_import.c")
        .compile("pata_cgltf");
}
