//! Publish a fully written, private staging file without replacing any destination.
use std::{fs, io, path::Path};

/// Stage on the destination filesystem. On success the source may have been
/// moved. Callers must clean up any remaining staging file on either outcome.
pub fn staged_new(staged: &Path, dest: &Path) -> io::Result<()> {
    match fs::hard_link(staged, dest) {
        #[cfg(target_os = "linux")]
        Err(e)
            if matches!(
                e.raw_os_error(),
                Some(libc::EPERM | libc::ENOSYS | libc::EOPNOTSUPP | libc::EXDEV | libc::EMLINK)
            ) =>
        {
            // The document portal permits moves but rejects hard links.
            // A separate exists() check followed by rename() could overwrite
            // a competing writer. Fail closed if neither primitive works.
            move_new(staged, dest)
        }
        result => result,
    }
}

#[cfg(target_os = "linux")]
fn move_new(staged: &Path, dest: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let src = CString::new(staged.as_os_str().as_bytes())?;
    let dst = CString::new(dest.as_os_str().as_bytes())?;
    // SAFETY: both NUL-terminated paths remain live for the entire syscall.
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            src.as_ptr(),
            libc::AT_FDCWD,
            dst.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn move_never_replaces_a_file_or_dangling_symlink() {
        let dir = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        fs::create_dir(&dir).unwrap();
        let src = dir.join("staged");
        let dst = dir.join("résumé.odt");
        fs::write(&src, b"complete").unwrap();
        symlink("missing", &dst).unwrap();
        assert_eq!(
            move_new(&src, &dst).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(dst.is_symlink());
        fs::remove_file(&dst).unwrap();
        move_new(&src, &dst).unwrap();
        assert!(!src.exists());
        fs::write(&src, b"second").unwrap();
        assert_eq!(
            move_new(&src, &dst).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&dst).unwrap(), b"complete");
        assert_eq!(fs::read(&src).unwrap(), b"second");
        fs::remove_dir_all(dir).unwrap();
    }
}
