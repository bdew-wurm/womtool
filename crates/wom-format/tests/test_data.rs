use std::path::{Path, PathBuf};

use wom_format::WomModel;

fn test_data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data")
}

fn wom_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(test_data_dir())
        .expect("test-data directory should exist")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "wom"))
        .collect();
    files.sort();
    files
}

#[test]
fn parse_and_reserialize_test_data() {
    let files = wom_files();
    if files.is_empty() {
        eprintln!("skipping: no .wom files in test-data (not shipped with the repository)");
        return;
    }
    for path in files {
        let original = std::fs::read(&path).unwrap();
        let model = WomModel::read(&original)
            .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()));

        assert!(
            !model.meshes.is_empty(),
            "{} should contain at least one mesh",
            path.display()
        );
        for mesh in &model.meshes {
            assert_eq!(
                mesh.indices.len() % 3,
                0,
                "{} mesh '{}' index count should be a multiple of 3",
                path.display(),
                mesh.name
            );
            for &index in &mesh.indices {
                assert!(
                    (index as usize) < mesh.vertices.len(),
                    "{} mesh '{}' index {index} out of range",
                    path.display(),
                    mesh.name
                );
            }
        }

        let reserialized = model.to_bytes().unwrap();
        assert_eq!(
            original,
            reserialized,
            "{} did not round-trip byte-for-byte",
            path.display()
        );
    }
}
