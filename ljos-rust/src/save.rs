//! Saving an attachment: a new file in the save directory, never one that
//! is there already.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Writes `bytes` to `dir/name`, or `dir/stem-2.ext`, `-3`… when that
/// name is taken; creating the file is what claims the name, so two saves
/// at once never write one file.
pub fn create(dir: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    for n in 1.. {
        let path = if n == 1 { dir.join(name) } else { dir.join(format!("{stem}-{n}{ext}")) };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                // A half-written file would keep the name the next try
                // wants, so a failed write takes its file away again.
                if let Err(e) = f.write_all(bytes) {
                    drop(f);
                    let _ = std::fs::remove_file(&path);
                    return Err(e);
                }
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    unreachable!("the names run out only after usize::MAX tries")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_never_writes_over_a_file() {
        let dir = std::env::temp_dir().join(format!("inbox-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(create(&dir, "a.pdf", b"1").unwrap(), dir.join("a.pdf"));
        assert_eq!(create(&dir, "a.pdf", b"2").unwrap(), dir.join("a-2.pdf"));
        assert_eq!(create(&dir, "README", b"3").unwrap(), dir.join("README"));
        assert_eq!(create(&dir, "README", b"4").unwrap(), dir.join("README-2"));
        assert_eq!(std::fs::read(dir.join("a.pdf")).unwrap(), b"1");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
