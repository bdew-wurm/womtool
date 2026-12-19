use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use wom_format::WomModel;

use crate::utils::ensure_distinct_paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
}

impl Format {
    fn from_name(name: &str) -> Result<Self> {
        match name.to_ascii_lowercase().as_str() {
            "json" => Ok(Format::Json),
            _ => bail!("unsupported format {name:?}; supported formats: json"),
        }
    }

    fn from_path(path: &Path, explicit: Option<&str>) -> Result<Self> {
        match explicit {
            Some(name) => Self::from_name(name),
            None => match path.extension().and_then(|ext| ext.to_str()) {
                Some(ext) => Self::from_name(ext),
                None => bail!(
                    "could not determine format from {} (no file extension); use --format",
                    path.display()
                ),
            },
        }
    }
}

pub fn import(fromfile: &Path, tofile: &Path, format: Option<&str>) -> Result<PathBuf> {
    ensure_distinct_paths(fromfile, tofile)?;
    let format = Format::from_path(fromfile, format)?;

    let data = std::fs::read_to_string(fromfile)
        .with_context(|| format!("failed to read {}", fromfile.display()))?;
    let model = match format {
        Format::Json => serde_json::from_str::<WomModel>(&data)
            .with_context(|| format!("failed to parse {}", fromfile.display()))?,
    };
    let bytes = model.to_bytes()?;
    std::fs::write(tofile, bytes)
        .with_context(|| format!("failed to write {}", tofile.display()))?;
    Ok(tofile.to_path_buf())
}

pub fn export(fromfile: &Path, tofile: &Path, format: Option<&str>) -> Result<PathBuf> {
    ensure_distinct_paths(fromfile, tofile)?;
    let format = Format::from_path(tofile, format)?;

    let data = std::fs::read(fromfile)
        .with_context(|| format!("failed to read {}", fromfile.display()))?;
    let model = WomModel::read(&data)?;
    match format {
        Format::Json => {
            let json = serde_json::to_string_pretty(&model)?;
            std::fs::write(tofile, format!("{json}\n"))
                .with_context(|| format!("failed to write {}", tofile.display()))?;
        }
    }
    Ok(tofile.to_path_buf())
}
