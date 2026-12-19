mod common;

use common::{run_womtool, synthetic_model, temp_path, write_temp_model};
use wom_format::WomModel;

#[test]
fn export_writes_pretty_json() {
    let input = write_temp_model("export-pretty");
    let json = temp_path("export-pretty.json");
    let output = run_womtool("export", &[input.to_str().unwrap(), json.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let json_text = std::fs::read_to_string(&json).unwrap();
    let _ = std::fs::remove_file(&json);

    assert!(json_text.contains("\n  \"meshes\": ["), "JSON should be pretty printed");
    assert!(json_text.contains("\"BodyMesh\""));
    let exported: WomModel = serde_json::from_str(&json_text).unwrap();
    assert_eq!(exported, synthetic_model());
}

#[test]
fn export_accepts_explicit_format() {
    let input = write_temp_model("export-explicit-format");
    let json = temp_path("export-explicit-format.data");
    let output = run_womtool(
        "export",
        &["--format", "json", input.to_str().unwrap(), json.to_str().unwrap()],
    );
    let _ = std::fs::remove_file(&input);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let exported: WomModel =
        serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    let _ = std::fs::remove_file(&json);
    assert_eq!(exported, synthetic_model());
}

#[test]
fn export_rejects_unknown_format() {
    let input = write_temp_model("export-bad-format");
    let out = temp_path("export-bad-format-out.txt");
    let output = run_womtool("export", &[input.to_str().unwrap(), out.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported format"));
}

#[test]
fn export_rejects_output_same_as_input() {
    let input = write_temp_model("export-same");
    let output = run_womtool("export", &[input.to_str().unwrap(), input.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("same as the input"));
}
