use glam::Vec3;
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::{
    ffi::{CString, c_char, c_int, c_void},
    ptr,
};

type Vertex = [f32; 8];
pub(crate) const GROUND: f32 = -1.05;
const SUZANNE: &[u8] = include_bytes!("../assets/Suzanne.glb");

#[cfg(not(target_arch = "wasm32"))]
unsafe extern "C" {
    fn pata_import_gltf(
        path: *const c_char,
        bytes: *const c_void,
        length: usize,
        emit: unsafe extern "C" fn(*mut c_void, *const f32) -> c_int,
        context: *mut c_void,
    ) -> c_int;
}

#[cfg(not(target_arch = "wasm32"))]
unsafe extern "C" fn triangle(context: *mut c_void, vertices: *const f32) -> c_int {
    let output = unsafe { &mut *context.cast::<Vec<Vertex>>() };
    if output.len() >= 6_000_000 || output.try_reserve(3).is_err() {
        return 0;
    }
    output.extend_from_slice(unsafe { std::slice::from_raw_parts(vertices.cast::<Vertex>(), 3) });
    1
}

#[cfg(not(target_arch = "wasm32"))]
fn triangles(path: Option<&Path>) -> Result<Vec<Vertex>, String> {
    let file = path
        .map(|path| CString::new(path.as_os_str().as_encoded_bytes()))
        .transpose()
        .map_err(|_| "Invalid model path")?;
    let mut vertices = Vec::<Vertex>::new();
    let status = unsafe {
        pata_import_gltf(
            file.as_ref().map_or(ptr::null(), |file| file.as_ptr()),
            if file.is_none() {
                SUZANNE.as_ptr().cast()
            } else {
                ptr::null()
            },
            if file.is_none() { SUZANNE.len() } else { 0 },
            triangle,
            (&mut vertices as *mut Vec<Vertex>).cast(),
        )
    };
    if status != 0 {
        let reason = match status {
            1 => "file too short",
            2 => "unknown format",
            3 => "invalid JSON",
            4 => "invalid or unsupported glTF geometry",
            5 => "invalid options",
            6 => "file or external buffer not found",
            7 => "I/O error",
            8 => "model exceeds memory or vertex limit",
            9 => "legacy glTF version",
            _ => "unexpected cgltf error",
        };
        return Err(format!("glTF import: {reason}"));
    }
    Ok(vertices)
}

/// Reads triangles from an embedded GLB without the C importer, which needs libc.
#[cfg(target_arch = "wasm32")]
fn triangles(path: Option<&Path>) -> Result<Vec<Vertex>, String> {
    use glam::{Mat3, Mat4};
    if path.is_some() {
        return Err("glTF import from files is not available in the web build".into());
    }
    let gltf = gltf::Gltf::from_slice(SUZANNE).map_err(|e| format!("glTF import: {e}"))?;
    let blob = gltf
        .blob
        .as_deref()
        .ok_or("glTF import: missing binary chunk")?;
    let scene = gltf
        .default_scene()
        .or_else(|| gltf.scenes().next())
        .ok_or("glTF import: no scene")?;
    let mut vertices = Vec::new();
    let mut stack: Vec<_> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        stack.extend(node.children().map(|child| (child, world)));
        let Some(mesh) = node.mesh() else { continue };
        let normal_matrix = Mat3::from_mat4(world).inverse().transpose();
        let flip = world.determinant() < 0.0;
        for primitive in mesh.primitives() {
            if primitive.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let reader = primitive.reader(|_| Some(blob));
            let positions: Vec<_> = reader
                .read_positions()
                .ok_or("glTF import: missing positions")?
                .collect();
            let uvs: Option<Vec<_>> = reader.read_tex_coords(0).map(|t| t.into_f32().collect());
            let normals: Option<Vec<_>> = reader.read_normals().map(Iterator::collect);
            let indices: Vec<u32> = match reader.read_indices() {
                Some(indices) => indices.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };
            for face in indices.chunks_exact(3) {
                let order = if flip { [0, 2, 1] } else { [0, 1, 2] };
                for k in order {
                    let i = face[k] as usize;
                    let p = world.transform_point3(Vec3::from(
                        *positions.get(i).ok_or("glTF import: index out of range")?,
                    ));
                    let uv = uvs
                        .as_ref()
                        .and_then(|uv| uv.get(i))
                        .map_or([-f32::MAX; 2], |uv| [uv[0], 1.0 - uv[1]]);
                    let n = normals
                        .as_ref()
                        .and_then(|n| n.get(i))
                        .map_or(Vec3::ZERO, |n| normal_matrix * Vec3::from(*n));
                    vertices.push([p.x, p.y, p.z, uv[0], uv[1], n.x, n.y, n.z]);
                }
            }
        }
    }
    Ok(vertices)
}

