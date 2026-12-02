// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! What the door did, counted, for a measure (docs/store.md, "Bench"): with
//! `SIOUL_STORE_COUNTS` set, each second in which it did something is said
//! on the error output, as counts and times by kind of call, and the folders
//! whose reads took longest (their logical names, never a content). Off, a
//! call costs one load of a flag: no clock is read (`began` gives none).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// The kinds of call counted.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// A path routed to the system or to a store (`files`).
    Route,
    Stat,
    List,
    /// A content kept in memory given.
    ReadKept,
    /// A current copy opened without the folder's lock.
    ReadOpened,
    /// A read under the folder's lock.
    ReadLocked,
    Write,
}

const NAMES: [&str; 7] = ["route", "stat", "list", "read kept", "read opened", "read locked", "write"];

static COUNTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static NANOS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
/// By folder: the reads that opened a copy, and their time.
static FOLDERS: Mutex<Option<HashMap<String, (u64, u64)>>> = Mutex::new(None);

static ON: LazyLock<bool> = LazyLock::new(|| {
    let on = std::env::var_os("SIOUL_STORE_COUNTS").is_some();
    if on {
        let _ = std::thread::Builder::new().name("store-counts".to_string()).spawn(say_each_second);
    }
    on
});

/// Whether calls are counted.
pub(crate) fn on() -> bool {
    *ON
}

/// When a counted call begins: none while calls are not counted.
pub(crate) fn began() -> Option<Instant> {
    on().then(Instant::now)
}

/// One call of `kind` that began at `began`; a read that opened a copy names its folder.
pub(crate) fn add(kind: Kind, began: Option<Instant>, folder: Option<&str>) {
    let Some(began) = began else { return };
    let nanos = began.elapsed().as_nanos() as u64;
    COUNTS[kind as usize].fetch_add(1, Ordering::Relaxed);
    NANOS[kind as usize].fetch_add(nanos, Ordering::Relaxed);
    if let Some(folder) = folder {
        let mut folders = FOLDERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let seen = folders.get_or_insert_with(HashMap::new).entry(folder.to_string()).or_default();
        seen.0 += 1;
        seen.1 += nanos;
    }
}

fn say_each_second() {
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let said: Vec<String> = (0..NAMES.len())
            .filter_map(|i| {
                let n = COUNTS[i].swap(0, Ordering::Relaxed);
                let ns = NANOS[i].swap(0, Ordering::Relaxed);
                (n > 0).then(|| format!("{} {n} in {} ms", NAMES[i], ns / 1_000_000))
            })
            .collect();
        let mut folders: Vec<(String, (u64, u64))> = FOLDERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().unwrap_or_default().into_iter().collect();
        if said.is_empty() {
            continue;
        }
        folders.sort_by_key(|(_, (_, ns))| std::cmp::Reverse(*ns));
        let slowest: Vec<String> = folders.iter().take(4).map(|(folder, (n, ns))| format!("{folder} {n} in {} ms", ns / 1_000_000)).collect();
        eprintln!("sioul-store: {}; slowest reads: {}", said.join(", "), slowest.join(", "));
    }
}
