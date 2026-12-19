use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use wom_format::{Joint, Matrix4, WomModel};

use crate::utils::ensure_distinct_paths;

pub fn parse_offset(value: &str) -> Result<[f32; 3]> {
    let parts: Vec<&str> = value.split(',').collect();
    ensure!(
        parts.len() == 3,
        "expected three comma-separated numbers (x,y,z), got {value:?}"
    );
    let mut out = [0.0f32; 3];
    for (slot, part) in out.iter_mut().zip(parts) {
        let parsed: f32 = part
            .trim()
            .parse()
            .with_context(|| format!("invalid number {part:?} in offset {value:?}"))?;
        ensure!(parsed.is_finite(), "offset component {part:?} is not finite");
        *slot = parsed;
    }
    Ok(out)
}

pub fn default_output_path(input: &Path) -> PathBuf {
    let is_wom = input
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("wom"));
    if is_wom {
        let mut name = input
            .file_stem()
            .map(OsString::from)
            .unwrap_or_default();
        name.push("-modified.wom");
        input.with_file_name(name)
    } else {
        let mut name = input
            .file_name()
            .map(OsString::from)
            .unwrap_or_default();
        name.push("-modified.wom");
        input.with_file_name(name)
    }
}

pub fn add_joint(
    filename: &Path,
    joint_name: &str,
    out: Option<&Path>,
    parent: Option<&str>,
    offset: [f32; 3],
) -> Result<PathBuf> {
    if joint_name.is_empty() {
        bail!("joint name must not be empty");
    }

    let data = std::fs::read(filename)
        .with_context(|| format!("failed to read {}", filename.display()))?;
    let mut model = WomModel::read(&data)?;

    if model.joints.iter().any(|j| j.name == joint_name) {
        bail!("joint {joint_name:?} already exists");
    }

    let parent_joint = match parent {
        Some(parent_name) => {
            let found = model
                .joints
                .iter()
                .find(|j| j.name == parent_name)
                .with_context(|| format!("parent joint {parent_name:?} not found"))?;
            Some(found.clone())
        }
        None => None,
    };

    let bind_offset = Matrix4::translation(offset[0], offset[1], offset[2]);
    let (parent_name, bind_matrix, is_child_of_blend) = match &parent_joint {
        Some(parent_joint) => (
            parent_joint.name.clone(),
            parent_joint.bind_matrix.mul(&bind_offset),
            parent_joint.is_child_of_blend,
        ),
        None => (String::new(), bind_offset, false),
    };

    model.joints.push(Joint {
        name: joint_name.to_string(),
        parent_name,
        is_child_of_blend,
        bind_matrix,
        bind_offset,
    });

    let output = match out {
        Some(path) => path.to_path_buf(),
        None => default_output_path(filename),
    };

    ensure_distinct_paths(filename, &output)?;

    let bytes = model.to_bytes()?;
    std::fs::write(&output, bytes)
        .with_context(|| format!("failed to write {}", output.display()))?;
    Ok(output)
}
