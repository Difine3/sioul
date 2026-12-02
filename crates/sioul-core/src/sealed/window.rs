// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! The window's thread, watched (docs/store.md, "Threads"). The window marks
//! its own thread (`mark_window_thread`); from then on each call of a store
//! made on that thread is counted here, by what it cost:
//!
//! - **opened**: a content decrypted (a current copy opened without the
//!   folder's lock, a read under it, a head's pieces, a file's lines): what
//!   froze the window, and what never belongs on its thread;
//! - **kept**: a content given from the memory of the store (`contents.rs`),
//!   a copy of bytes already decrypted;
//! - **looked**: a folder's list asked (`stat`, `list`, `stamps`,
//!   `holds_files`), two `stat`s of the disk when nothing changed.
//!
//! `SIOUL_STORE_WINDOW=1` says each opened read on the error output, its
//! folder's logical name and the window's code that asked it (the first
//! frames of Sioul's own of its stack, once per place), never a content:
//! how the reads left on the window's thread are found. Off the window's
//! thread, a call costs one thread-local flag read.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

thread_local! {
    static WINDOW: Cell<bool> = const { Cell::new(false) };
}

static OPENED: AtomicU64 = AtomicU64::new(0);
static KEPT: AtomicU64 = AtomicU64::new(0);
static LOOKED: AtomicU64 = AtomicU64::new(0);

/// Whether each opened read on the window's thread is said, with the code that asked it.
static SAY: LazyLock<bool> = LazyLock::new(|| std::env::var_os("SIOUL_STORE_WINDOW").is_some_and(|v| !v.is_empty() && v != "0"));
/// The places already said (their frames), so that each is said once, with how many times each read since.
static SAID: LazyLock<Mutex<HashMap<String, u64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// What the window's thread asked of the stores since the process began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowReads {
    /// Contents decrypted.
    pub opened: u64,
    /// Contents given from memory.
    pub kept: u64,
    /// Lists asked.
    pub looked: u64,
}

/// The calling thread is the window's: its calls of a store are counted from now on.
pub fn mark_window_thread() {
    WINDOW.with(|w| w.set(true));
}

/// The calling thread is no longer counted as the window's (a test's thread, given back).
pub fn unmark_window_thread() {
    WINDOW.with(|w| w.set(false));
}

/// Whether the calling thread is the window's.
pub fn on_window_thread() -> bool {
    WINDOW.with(Cell::get)
}

/// What the window's thread asked of the stores so far.
pub fn window_reads() -> WindowReads {
    WindowReads { opened: OPENED.load(Ordering::Relaxed), kept: KEPT.load(Ordering::Relaxed), looked: LOOKED.load(Ordering::Relaxed) }
}

/// What a call of a store cost.
#[derive(Clone, Copy)]
pub(crate) enum Cost {
    Opened,
    Kept,
    Looked,
}

