use std::path::Path;

use anyhow::{Result, bail};

pub fn same_file(input: &Path, output: &Path) -> bool {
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

pub fn ensure_distinct_paths(input: &Path, output: &Path) -> Result<()> {
    if same_file(input, output) {
        bail!(
            "output path {} is the same as the input file; refusing to overwrite input",
            output.display()
        );
    }
    Ok(())
}
