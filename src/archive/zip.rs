use std::fs::{self, File};
use std::io;
use std::path::{Component, Path};

use anyhow::{bail, Context};
use zip::write::{SimpleFileOptions, ZipWriter};
use zip::CompressionMethod;

use crate::config::SnapshotConfig;
use crate::discover::SnapshotEntry;

pub fn write_zip(config: &SnapshotConfig, entries: &[SnapshotEntry]) -> anyhow::Result<()> {
    if config.output.exists() && !config.force {
        bail!(
            "output archive already exists: {} (use --force to overwrite)",
            config.output.display()
        );
    }

    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create output directory: {}", parent.display()))?;
    }

    let output = File::create(&config.output).with_context(|| {
        format!(
            "failed to create output archive: {}",
            config.output.display()
        )
    })?;
    let mut archive = ZipWriter::new(output);

    for entry in entries {
        let archive_name = archive_path(&entry.relative_path)?;
        let mut options =
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&entry.absolute_path)?.permissions().mode();
            options = options.unix_permissions(mode);
        }

        archive
            .start_file(archive_name, options)
            .with_context(|| format!("failed to add {}", entry.relative_path.display()))?;
        let mut file = File::open(&entry.absolute_path)
            .with_context(|| format!("failed to open {}", entry.absolute_path.display()))?;
        io::copy(&mut file, &mut archive)
            .with_context(|| format!("failed to write {}", entry.relative_path.display()))?;
    }

    archive.finish()?;

    Ok(())
}

fn archive_path(path: &Path) -> anyhow::Result<String> {
    let mut parts = Vec::new();

    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => bail!("unsupported archive path: {}", path.display()),
        }
    }

    if parts.is_empty() {
        bail!("empty archive path");
    }

    Ok(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_paths_to_zip_paths() {
        assert_eq!(
            archive_path(Path::new("src").join("main.rs").as_path()).unwrap(),
            "src/main.rs"
        );
    }
}
