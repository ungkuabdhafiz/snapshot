use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FileFilterResult {
    Include,
    Skip(SkipReason),
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SkipReason {
    DirectoryExcluded,
    ExcludedExtension,
    IncludeExtensionMismatch,
    OutputArchive,
    TooLarge,
    WalkError,
}

impl SkipReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::DirectoryExcluded => "directory excluded",
            Self::ExcludedExtension => "extension excluded",
            Self::IncludeExtensionMismatch => "extension not included",
            Self::OutputArchive => "output archive",
            Self::TooLarge => "too large",
            Self::WalkError => "walk error",
        }
    }
}

pub fn normalize_extension(value: &str) -> Option<String> {
    let normalized = value
        .trim()
        .trim_start_matches('.')
        .trim()
        .to_ascii_lowercase();

    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

pub fn file_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .and_then(normalize_extension)
}

pub fn should_include_file(
    path: &Path,
    size: u64,
    max_size: Option<u64>,
    include_extensions: &HashSet<String>,
    exclude_extensions: &HashSet<String>,
) -> FileFilterResult {
    if max_size.is_some_and(|limit| size > limit) {
        return FileFilterResult::Skip(SkipReason::TooLarge);
    }

    let extension = file_extension(path);

    if !include_extensions.is_empty()
        && !extension
            .as_ref()
            .is_some_and(|extension| include_extensions.contains(extension))
    {
        return FileFilterResult::Skip(SkipReason::IncludeExtensionMismatch);
    }

    if extension
        .as_ref()
        .is_some_and(|extension| exclude_extensions.contains(extension))
    {
        return FileFilterResult::Skip(SkipReason::ExcludedExtension);
    }

    FileFilterResult::Include
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_extensions() {
        assert_eq!(normalize_extension(" .CSV "), Some("csv".to_string()));
        assert_eq!(normalize_extension("rs"), Some("rs".to_string()));
        assert_eq!(normalize_extension("."), None);
    }

    #[test]
    fn rejects_files_larger_than_limit() {
        let result = should_include_file(
            Path::new("data.csv"),
            11,
            Some(10),
            &HashSet::new(),
            &HashSet::new(),
        );

        assert_eq!(result, FileFilterResult::Skip(SkipReason::TooLarge));
    }

    #[test]
    fn applies_include_before_exclude() {
        let include = HashSet::from(["py".to_string()]);
        let exclude = HashSet::from(["csv".to_string()]);

        let result = should_include_file(Path::new("data.csv"), 1, None, &include, &exclude);

        assert_eq!(
            result,
            FileFilterResult::Skip(SkipReason::IncludeExtensionMismatch)
        );
    }
}
