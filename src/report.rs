use std::collections::BTreeMap;
use std::fs;

use crate::config::SnapshotConfig;
use crate::discover::DiscoveryReport;
use crate::filters::SkipReason;

pub fn print_report(config: &SnapshotConfig, report: &DiscoveryReport, created: bool) {
    if config.verbose || config.dry_run {
        for entry in &report.files {
            println!("include {}", entry.relative_path.display());
        }

        if config.verbose {
            for skipped in &report.skipped {
                println!(
                    "skip {} ({})",
                    skipped.path.display(),
                    skipped.reason.label()
                );
            }
        }
    }

    if created {
        println!("Created {}", config.output.display());
    } else {
        println!("Dry run: archive was not created");
        println!("Would create {}", config.output.display());
    }

    println!(
        "Included: {} files ({})",
        report.files.len(),
        format_bytes(report.total_bytes())
    );

    if !report.skipped.is_empty() {
        println!("Skipped: {} files/directories", report.skipped.len());
        for (reason, count) in skipped_counts(report) {
            println!("Skipped by {}: {}", reason.label(), count);
        }
    }

    if created {
        if let Ok(metadata) = fs::metadata(&config.output) {
            println!("Archive size: {}", format_bytes(metadata.len()));
        }
    }
}

fn skipped_counts(report: &DiscoveryReport) -> BTreeMap<SkipReason, usize> {
    let mut counts = BTreeMap::new();

    for skipped in &report.skipped {
        *counts.entry(skipped.reason).or_insert(0) += 1;
    }

    counts
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let bytes = bytes as f64;

    if bytes >= GIB {
        format!("{:.1} GiB", bytes / GIB)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes / MIB)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes / KIB)
    } else {
        format!("{} B", bytes as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1024), "1.0 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MiB");
    }
}
