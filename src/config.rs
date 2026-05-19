use std::collections::HashSet;
use std::env;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context};
use chrono::Local;

use crate::cli::{ArchiveFormat, Cli};
use crate::filters::normalize_extension;

#[derive(Debug)]
pub struct SnapshotConfig {
    pub source_dir: PathBuf,
    pub output: PathBuf,
    pub format: ArchiveFormat,
    pub max_size: Option<u64>,
    pub include_extensions: HashSet<String>,
    pub exclude_extensions: HashSet<String>,
    pub exclude_dirs: HashSet<String>,
    pub dry_run: bool,
    pub force: bool,
    pub verbose: bool,
    pub follow_symlinks: bool,
}

impl SnapshotConfig {
    pub fn from_cli(cli: Cli) -> anyhow::Result<Self> {
        let source_dir = cli
            .path
            .canonicalize()
            .with_context(|| format!("source path does not exist: {}", cli.path.display()))?;

        if !source_dir.is_dir() {
            bail!("source path is not a directory: {}", source_dir.display());
        }

        let output = match cli.output {
            Some(path) => normalize_output_path(&path)?,
            None => default_output_path(&source_dir, cli.format)?,
        };

        if output.exists() && !cli.force && !cli.dry_run {
            bail!(
                "output archive already exists: {} (use --force to overwrite)",
                output.display()
            );
        }

        let mut exclude_dirs = normalize_names(cli.exclude_dirs);
        if !cli.include_git {
            exclude_dirs.insert(".git".to_string());
        }

        Ok(Self {
            source_dir,
            output,
            format: cli.format,
            max_size: cli.size,
            include_extensions: normalize_extensions(cli.include),
            exclude_extensions: normalize_extensions(cli.exclude),
            exclude_dirs,
            dry_run: cli.dry_run,
            force: cli.force,
            verbose: cli.verbose,
            follow_symlinks: cli.follow_symlinks,
        })
    }
}

fn normalize_output_path(path: &Path) -> anyhow::Result<PathBuf> {
    let output = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()?.join(path)
    };

    Ok(output)
}

fn default_output_path(source_dir: &Path, format: ArchiveFormat) -> anyhow::Result<PathBuf> {
    let folder_name = source_dir
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("folder");
    let timestamp = Local::now().format("%Y-%m-%d-%H%M%S");
    let version = env!("CARGO_PKG_VERSION");
    let prefix = if folder_name.eq_ignore_ascii_case("snapshot") {
        "snapshot".to_string()
    } else {
        format!("{folder_name}-snapshot")
    };
    let filename = format!("{prefix}-{timestamp}-v{version}.{}", format.extension());

    Ok(env::current_dir()?.join(filename))
}

fn normalize_extensions(values: Vec<String>) -> HashSet<String> {
    values
        .into_iter()
        .filter_map(|value| normalize_extension(&value))
        .collect()
}

fn normalize_names(values: Vec<String>) -> HashSet<String> {
    values
        .into_iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect()
}
