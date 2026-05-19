mod zip;

use crate::cli::ArchiveFormat;
use crate::config::SnapshotConfig;
use crate::discover::SnapshotEntry;

pub fn write_archive(config: &SnapshotConfig, entries: &[SnapshotEntry]) -> anyhow::Result<()> {
    match config.format {
        ArchiveFormat::Zip => zip::write_zip(config, entries),
    }
}
