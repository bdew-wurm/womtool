use std::path::PathBuf;
use std::process::Command;

use wom_format::{
    Influence, Joint, Material, MaterialProperties, Matrix4, Mesh, MeshSkinning, SkinningEntry,
    Vertex, WomModel,
};

fn synthetic_model() -> WomModel {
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

fn write_temp_model(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "womtool-cli-test-{}-{name}.wom",
        std::process::id()
    ));
    let bytes = synthetic_model().to_bytes().unwrap();
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn info_prints_model_summary() {
    let path = write_temp_model("summary");
    let output = Command::new(env!("CARGO_BIN_EXE_womtool"))
        .arg("info")
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Meshes: 1"));
    assert!(stdout.contains("Mesh 0: BodyMesh"));
    assert!(stdout.contains("bodyMat"));
    assert!(stdout.contains("body.dds"));
    assert!(stdout.contains("Skinning: 1 joints, 1 influences"));
}

#[test]
fn info_prints_joint_tree() {
    let path = write_temp_model("joints");
    let output = Command::new(env!("CARGO_BIN_EXE_womtool"))
        .arg("info")
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Joint hierarchy:"));
    assert!(stdout.contains("Root\n"));
    assert!(stdout.contains("├─ Spine\n"));
    assert!(stdout.contains("│  └─ Head\n"));
    assert!(stdout.contains("└─ Tail\n"));
}

#[test]
fn info_missing_file_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_womtool"))
        .arg("info")
        .arg("does-not-exist.wom")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