/// A call of a store of `folder` (its logical name), counted when made on the window's thread.
pub(crate) fn note(cost: Cost, folder: &str) {
    if !on_window_thread() {
        return;
    }
    match cost {
        Cost::Opened => {
            OPENED.fetch_add(1, Ordering::Relaxed);
            if *SAY {
                say(folder);
            }
        }
        Cost::Kept => {
            KEPT.fetch_add(1, Ordering::Relaxed);
        }
        Cost::Looked => {
            LOOKED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// An opened read said once per place: its folder, and Sioul's own frames that led to it.
fn say(folder: &str) {
    let trace = std::backtrace::Backtrace::force_capture().to_string();
    let frames: Vec<&str> = trace
        .lines()
        .map(str::trim)
        .filter(|l| l.contains("sioul_") && !l.starts_with("at ") && !l.contains("sealed::window") && !l.contains("sealed::store") && !l.contains("sealed::files"))
        .map(|l| l.split_once(": ").map_or(l, |(_, f)| f))
        .take(14)
        .collect();
    let place = format!("{folder}: {}", frames.join(" < "));
    let mut said = SAID.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let seen = said.entry(place.clone()).or_default();
    *seen += 1;
    if *seen == 1 {
        eprintln!("sioul-store: the window's thread decrypted in {place}");
    }
}

/// With `SIOUL_STORE_WINDOW`, each place said with how many contents it
/// decrypted on the window's thread, the most first (the window says it as it closes).
pub fn say_window_places() {
    if !*SAY {
        return;
    }
    let said = SAID.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut places: Vec<(&String, &u64)> = said.iter().collect();
    places.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (place, n) in places {
        eprintln!("sioul-store: the window's thread decrypted {n} times in {}", place.chars().take(300).collect::<String>());
    }
}

/// A value made from what Sioul keeps, kept, and made again off the
/// window's thread (docs/store.md, "Threads"): asked on any other thread
/// when what is kept is not fresh, it is made there and then; asked on the
/// window's, the kept value is given as it is (none before the first) while
/// a thread of its own makes it again, one at a time.
pub struct OffWindow<K, T> {
    kept: Mutex<Option<(K, T)>>,
    making: std::sync::atomic::AtomicBool,
}

impl<K: Clone + Send + 'static, T: Clone + Send + 'static> OffWindow<K, T> {
    pub const fn new() -> OffWindow<K, T> {
        OffWindow { kept: Mutex::new(None), making: std::sync::atomic::AtomicBool::new(false) }
    }

    /// The value kept when `fresh` says it is, else made by `make` (here,
    /// or, on the window's thread, on a thread of its own while what is kept
    /// is given; `None` before anything was made).
    pub fn get(&'static self, fresh: impl Fn(&K) -> bool, make: impl FnOnce() -> (K, T) + Send + 'static) -> Option<T> {
        let kept = self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        if let Some((key, value)) = kept.as_ref()
            && fresh(key)
        {
            return Some(value.clone());
        }
        if !on_window_thread() {
            let (key, value) = make();
            *self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((key, value.clone()));
            return Some(value);
        }
        if !self.making.swap(true, Ordering::AcqRel) {
            let spawned = std::thread::Builder::new().name("off-window".to_string()).spawn(move || {
                // Made again at a next ask, whatever happens here: a `make` that panics never stops it for good.
                struct Done(&'static std::sync::atomic::AtomicBool);
                impl Drop for Done {
                    fn drop(&mut self) {
                        self.0.store(false, Ordering::Release);
                    }
                }
                let _done = Done(&self.making);
                let made = make();
                *self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(made);
            });
            if spawned.is_err() {
                self.making.store(false, Ordering::Release);
            }
        }
        kept.map(|(_, value)| value)
    }
}

impl<K: Clone + Send + 'static, T: Clone + Send + 'static> Default for OffWindow<K, T> {
    fn default() -> OffWindow<K, T> {
        OffWindow::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the thread marked is counted, and only once marked.
    #[test]
    fn only_the_window_s_thread_is_counted() {
        let before = window_reads();
        note(Cost::Opened, "data/x");
        std::thread::spawn(|| {
            mark_window_thread();
            note(Cost::Opened, "data/x");
            note(Cost::Kept, "data/x");
            note(Cost::Looked, "data/x");
            assert!(on_window_thread());
            unmark_window_thread();
            note(Cost::Opened, "data/x");
        })
        .join()
        .unwrap();
        assert!(!on_window_thread());
        let after = window_reads();
        // Other tests of this process may count on threads of their own, marked: at least these.
        assert!(after.opened > before.opened && after.kept > before.kept && after.looked > before.looked);
    }

    /// On another thread, made at once; on the window's, the kept value
    /// given (none the first time) while a thread makes it again.
    #[test]
    fn off_the_window_s_thread_the_value_is_made_elsewhere() {
        static KEPT: OffWindow<u32, String> = OffWindow::new();
        assert_eq!(KEPT.get(|k| *k == 1, || (1, "one".to_string())).as_deref(), Some("one"));
        std::thread::spawn(|| {
            mark_window_thread();
            let me = std::thread::current().id();
            let (tell, heard) = std::sync::mpsc::channel();
            // Not fresh: the kept value at once, made again on another thread.
            let got = KEPT.get(|k| *k == 2, move || {
                let _ = tell.send(std::thread::current().id());
                (2, "two".to_string())
            });
            assert_eq!(got.as_deref(), Some("one"));
            assert_ne!(heard.recv_timeout(std::time::Duration::from_secs(30)).unwrap(), me);
            // Once made, fresh.
            let mut again = None;
            for _ in 0..300 {
                again = KEPT.get(|k| *k == 2, || (3, "three".to_string()));
                if again.as_deref() == Some("two") {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert_eq!(again.as_deref(), Some("two"));
            unmark_window_thread();
        })
        .join()
        .unwrap();
    }
}
