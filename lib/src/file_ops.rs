//! Safe file operations with protection against symlink attacks and path traversal.

use std::fs;
use std::io;
use std::path::{Component, Path};

/// Check if a path is safe to operate on (no path traversal via "..").
/// This is a syntactic check only — paths should be canonicalized before use.
pub fn is_safe_path(path: &Path) -> bool {
    for component in path.components() {
        match component {
            Component::ParentDir => {
                return false;
            }
            Component::Prefix(_)
            | Component::RootDir
            | Component::Normal(_)
            | Component::CurDir => {}
        }
    }
    true
}

/// Safely rename a file, checking for symlinks first.
///
/// Returns error if:
/// - Source is a symlink
/// - Destination exists and is a symlink
/// - Path traversal attempts detected
pub fn safe_rename(from: &Path, to: &Path) -> io::Result<()> {
    // Check paths for traversal attempts (syntactic)
    if !is_safe_path(from) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "source path contains '..' or invalid components",
        ));
    }
    if !is_safe_path(to) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination path contains '..' or invalid components",
        ));
    }

    // Check the paths themselves: canonicalize resolves a symlink, so a check
    // on its result can never tell that the source or destination was one.
    reject_symlink(from, "source")?;
    reject_symlink(to, "destination")?;

    // Canonicalize to resolve symlinks in parent directories
    let canonical_from = from.canonicalize().map_err(|e| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("source path cannot be resolved: {}", e),
        )
    })?;

    // fs::rename on Linux is atomic and does not follow symlinks for the destination
    fs::rename(&canonical_from, to)
}

/// Safely copy a file, checking for symlinks first.
pub fn safe_copy(from: &Path, to: &Path) -> io::Result<u64> {
    // Check paths for traversal attempts (syntactic)
    if !is_safe_path(from) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "source path contains '..' or invalid components",
        ));
    }
    if !is_safe_path(to) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination path contains '..' or invalid components",
        ));
    }

    reject_symlink(from, "source")?;
    reject_symlink(to, "destination")?;

    // Canonicalize source to resolve any symlinks in parent directories
    let canonical_from = from.canonicalize().map_err(|e| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("source path cannot be resolved: {}", e),
        )
    })?;

    // Safe to proceed with copy
    fs::copy(&canonical_from, to)
}

fn reject_symlink(path: &Path, what: &str) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{what} is a symlink (security restriction)"),
        )),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Safely move a file (rename with fallback to copy+delete).
pub fn safe_move(from: &Path, to: &Path) -> io::Result<()> {
    // Try safe rename first
    if let Ok(()) = safe_rename(from, to) {
        return Ok(());
    }

    // Fallback to safe copy + delete
    safe_copy(from, to)?;
    fs::remove_file(from)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_safe_path() {
        assert!(is_safe_path(Path::new("/tmp/file.img")));
        assert!(is_safe_path(Path::new("./file.img")));
        assert!(is_safe_path(Path::new("file.img")));
        assert!(!is_safe_path(Path::new("../file.img")));
        assert!(!is_safe_path(Path::new("/tmp/../../../etc/passwd")));
        assert!(!is_safe_path(Path::new("foo/../../etc/passwd")));
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_refused_as_source_and_destination() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        let src_link = dir.path().join("src-link");
        let dst_link = dir.path().join("dst-link");
        fs::write(&target, b"data").unwrap();
        symlink(&target, &src_link).unwrap();
        symlink(&target, &dst_link).unwrap();

        assert!(safe_rename(&src_link, &dir.path().join("out")).is_err());
        assert!(safe_copy(&src_link, &dir.path().join("out")).is_err());
        assert!(safe_copy(&target, &dst_link).is_err());
        assert!(safe_rename(&target, &dst_link).is_err());
        assert!(src_link.is_symlink());
        assert!(dst_link.is_symlink());
        assert_eq!(fs::read(&target).unwrap(), b"data");

        let out = dir.path().join("out");
        safe_copy(&target, &out).unwrap();
        safe_rename(&out, &dir.path().join("moved")).unwrap();
        assert_eq!(fs::read(dir.path().join("moved")).unwrap(), b"data");
    }
}
