//! Starter kit domain: deciding which `airesources` entries are starter kits
//! and presenting them to users.

/// A raw directory entry as observed by the shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
}

impl DirEntry {
    pub fn new(name: impl Into<String>, is_dir: bool) -> Self {
        Self {
            name: name.into(),
            is_dir,
        }
    }
}

/// A starter kit as presented to users.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarterKitInfo {
    pub name: String,
    pub language: String,
}

/// Returns whether `name` could be a starter kit directory.
///
/// The shell uses this to skip hidden and meta entries before inspecting them;
/// [`list`] applies the same rule.
#[must_use]
pub fn is_candidate(name: &str) -> bool {
    !is_hidden_or_meta(name)
}

/// Filters raw directory entries down to the starter kits, sorted by name.
///
/// The shell reads the directory; the rules about what counts as a starter kit
/// live here.
#[must_use]
pub fn list(entries: impl IntoIterator<Item = DirEntry>) -> Vec<StarterKitInfo> {
    let mut starterkits: Vec<StarterKitInfo> = entries
        .into_iter()
        .filter(|entry| entry.is_dir)
        .filter(|entry| is_candidate(&entry.name))
        .map(|entry| StarterKitInfo {
            language: pretty_language(&entry.name),
            name: entry.name,
        })
        .collect();

    starterkits.sort_by(|a, b| a.name.cmp(&b.name));
    starterkits
}

fn is_hidden_or_meta(name: &str) -> bool {
    name.starts_with('.') || matches!(name, "README.MD" | "starterkitdocs")
}

fn pretty_language(directory: &str) -> String {
    match directory {
        "ML-StarterBot-Python" => return "Python 3 (ML)".to_string(),
        "CSharp" => return "C#".to_string(),
        "FSharp" => return "F#".to_string(),
        _ => {}
    }

    // "Python3" -> "Python 3", "Cython3" -> "Cython 3".
    if let Some(last) = directory.chars().last()
        && last.is_ascii_digit()
    {
        let prefix = &directory[..directory.len() - last.len_utf8()];
        return format!("{prefix} {last}");
    }

    directory.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, is_dir: bool) -> DirEntry {
        DirEntry::new(name, is_dir)
    }

    #[test]
    fn only_visible_directories_are_starter_kits() {
        let kits = list([
            entry("Python3", true),
            entry("C++", true),
            entry(".git", true),
            entry("README.MD", false),
            entry("starterkitdocs", false),
            entry("some-file.txt", false),
        ]);

        assert_eq!(
            kits,
            vec![
                StarterKitInfo {
                    name: "C++".to_string(),
                    language: "C++".to_string(),
                },
                StarterKitInfo {
                    name: "Python3".to_string(),
                    language: "Python 3".to_string(),
                },
            ]
        );
    }

    #[test]
    fn candidate_names_exclude_hidden_and_meta_entries() {
        assert!(is_candidate("Python3"));
        assert!(!is_candidate(".git"));
        assert!(!is_candidate("README.MD"));
        assert!(!is_candidate("starterkitdocs"));
    }

    #[test]
    fn meta_directories_are_excluded() {
        let kits = list([entry("README.MD", true), entry("starterkitdocs", true)]);
        assert_eq!(kits, Vec::new());
    }

    #[test]
    fn languages_are_pretty_printed() {
        let cases = [
            ("ML-StarterBot-Python", "Python 3 (ML)"),
            ("CSharp", "C#"),
            ("FSharp", "F#"),
            ("Python3", "Python 3"),
            ("Cython3", "Cython 3"),
            ("Haskell", "Haskell"),
            ("C++", "C++"),
        ];

        for (directory, expected) in cases {
            assert_eq!(pretty_language(directory), expected, "for {directory}");
        }
    }
}
