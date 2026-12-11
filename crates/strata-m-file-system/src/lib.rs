//! `strata-m-file-system` — the portable core for the `file-system` module.
//!
//! The core owns sandbox path resolution and UTF-8 file IO under a
//! shim-supplied root directory (iOS Documents, Android files dir).
//! Native shims only supply that root and forward calls.
//!
//! The module spec (`spec/file-system.spec.ts`) maps:
//! - `writeAsStringAsync(path, contents)` → [`FileSystem::write_as_string`],
//! - `readAsStringAsync(path)` → [`FileSystem::read_as_string`],
//! - `getInfoAsync(path)` → [`FileSystem::get_info`],
//! - `makeDirectoryAsync(path)` → [`FileSystem::make_directory`],
//! - `deleteAsync(path)` → [`FileSystem::delete`].
//!
//! Legacy contract preserved: exactly one leading `/` is stripped, any
//! `..` substring is rejected (no escaping the sandbox), writes create
//! parent directories, deletes are recursive, and a missing delete
//! resolves to `None`/`null`.
//!
//! No panics: every failure is a typed [`Error`].

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// The path was empty.
    EmptyPath,
    /// The path contains `..` and would escape the sandbox root.
    EscapesSandbox(String),
    /// An underlying filesystem operation failed.
    Io(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyPath => f.write_str("file-system: path is required"),
            Self::EscapesSandbox(path) => {
                write!(f, "file-system: path escapes sandbox: {path}")
            }
            Self::Io(message) => write!(f, "file-system: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// Snapshot returned by `getInfoAsync`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// Whether the path exists.
    pub exists: bool,
    /// Whether the path is a directory.
    pub is_directory: bool,
    /// Byte size for files; `0` for directories and missing paths.
    pub size: u64,
    /// `file://` URI of the resolved absolute path.
    pub uri: String,
}

/// A sandbox rooted at one directory.
pub struct FileSystem {
    root: PathBuf,
}

impl FileSystem {
    /// Create a core rooted at `root` (supplied by the native shim as the
    /// app documents/files directory). The root is created lazily by the
    /// first write/mkdir.
    #[must_use]
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    /// Resolve a sandbox-relative path, applying the legacy rules: empty
    /// paths are rejected, one leading `/` is stripped, and any `..`
    /// substring escapes the sandbox.
    ///
    /// # Errors
    /// [`Error::EmptyPath`] or [`Error::EscapesSandbox`].
    pub fn resolve(&self, path: &str) -> Result<PathBuf, Error> {
        if path.is_empty() {
            return Err(Error::EmptyPath);
        }
        let clean = path.strip_prefix('/').unwrap_or(path);
        if clean.contains("..") {
            return Err(Error::EscapesSandbox(path.to_string()));
        }
        Ok(self.root.join(clean))
    }

    /// Write `contents` as UTF-8, creating parent directories first.
    ///
    /// # Errors
    /// [`Error::EmptyPath`], [`Error::EscapesSandbox`], or [`Error::Io`].
    pub fn write_as_string(&self, path: &str, contents: &str) -> Result<(), Error> {
        let full = self.resolve(path)?;
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
        fs::write(&full, contents).map_err(io_error)
    }

    /// Read a file back as UTF-8. Decoding is strict: invalid UTF-8 is an
    /// [`Error::Io`] (Android's legacy lossy replacement is not mirrored).
    ///
    /// # Errors
    /// [`Error::EmptyPath`], [`Error::EscapesSandbox`], or [`Error::Io`]
    /// (missing path, directory, invalid UTF-8).
    pub fn read_as_string(&self, path: &str) -> Result<String, Error> {
        let full = self.resolve(path)?;
        let bytes = fs::read(&full).map_err(io_error)?;
        String::from_utf8(bytes).map_err(|error| Error::Io(format!("invalid utf-8: {error}")))
    }

    /// Metadata snapshot for `path`. Missing paths report
    /// `exists: false` with `size: 0`, like both legacy twins.
    ///
    /// # Errors
    /// [`Error::EmptyPath`], [`Error::EscapesSandbox`], or [`Error::Io`].
    pub fn get_info(&self, path: &str) -> Result<Info, Error> {
        let full = self.resolve(path)?;
        let uri = format!("file://{}", full.display());
        match fs::metadata(&full) {
            Ok(metadata) => Ok(Info {
                exists: true,
                is_directory: metadata.is_dir(),
                size: if metadata.is_file() {
                    metadata.len()
                } else {
                    0
                },
                uri,
            }),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Info {
                exists: false,
                is_directory: false,
                size: 0,
                uri,
            }),
            Err(error) => Err(io_error(error)),
        }
    }

    /// Create `path` (and parents) as a directory; returns whether the
    /// directory exists afterwards, matching the iOS twin.
    ///
    /// # Errors
    /// [`Error::EmptyPath`], [`Error::EscapesSandbox`], or [`Error::Io`].
    pub fn make_directory(&self, path: &str) -> Result<bool, Error> {
        let full = self.resolve(path)?;
        fs::create_dir_all(&full).map_err(io_error)?;
        Ok(full.is_dir())
    }

    /// Delete `path` recursively. Returns `None` when it does not exist
    /// (the legacy `nil`/`null`), `Some(true)` after a successful delete.
    ///
    /// # Errors
    /// [`Error::EmptyPath`], [`Error::EscapesSandbox`], or [`Error::Io`].
    pub fn delete(&self, path: &str) -> Result<Option<bool>, Error> {
        let full = self.resolve(path)?;
        let metadata = match fs::symlink_metadata(&full) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error(error)),
        };
        if metadata.is_dir() {
            fs::remove_dir_all(&full).map_err(io_error)?;
        } else {
            fs::remove_file(&full).map_err(io_error)?;
        }
        Ok(Some(true))
    }
}

