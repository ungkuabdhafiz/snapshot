use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::size::parse_size;

#[derive(Debug, Parser)]
#[command(
    name = "snapshot",
    version,
    about = "Archive a filtered snapshot of a folder"
)]
pub struct Cli {
    /// Folder to snapshot. Defaults to the current directory.
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// Archive format to create.
    #[arg(long, value_enum, default_value_t = ArchiveFormat::Zip)]
    pub format: ArchiveFormat,

    /// Maximum file size to include, for example 10mb, 500kb, or 2gb.
    #[arg(long, value_name = "LIMIT", value_parser = parse_size)]
    pub size: Option<u64>,

    /// Only include files with these extensions, comma-separated.
    #[arg(long, value_delimiter = ',', value_name = "EXTS")]
    pub include: Vec<String>,

    /// Exclude files with these extensions, comma-separated.
    #[arg(long, value_delimiter = ',', value_name = "EXTS")]
    pub exclude: Vec<String>,

    /// Exclude directories by name, comma-separated. .git is excluded by default.
    #[arg(long = "exclude-dir", value_delimiter = ',', value_name = "DIRS")]
    pub exclude_dirs: Vec<String>,

    /// Include the .git directory.
    #[arg(long)]
    pub include_git: bool,

    /// Output archive path. Defaults to <folder>-snapshot-<timestamp>-v<version>.zip.
    #[arg(long, value_name = "FILE")]
    pub output: Option<PathBuf>,

    /// Show what would be archived without creating an archive.
    #[arg(long)]
    pub dry_run: bool,

    /// Overwrite an existing output archive.
    #[arg(long)]
    pub force: bool,

    /// Print included files and skipped files.
    #[arg(long, short)]
    pub verbose: bool,

    /// Follow symbolic links while walking the folder.
    #[arg(long)]
    pub follow_symlinks: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum ArchiveFormat {
    Zip,
}

impl ArchiveFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
        }
    }
}
