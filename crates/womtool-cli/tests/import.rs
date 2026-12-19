mod common;

use common::{run_womtool, synthetic_model, temp_path, write_temp_model};
use wom_format::WomModel;

fn write_temp_json(path: &std::path::Path) {
    let json = serde_json::to_string_pretty(&synthetic_model()).unwrap();
    std::fs::write(path, json).unwrap();
}

#[test]
fn import_converts_json_to_wom() {
    let json = temp_path("import-basic.json");
    let out = temp_path("import-basic-out.wom");
    write_temp_json(&json);

    let output = run_womtool("import", &[json.to_str().unwrap(), out.to_str().unwrap()]);
    let _ = std::fs::remove_file(&json);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let model = WomModel::read(&std::fs::read(&out).unwrap()).unwrap();
    let _ = std::fs::remove_file(&out);
    assert_eq!(model, synthetic_model());
}

#[test]
fn import_accepts_explicit_format() {
    let json = temp_path("import-explicit-format.data");
    let out = temp_path("import-explicit-format-out.wom");
    write_temp_json(&json);

    let output = run_womtool(
        "import",
        &["-f", "JSON", json.to_str().unwrap(), out.to_str().unwrap()],
    );
    let _ = std::fs::remove_file(&json);

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let model = WomModel::read(&std::fs::read(&out).unwrap()).unwrap();
    let _ = std::fs::remove_file(&out);
    assert_eq!(model, synthetic_model());
}

#[test]
fn import_rejects_unknown_format() {
    let input = temp_path("import-bad-format.txt");
    let out = temp_path("import-bad-format-out.wom");
    std::fs::write(&input, "whatever").unwrap();
    let output = run_womtool("import", &[input.to_str().unwrap(), out.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&out);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported format"));
}

#[test]
fn import_rejects_output_same_as_input() {
    let input = temp_path("import-same.json");
    write_temp_json(&input);
    let output = run_womtool("import", &[input.to_str().unwrap(), input.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("same as the input"));
}

#[test]
fn export_import_roundtrips_wom_via_json() {
    let input = write_temp_model("json-roundtrip");
    let json = temp_path("json-roundtrip.json");
    let roundtrip = temp_path("json-roundtrip-out.wom");
    let original = synthetic_model();

    let output = run_womtool("export", &[input.to_str().unwrap(), json.to_str().unwrap()]);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));

    let output = run_womtool("import", &[json.to_str().unwrap(), roundtrip.to_str().unwrap()]);
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&json);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));

    let reimported = WomModel::read(&std::fs::read(&roundtrip).unwrap()).unwrap();
    let _ = std::fs::remove_file(&roundtrip);
    assert_eq!(reimported, original);
}

#[test]
fn export_then_import_restores_exact_bytes() {
    let input = write_temp_model("json-bytes");
    let original = std::fs::read(&input).unwrap();
    let json = temp_path("json-bytes.json");
    let roundtrip = temp_path("json-bytes-out.wom");

    let output = run_womtool("export", &[input.to_str().unwrap(), json.to_str().unwrap()]);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let output = run_womtool("import", &[json.to_str().unwrap(), roundtrip.to_str().unwrap()]);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));

    let reimported = std::fs::read(&roundtrip).unwrap();
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&json);
    let _ = std::fs::remove_file(&roundtrip);
    assert_eq!(original, reimported);
}