pub(crate) fn import(path: Option<&Path>) -> Result<(Vec<Vertex>, Vec3), String> {
    let mut vertices = triangles(path)?;
    if vertices.is_empty() || vertices.iter().flatten().any(|value| !value.is_finite()) {
        return Err("glTF import: no finite triangle geometry in the scene".into());
    }
    let position = |v: &Vertex| Vec3::new(v[0], v[1], v[2]);
    let (min, max) = vertices.iter().map(position).fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(min, max), p| (p.min(min), p.max(max)),
    );
    let extent = max - min;
    let longest = extent.max_element();
    if !longest.is_finite() || longest <= 0.0 {
        return Err("glTF import: invalid geometry bounds".into());
    }
    let scale = 2.05 / longest;
    let origin = min + extent * Vec3::new(0.5, 0.0, 0.5);
    let ground = Vec3::Y * GROUND;
    for face in vertices.as_chunks_mut::<3>().0 {
        let normal = (position(&face[1]) - position(&face[0]))
            .cross(position(&face[2]) - position(&face[0]))
            .try_normalize()
            .unwrap_or(Vec3::Y);
        for v in face {
            let p = position(v);
            if v[3] == -f32::MAX {
                v[3] = (p.x - min.x) / extent.x.max(f32::EPSILON);
                v[4] = if extent.y >= extent.z * 0.1 {
                    (p.y - min.y) / extent.y.max(f32::EPSILON)
                } else {
                    (p.z - min.z) / extent.z.max(f32::EPSILON)
                };
            }
            v[..3].copy_from_slice(&((p - origin) * scale + ground).to_array());
            let n = Vec3::new(v[5], v[6], v[7])
                .try_normalize()
                .unwrap_or(normal);
            v[5..].copy_from_slice(&n.to_array());
        }
    }
    Ok((vertices, Vec3::Y * (GROUND + extent.y * scale * 0.5)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn suzanne_is_grounded_and_normalized() {
        let (vertices, center) = super::import(None).unwrap();
        let low = vertices.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
        let high = vertices
            .iter()
            .map(|v| v[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(vertices.len() > 1000);
        assert_eq!(low, super::GROUND);
        assert!((center.y - (low + high) * 0.5).abs() < 1e-6);
    }

    #[test]
    fn imports_external_buffers_and_missing_buffers_return_errors() {
        let workspace = std::env::temp_dir().join(format!("patachon-gltf-{}", std::process::id()));
        std::fs::create_dir(&workspace).unwrap();
        let model = workspace.join("mod\u{e8}le.gltf");
        let buffer = workspace.join("points.bin");
        let doc = r#"{
            "asset":{"version":"2.0"},
            "buffers":[{"uri":"points.bin","byteLength":36}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
            "nodes":[{"mesh":0,"translation":[4,5,6]}],
            "scenes":[{"nodes":[0]}],"scene":0
        }"#;
        std::fs::write(&model, doc).unwrap();
        let missing = super::import(Some(&model));
        let bytes: Vec<_> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        std::fs::write(&buffer, bytes).unwrap();
        let loaded = super::import(Some(&model));
        std::fs::remove_file(model).unwrap();
        std::fs::remove_file(buffer).unwrap();
        std::fs::remove_dir(workspace).unwrap();
        assert!(missing.unwrap_err().contains("external buffer"));
        let (points, center) = loaded.unwrap();
        assert_eq!(points.len(), 3);
        assert_eq!(points[0][1], super::GROUND);
        assert!((center.y + 0.025).abs() < 1.0e-5);
        assert_eq!(&points[2][3..], &[0.0, 1.0, 0.0, 0.0, 1.0]);
    }
}
