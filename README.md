# snapshot

`snapshot` is a small Rust CLI for archiving a filtered copy of a folder.

It is meant for practical backup snapshots when a project folder contains files
that may not be tracked by Git, may be accidentally ignored, or simply need to be
bundled for cloud/archive storage.

Current version: `0.1.0`

## Features

- Create ZIP archives from a folder.
- Recursively include files from subfolders.
- Filter files by maximum size.
- Include only selected file extensions.
- Exclude selected file extensions.
- Exclude directories by name.
- Exclude `.git` by default.
- Preserve relative paths inside the archive.
- Refuse to overwrite existing archives unless `--force` is used.
- Preview the snapshot with `--dry-run`.

## Install

Build locally with Cargo:

```bash
cargo build --release
```

The binary will be available at:

```bash
target/release/snapshot
```

## Usage

Snapshot the current folder into a ZIP archive:

```bash
snapshot --format=zip
```

Only include files up to 10 MiB:

```bash
snapshot --format=zip --size=10mb
```

Exclude CSV and Parquet files:

```bash
snapshot --format=zip --exclude=csv,parquet
```

Only include Python files:

```bash
snapshot --format=zip --include=py
```

Snapshot another folder:

```bash
snapshot /path/to/project --format=zip --size=10mb
```

Write to a custom output path:

```bash
snapshot --format=zip --output ~/backups/project.zip
```

Preview what would be archived:

```bash
snapshot --format=zip --include=rs,toml --dry-run
```

## Options

```text
snapshot [PATH] [OPTIONS]
```

| Option | Description |
| --- | --- |
| `PATH` | Folder to snapshot. Defaults to the current directory. |
| `--format zip` | Archive format. `zip` is the only supported format in `0.1.0`. |
| `--size <LIMIT>` | Maximum file size to include, such as `500kb`, `10mb`, or `2gb`. |
| `--include <EXTS>` | Comma-separated extensions to include, such as `py,rs,toml`. |
| `--exclude <EXTS>` | Comma-separated extensions to exclude, such as `csv,parquet`. |
| `--exclude-dir <DIRS>` | Comma-separated directory names to skip. |
| `--include-git` | Include the `.git` directory. By default, `.git` is skipped. |
| `--output <FILE>` | Output archive path. |
| `--dry-run` | Print what would be archived without writing an archive. |
| `--force` | Overwrite an existing output archive. |
| `--verbose` | Print included and skipped files. |
| `--follow-symlinks` | Follow symbolic links while walking the folder. |
| `--version` | Print the binary version. |
| `--help` | Print CLI help. |

## Default Archive Name

When `--output` is not provided, `snapshot` creates a name using the folder name,
timestamp, and binary version:

```text
<folder>-snapshot-YYYY-MM-DD-HHMMSS-v0.1.0.zip
```

For a folder named `snapshot`, the duplicated prefix is avoided:

```text
snapshot-YYYY-MM-DD-HHMMSS-v0.1.0.zip
```

## Notes

`snapshot` does not read `.gitignore` by default. This is intentional: one of the
main use cases is backing up files that may be ignored accidentally.

The generated output archive is skipped automatically if it is inside the source
folder.

## Roadmap

- `0.2.0`: Add `tar` and `tar.gz` archive formats.
- `0.3.0`: Add richer path and glob filtering.
- `0.4.0`: Add optional `snapshot.toml` config support.
- `1.0.0`: Stabilize the CLI contract.
