mod archive;
mod cli;
mod config;
mod discover;
mod filters;
mod report;
mod size;

use anyhow::Context;
use clap::Parser;

use crate::archive::write_archive;
use crate::cli::Cli;
use crate::config::SnapshotConfig;
use crate::discover::discover_files;
use crate::report::print_report;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let config = SnapshotConfig::from_cli(cli)?;
    let report = discover_files(&config).context("failed to discover files")?;

    if config.dry_run {
        print_report(&config, &report, false);
        return Ok(());
    }

    write_archive(&config, &report.files).context("failed to write archive")?;
    print_report(&config, &report, true);

    Ok(())
}
