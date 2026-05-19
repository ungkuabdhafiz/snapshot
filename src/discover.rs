use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::config::SnapshotConfig;
use crate::filters::{should_include_file, FileFilterResult, SkipReason};

#[derive(Debug)]
pub struct SnapshotEntry {
    pub absolute_path: PathBuf,
    pub relative_path: PathBuf,
    pub size: u64,
}

#[derive(Debug)]
pub struct SkippedEntry {
    pub path: PathBuf,
    pub reason: SkipReason,
}

#[derive(Debug, Default)]
pub struct DiscoveryReport {
    pub files: Vec<SnapshotEntry>,
    pub skipped: Vec<SkippedEntry>,
}

impl DiscoveryReport {
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|entry| entry.size).sum()
    }
}

pub fn discover_files(config: &SnapshotConfig) -> anyhow::Result<DiscoveryReport> {
    let mut report = DiscoveryReport::default();
    let output = comparable_path(&config.output);
    let mut walker = WalkDir::new(&config.source_dir)
        .follow_links(config.follow_symlinks)
        .into_iter();

    while let Some(entry) = walker.next() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                report.skipped.push(SkippedEntry {
                    path: error
                        .path()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| config.source_dir.clone()),
                    reason: SkipReason::WalkError,
                });
                continue;
            }
        };

        if entry.depth() == 0 {
            continue;
        }

        let path = entry.path();

        if entry.file_type().is_dir() {
            if is_excluded_dir(path, config) {
                report.skipped.push(SkippedEntry {
                    path: path.to_path_buf(),
                    reason: SkipReason::DirectoryExcluded,
                });
                walker.skip_current_dir();
            }
            continue;
        }

        if !entry.file_type().is_file() {
            continue;
        }

        if comparable_path(path) == output {
            report.skipped.push(SkippedEntry {
                path: path.to_path_buf(),
                reason: SkipReason::OutputArchive,
            });
            continue;
        }

        let metadata = entry.metadata()?;
        let size = metadata.len();
        let relative_path = path.strip_prefix(&config.source_dir)?.to_path_buf();

        match should_include_file(
            &relative_path,
            size,
            config.max_size,
            &config.include_extensions,
            &config.exclude_extensions,
        ) {
            FileFilterResult::Include => report.files.push(SnapshotEntry {
                absolute_path: path.to_path_buf(),
                relative_path,
                size,
            }),
            FileFilterResult::Skip(reason) => report.skipped.push(SkippedEntry {
                path: path.to_path_buf(),
                reason,
            }),
        }
    }

    Ok(report)
}

fn is_excluded_dir(path: &Path, config: &SnapshotConfig) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| config.exclude_dirs.contains(&name.to_ascii_lowercase()))
        .unwrap_or(false)
}

fn comparable_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use crate::cli::ArchiveFormat;

    use super::*;

    fn test_config(root: &Path) -> SnapshotConfig {
        SnapshotConfig {
            source_dir: root.to_path_buf(),
            output: root.join("snapshot.zip"),
            format: ArchiveFormat::Zip,
            max_size: None,
            include_extensions: Default::default(),
            exclude_extensions: Default::default(),
            exclude_dirs: [".git".to_string()].into_iter().collect(),
            dry_run: false,
            force: false,
            verbose: false,
            follow_symlinks: false,
        }
    }

    #[test]
    fn discovers_nested_files_and_skips_git() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::create_dir(root.join(".git")).unwrap();
        fs::write(root.join(".git/config"), "ignored").unwrap();

        let report = discover_files(&test_config(root)).unwrap();

        assert_eq!(report.files.len(), 1);
        assert_eq!(report.files[0].relative_path, PathBuf::from("src/main.rs"));
        assert_eq!(report.skipped.len(), 1);
        assert_eq!(report.skipped[0].reason, SkipReason::DirectoryExcluded);
    }

    #[test]
    fn applies_size_and_extension_filters() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join("small.py"), "abc").unwrap();
        fs::write(root.join("large.py"), "abcdef").unwrap();
        fs::write(root.join("data.csv"), "abc").unwrap();

        let mut config = test_config(root);
        config.max_size = Some(3);
        config.exclude_extensions = ["csv".to_string()].into_iter().collect();

        let report = discover_files(&config).unwrap();

        assert_eq!(report.files.len(), 1);
        assert_eq!(report.files[0].relative_path, PathBuf::from("small.py"));
        assert_eq!(report.skipped.len(), 2);
    }
}
