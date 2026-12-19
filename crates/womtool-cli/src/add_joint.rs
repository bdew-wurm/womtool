use std::ffi::OsString;
use std::path::{Path, PathBuf};

use wom_format::{Joint, Matrix4, WomModel};

pub fn parse_offset(value: &str) -> Result<[f32; 3], String> {
    let parts: Vec<&str> = value.split(',').collect();
    if parts.len() != 3 {
        return Err(format!(
            "expected three comma-separated numbers (x,y,z), got {value:?}"
        ));
    }
    let mut out = [0.0f32; 3];
    for (slot, part) in out.iter_mut().zip(parts) {
        let parsed: f32 = part
            .trim()
            .parse()
            .map_err(|_| format!("invalid number {part:?} in offset {value:?}"))?;
        if !parsed.is_finite() {
            return Err(format!("offset component {part:?} is not finite"));
        }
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

fn same_file(input: &Path, output: &Path) -> bool {
    let input_abs = std::fs::canonicalize(input).unwrap_or_else(|_| input.to_path_buf());
    let output_abs = if output.exists() {
        std::fs::canonicalize(output).unwrap_or_else(|_| output.to_path_buf())
    } else {
        let parent = output.parent().filter(|p| !p.as_os_str().is_empty());
        let base = match parent {
            Some(parent) => std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf()),
            None => std::env::current_dir().unwrap_or_default(),
        };
        match output.file_name() {
            Some(name) => base.join(name),
            None => base,
        }
    };
    input_abs == output_abs
}

pub fn add_joint(
    filename: &Path,
    joint_name: &str,
    out: Option<&Path>,
    parent: Option<&str>,
    offset: [f32; 3],
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if joint_name.is_empty() {
        return Err("joint name must not be empty".into());
    }

    let data = std::fs::read(filename)?;
    let mut model = WomModel::read(&data)?;

    if model.joints.iter().any(|j| j.name == joint_name) {
        return Err(format!("joint {joint_name:?} already exists").into());
    }

    let parent_joint = match parent {
        Some(parent_name) => {
            let found = model
                .joints
                .iter()
                .find(|j| j.name == parent_name)
                .ok_or_else(|| format!("parent joint {parent_name:?} not found"))?;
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

    if same_file(filename, &output) {
        return Err(format!(
            "output path {} is the same as the input file; refusing to overwrite input",
            output.display()
        )
        .into());
    }

    let bytes = model.to_bytes()?;
    std::fs::write(&output, bytes)?;
    Ok(output)
}
