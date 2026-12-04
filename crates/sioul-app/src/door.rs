// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! The door for Java (docs/android.md, "Java's files"): what the phone's Java
//! reads and writes of Sioul's own files, it reads and writes through Rust,
//! in the processes where Rust is loaded (the window's, the background
//! step's, the notifications' listener). Through `crate::files`, so that a
//! file of a sealed profile is read and written sealed, and one of a profile
//! in clear as before: Java never names a file by its place on the disk.
//!
//! Only the profile's four folders are reached: any other path is refused,
//! so that the door never becomes a way to read or write anywhere else in
//! the app's storage. Java's own files (its preferences, the doses' alarms,
//! its sealed copies in `Kept.java`) are not reached here.
//!
//! `android/main.cpp` calls `sioul_android_read` and `sioul_android_write`
//! from `Door.java`'s natives; the functions below are what they do, and
//! what the tests check on a computer against a sealed store.

use std::io;
use std::path::Path;

/// Whether `path` lies inside one of the profile's four folders (or a store
/// mounted in this process, a test's): the only places the door reaches.
fn reachable(path: &Path) -> bool {
    path.is_absolute() && crate::files::inside_sioul(path) && !path.components().any(|c| matches!(c, std::path::Component::ParentDir))
}

fn refused(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, format!("{}: outside Sioul's folders", path.display()))
}

/// A file of Sioul's, whole: `Ok(None)` when there is none.
pub(crate) fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    if !reachable(path) {
        return Err(refused(path));
    }
    match crate::files::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// A file of Sioul's written whole, as Sioul writes its own (beside, then in
/// place; in a store one sealed write): a reader finds the old content or the
/// new, never half.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if !reachable(path) {
        return Err(refused(path));
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let beside = path.with_file_name(format!(".{name}.door"));
    crate::files::write_whole(path, &beside, bytes)
}

#[cfg(target_os = "android")]
mod android {
    use std::ffi::{CStr, c_char};
    use std::path::Path;

    fn path_of(path: *const c_char) -> Option<std::path::PathBuf> {
        if path.is_null() {
            return None;
        }
        // SAFETY: the caller gives a zero-terminated text valid for the call.
        let text = unsafe { CStr::from_ptr(path) }.to_str().ok()?;
        Some(Path::new(text).to_path_buf())
    }

    /// A file of Sioul's read for Java: 0 and the bytes (`*bytes`, `*len`,
    /// given back to `sioul_android_bytes_free`), 1 when there is none, 2 when
    /// it could not be read (refused, not open yet, damaged): Java then keeps
    /// what it had.
    ///
    /// # Safety
    /// `path` is a zero-terminated text valid for the call; `bytes` and `len`
    /// point to writable places.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn sioul_android_read(path: *const c_char, bytes: *mut *mut u8, len: *mut usize) -> i32 {
        if bytes.is_null() || len.is_null() {
            return 2;
        }
        let Some(path) = path_of(path) else { return 2 };
        match super::read(&path) {
            Ok(Some(read)) => {
                let boxed = read.into_boxed_slice();
                // SAFETY: both point to writable places, as the caller promises.
                unsafe {
                    *len = boxed.len();
                    *bytes = Box::into_raw(boxed).cast::<u8>();
                }
                0
            }
            Ok(None) => 1,
            Err(e) => {
                eprintln!("sioul: Java's door: {e}");
                2
            }
        }
    }

    /// Bytes `sioul_android_read` gave, wiped and let go.
    ///
    /// # Safety
    /// `bytes` and `len` are what `sioul_android_read` gave, given back once.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn sioul_android_bytes_free(bytes: *mut u8, len: usize) {
        if bytes.is_null() {
            return;
        }
        // SAFETY: made by `Box::into_raw` of a boxed slice of `len` bytes, given back once.
        let mut boxed = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes, len)) };
        zeroize::Zeroize::zeroize(&mut boxed[..]);
    }

    /// A file of Sioul's written whole for Java: whether it was.
    ///
    /// # Safety
    /// `path` is a zero-terminated text valid for the call; `bytes` points to
    /// `len` readable bytes (or is null when `len` is 0).
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn sioul_android_write(path: *const c_char, bytes: *const u8, len: usize) -> bool {
        let Some(path) = path_of(path) else { return false };
        let content: &[u8] = if len == 0 || bytes.is_null() {
            &[]
        } else {
            // SAFETY: `len` readable bytes, as the caller promises.
            unsafe { std::slice::from_raw_parts(bytes, len) }
        };
        match super::write(&path, content) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("sioul: Java's door: {e}");
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sioul_core::sealed::{Folders, Options, RootKey, Store};

    /// A stand-in profile's four folders, sealed under the tests' key and mounted here.
    fn sealed(name: &str) -> (std::path::PathBuf, sioul_core::sealed::files::Mounted) {
        let base = std::env::temp_dir().join(format!("sioul-door-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let folders = Folders { config: base.join("config"), data: base.join("data"), state: base.join("state"), cache: base.join("cache") };
        for f in [&folders.config, &folders.data, &folders.state, &folders.cache] {
            std::fs::create_dir_all(f).unwrap();
        }
        let store = Store::create_with(&folders, &sioul_core::sealed::new_id(), &RootKey::from_bytes([7u8; 32]), Options::for_profile("test")).unwrap();
        let mounted = sioul_core::sealed::files::mount(std::sync::Arc::new(store));
        (base, mounted)
    }

    #[test]
    fn java_reads_and_writes_a_sealed_file_through_the_door() {
        let (base, _mounted) = sealed("rw");
        let asked = base.join("state/texts/asked.json");
        assert_eq!(read(&asked).unwrap(), None, "none yet: Java keeps what it had");
        write(&asked, br#"{"given":3,"of":4}"#).unwrap();
        assert_eq!(read(&asked).unwrap().as_deref(), Some(&br#"{"given":3,"of":4}"#[..]));
        // Sealed on the disk: no file by that name, no byte of it in clear anywhere under the folders.
        assert!(!asked.exists(), "the name is opaque on the disk");
        let mut clear = Vec::new();
        for entry in walk(&base) {
            if std::fs::read(&entry).is_ok_and(|b| b.windows(7).any(|w| w == b"\"given\"")) {
                clear.push(entry);
            }
        }
        assert!(clear.is_empty(), "nothing in clear: {clear:?}");
        // Written again whole: the new content, never half.
        write(&asked, b"{}").unwrap();
        assert_eq!(read(&asked).unwrap().as_deref(), Some(&b"{}"[..]));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_door_reaches_nothing_outside_sioul_s_folders() {
        let (base, _mounted) = sealed("out");
        for path in [base.join("dose-alarms.json"), base.join("state/../dose-alarms.json"), std::path::PathBuf::from("state/texts/asked.json"), std::path::PathBuf::from("/etc/hostname")] {
            assert_eq!(read(&path).map_err(|e| e.kind()), Err(io::ErrorKind::PermissionDenied), "{}", path.display());
            assert_eq!(write(&path, b"x").map_err(|e| e.kind()), Err(io::ErrorKind::PermissionDenied), "{}", path.display());
        }
        assert!(!base.join("dose-alarms.json").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    out.extend(walk(&path));
                } else {
                    out.push(path);
                }
            }
        }
        out
    }
}