fn io_error(error: std::io::Error) -> Error {
    Error::Io(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_fs(name: &str) -> (FileSystem, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("strata-file-system-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        (FileSystem::new(&root), root)
    }

    fn cleanup(root: &Path) {
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn resolve_applies_legacy_sandbox_rules() {
        let (fs, root) = test_fs("resolve");
        assert_eq!(fs.resolve("a/b.txt").unwrap(), root.join("a/b.txt"));
        assert_eq!(fs.resolve("/a/b.txt").unwrap(), root.join("a/b.txt"));
        assert!(matches!(fs.resolve(""), Err(Error::EmptyPath)));
        assert!(matches!(
            fs.resolve("../escape"),
            Err(Error::EscapesSandbox(_))
        ));
        assert!(matches!(
            fs.resolve("a/../../escape"),
            Err(Error::EscapesSandbox(_))
        ));
        // The legacy substring rule also rejects names merely containing `..`.
        assert!(matches!(fs.resolve("a..b"), Err(Error::EscapesSandbox(_))));
        cleanup(&root);
    }

    #[test]
    fn write_read_round_trip_with_unicode_and_nesting() {
        let (fs, root) = test_fs("roundtrip");
        fs.write_as_string("nested/deep/hello.txt", "hello 🗂️")
            .unwrap();
        assert_eq!(
            fs.read_as_string("nested/deep/hello.txt").unwrap(),
            "hello 🗂️"
        );
        assert_eq!(
            fs.read_as_string("/nested/deep/hello.txt").unwrap(),
            "hello 🗂️"
        );
        cleanup(&root);
    }

    #[test]
    fn read_missing_or_directory_is_typed_io() {
        let (fs, root) = test_fs("read-errors");
        assert!(matches!(
            fs.read_as_string("missing.txt"),
            Err(Error::Io(_))
        ));
        fs.make_directory("adir").unwrap();
        assert!(matches!(fs.read_as_string("adir"), Err(Error::Io(_))));
        cleanup(&root);
    }

    #[test]
    fn info_for_file_directory_and_missing() {
        let (fs, root) = test_fs("info");
        fs.write_as_string("f.txt", "12345").unwrap();

        let file = fs.get_info("f.txt").unwrap();
        assert!(file.exists);
        assert!(!file.is_directory);
        assert_eq!(file.size, 5);
        assert!(file.uri.starts_with("file://"));
        assert!(file.uri.ends_with("f.txt"));

        fs.make_directory("d").unwrap();
        let dir = fs.get_info("d").unwrap();
        assert!(dir.exists);
        assert!(dir.is_directory);
        assert_eq!(dir.size, 0);

        let missing = fs.get_info("nope.txt").unwrap();
        assert!(!missing.exists);
        assert!(!missing.is_directory);
        assert_eq!(missing.size, 0);
        cleanup(&root);
    }

    #[test]
    fn make_directory_creates_parents_and_is_idempotent() {
        let (fs, root) = test_fs("mkdir");
        assert!(fs.make_directory("a/b/c").unwrap());
        assert!(root.join("a/b/c").is_dir());
        assert!(fs.make_directory("a/b/c").unwrap());
        cleanup(&root);
    }

    #[test]
    fn delete_recursive_and_missing_is_none() {
        let (fs, root) = test_fs("delete");
        fs.write_as_string("tree/leaf.txt", "x").unwrap();
        assert_eq!(fs.delete("tree/leaf.txt").unwrap(), Some(true));
        assert!(!root.join("tree/leaf.txt").exists());
        assert_eq!(fs.delete("tree/leaf.txt").unwrap(), None);

        fs.write_as_string("tree/inner/deep.txt", "y").unwrap();
        assert_eq!(fs.delete("tree").unwrap(), Some(true));
        assert!(!root.join("tree").exists());
        cleanup(&root);
    }

    #[test]
    fn traversal_write_creates_nothing() {
        let (fs, root) = test_fs("traversal");
        assert!(matches!(
            fs.write_as_string("../evil.txt", "boom"),
            Err(Error::EscapesSandbox(_))
        ));
        assert!(!root.parent().unwrap().join("evil.txt").exists());
        cleanup(&root);
    }
}
