mod common;

use common::{run_womtool, write_temp_model};

#[test]
fn info_prints_model_summary() {
    let path = write_temp_model("summary");
    let output = run_womtool("info", &[path.to_str().unwrap()]);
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
    let output = run_womtool("info", &[path.to_str().unwrap()]);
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
    let output = run_womtool("info", &["does-not-exist.wom"]);
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
