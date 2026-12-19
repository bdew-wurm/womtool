mod common;

use common::{run_womtool, temp_path, write_temp_model};
use wom_format::{Matrix4, WomModel};

fn run_add_joint(args: &[&str]) -> std::process::Output {
    run_womtool("add-joint", args)
}

#[test]
fn add_joint_root_with_offset() {
    let input = write_temp_model("add-root");
    let out = temp_path("add-root-out.wom");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "NewRoot",
        "--out",
        out.to_str().unwrap(),
        "--offset",
        "1,2,3",
    ]);
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let model = WomModel::read(&std::fs::read(&out).unwrap()).unwrap();
    let _ = std::fs::remove_file(&out);

    let joint = model.joints.iter().find(|j| j.name == "NewRoot").unwrap();
    assert_eq!(joint.parent_name, "");
    assert!(!joint.is_child_of_blend);
    assert_eq!(joint.bind_offset, Matrix4::translation(1.0, 2.0, 3.0));
    assert_eq!(joint.bind_matrix, Matrix4::translation(1.0, 2.0, 3.0));
}

#[test]
fn add_joint_child_with_offset() {
    let input = write_temp_model("add-child");
    let out = temp_path("add-child-out.wom");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "NewChild",
        "--out",
        out.to_str().unwrap(),
        "--parent",
        "Spine",
        "--offset",
        "0.5,-1,2",
    ]);
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let model = WomModel::read(&std::fs::read(&out).unwrap()).unwrap();
    let _ = std::fs::remove_file(&out);

    let parent = model.joints.iter().find(|j| j.name == "Spine").unwrap();
    let joint = model.joints.iter().find(|j| j.name == "NewChild").unwrap();
    assert_eq!(joint.parent_name, "Spine");
    assert_eq!(joint.bind_offset, Matrix4::translation(0.5, -1.0, 2.0));
    assert_eq!(
        joint.bind_matrix,
        parent.bind_matrix.mul(&Matrix4::translation(0.5, -1.0, 2.0))
    );
}

#[test]
fn add_joint_default_output_replaces_wom_extension() {
    let input = write_temp_model("default-out");
    let expected = input.with_file_name(format!(
        "{}-modified.wom",
        input.file_stem().unwrap().to_str().unwrap()
    ));
    let output = run_add_joint(&[input.to_str().unwrap(), "Extra"]);
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(expected.exists());
    let model = WomModel::read(&std::fs::read(&expected).unwrap()).unwrap();
    let _ = std::fs::remove_file(&expected);
    assert!(model.joints.iter().any(|j| j.name == "Extra"));
}

#[test]
fn add_joint_preserves_existing_geometry_and_skinning() {
    let input = write_temp_model("preserve");
    let out = temp_path("preserve-out.wom");
    let original = WomModel::read(&std::fs::read(&input).unwrap()).unwrap();
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "Extra",
        "--out",
        out.to_str().unwrap(),
    ]);
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let modified = WomModel::read(&std::fs::read(&out).unwrap()).unwrap();
    let _ = std::fs::remove_file(&out);

    assert_eq!(modified.meshes, original.meshes);
    assert_eq!(&modified.joints[..original.joints.len()], &original.joints[..]);
    assert_eq!(modified.joints.len(), original.joints.len() + 1);
}

#[test]
fn add_joint_rejects_duplicate_name() {
    let input = write_temp_model("duplicate");
    let out = temp_path("duplicate-out.wom");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "Root",
        "--out",
        out.to_str().unwrap(),
    ]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already exists"));
}

#[test]
fn add_joint_rejects_unknown_parent() {
    let input = write_temp_model("unknown-parent");
    let out = temp_path("unknown-parent-out.wom");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "Extra",
        "--out",
        out.to_str().unwrap(),
        "--parent",
        "Missing",
    ]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not found"));
}

#[test]
fn add_joint_rejects_output_same_as_input() {
    let input = write_temp_model("same-path");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "Extra",
        "--out",
        input.to_str().unwrap(),
    ]);
    let _ = std::fs::remove_file(&input);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("same as the input"));
}

#[test]
fn add_joint_rejects_invalid_offset() {
    let input = write_temp_model("bad-offset");
    let out = temp_path("bad-offset-out.wom");
    let output = run_add_joint(&[
        input.to_str().unwrap(),
        "Extra",
        "--out",
        out.to_str().unwrap(),
        "--offset",
        "1,2",
    ]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&out);

    assert!(!output.status.success());
}
