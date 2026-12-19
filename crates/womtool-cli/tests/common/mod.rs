#![allow(dead_code)]

use std::path::PathBuf;

use wom_format::{
    Influence, Joint, Material, MaterialProperties, Matrix4, Mesh, MeshSkinning, SkinningEntry,
    Vertex, WomModel,
};

pub fn synthetic_model() -> WomModel {
    let vertex = Vertex {
        position: [1.0, 2.0, 3.0],
        normal: [0.0, 1.0, 0.0],
        uv: [0.5, 0.5],
        color: None,
        tangent: None,
        binormal: None,
    };

    let mesh = Mesh {
        name: "BodyMesh".into(),
        vertices: vec![vertex.clone(), vertex.clone(), vertex],
        indices: vec![0, 1, 2],
        materials: vec![Material {
            texture_name: "body.dds".into(),
            name: "bodyMat".into(),
            properties: Some(MaterialProperties {
                emissive: Some([0.0, 0.0, 0.0, 1.0]),
                shininess: Some(8.0),
                specular: None,
                transparency_color: None,
            }),
        }],
        skinning: Some(MeshSkinning {
            entries: vec![SkinningEntry {
                joint_name: "Root".into(),
                bind_matrix: Matrix4::identity(),
                bind_matrix_inverse: Matrix4::identity(),
                influences: vec![Influence {
                    vertex_id: 0,
                    weight: 1.0,
                }],
            }],
        }),
        ..Mesh::default()
    };

    let joint = |name: &str, parent: &str| Joint {
        name: name.into(),
        parent_name: parent.into(),
        is_child_of_blend: false,
        bind_matrix: Matrix4::identity(),
        bind_offset: Matrix4::identity(),
    };

    WomModel {
        meshes: vec![mesh],
        joints: vec![
            joint("Root", ""),
            joint("Spine", "Root"),
            joint("Head", "Spine"),
            joint("Tail", "Root"),
        ],
    }
}

pub fn write_temp_model(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "womtool-cli-test-{}-{name}.wom",
        std::process::id()
    ));
    let bytes = synthetic_model().to_bytes().unwrap();
    std::fs::write(&path, bytes).unwrap();
    path
}

pub fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "womtool-cli-test-{}-{name}",
        std::process::id()
    ))
}

pub fn run_womtool(command: &str, args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_womtool"))
        .arg(command)
        .args(args)
        .output()
        .unwrap()
}
