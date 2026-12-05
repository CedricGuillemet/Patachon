fn main() {
    for path in ["vendor/mesh_import.c", "vendor/cgltf.h"] {
        println!("cargo:rerun-if-changed={path}");
    }
    cc::Build::new()
        .file("vendor/mesh_import.c")
        .compile("pata_cgltf");
}
