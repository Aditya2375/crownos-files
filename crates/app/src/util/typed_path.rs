//! Typed paths: what the location bar and the search box accept as a place to go to.

use std::{
    ffi::OsString,
    path::{Component, Path, PathBuf},
};

/// What a typed path points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// A folder to open.
    Folder(PathBuf),
    /// A file: its folder opens with it selected.
    File { parent: PathBuf, name: OsString },
    /// Nothing is there, or it cannot be read.
    Missing,
}

/// Whether `typed` is meant as a path rather than a search: it starts with `/`, `~`, `./` or `../`
/// (or is just `~`, `.` or `..`).
pub fn looks_like_path(typed: &str) -> bool {
    let typed = typed.trim();
    typed.starts_with('/')
        || typed.starts_with("./")
        || typed.starts_with("../")
        || matches!(typed, "." | ".." | "~")
        || typed.starts_with("~/")
}

/// The absolute path `typed` names: `~` is the home folder, and a relative path is taken from
/// `base` (the open folder), not from the process's working directory. `.` and `..` are
/// resolved by name, so the result is the path to show and to keep in the history.
pub fn resolve(typed: &str, home: Option<&Path>, base: &Path) -> PathBuf {
    let typed = typed.trim();
    let joined = match (typed.strip_prefix('~'), home) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with('/') => {
            home.join(rest.trim_start_matches('/'))
        }
        _ => base.join(typed),
    };
    let mut resolved = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other),
        }
    }
    resolved
}

/// What is at `path`, following links.
pub fn classify(path: PathBuf) -> Typed {
    match std::fs::metadata(&path) {
        Ok(meta) if meta.is_dir() => Typed::Folder(path),
        Ok(_) => match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => Typed::File {
                parent: parent.to_path_buf(),
                name: name.to_os_string(),
            },
            _ => Typed::Missing,
        },
        Err(_) => Typed::Missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_paths_are_taken_for_paths() {
        for typed in [
            "/etc",
            "~",
            "~/Downloads",
            "./src",
            "../src",
            "..",
            ".",
            " /etc ",
        ] {
            assert!(looks_like_path(typed), "{typed}");
        }
        for typed in ["", "report", "~user", "a/b", ".hidden", "..foo", "tag:work"] {
            assert!(!looks_like_path(typed), "{typed}");
        }
    }

    #[test]
    fn home_and_relative_paths_resolve_against_the_open_folder() {
        let home = Path::new("/home/ada");
        let base = Path::new("/home/ada/projects/crown");
        assert_eq!(resolve("/etc", Some(home), base), Path::new("/etc"));
        assert_eq!(resolve("~", Some(home), base), home);
        assert_eq!(
            resolve("~/Downloads/", Some(home), base),
            Path::new("/home/ada/Downloads")
        );
        assert_eq!(
            resolve("../src", Some(home), base),
            Path::new("/home/ada/projects/src")
        );
        assert_eq!(resolve("./a/./b", Some(home), base), base.join("a/b"));
        assert_eq!(resolve("../../../../..", Some(home), base), Path::new("/"));
        assert_eq!(
            resolve("  /usr/share ", None, base),
            Path::new("/usr/share")
        );
    }

    #[test]
    fn without_a_home_folder_a_tilde_is_not_expanded() {
        assert_eq!(
            resolve("~/x", None, Path::new("/srv")),
            Path::new("/srv/~/x")
        );
    }

    #[test]
    fn classify_tells_folders_files_and_nothing_apart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("note.txt");
        std::fs::write(&file, "x").expect("a file");
        assert_eq!(
            classify(dir.path().to_path_buf()),
            Typed::Folder(dir.path().to_path_buf())
        );
        assert_eq!(
            classify(file),
            Typed::File {
                parent: dir.path().to_path_buf(),
                name: "note.txt".into()
            }
        );
        assert_eq!(classify(dir.path().join("missing")), Typed::Missing);
    }
}
