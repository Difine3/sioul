// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! The files' contents kept open in memory (docs/store.md, "Caches"): a
//! file read through the door was opened again at every read, its pieces
//! decrypted and inflated, while the window reads the same small files
//! (settings, lists, a calendar's events) at each page and each minute.
//!
//! - **In memory only**: never written to a file by Sioul; each content is
//!   held in a buffer zeroed when it goes (`Zeroizing`). Not locked in memory
//!   (`mlock`): the same contents live unlocked in every view of the window,
//!   and the system's limit on locked memory is a few MB. So where the swap
//!   is on the disk (Ubuntu's swap file, Debian's swap partition, Windows'
//!   `pagefile.sys`), the system may write these pages there in clear, as it
//!   may any memory of a running program; the disk's encryption is what
//!   covers that. Where the swap is in memory (zram, as on Fedora and
//!   Android) or absent, nothing reaches the disk.
//! - **Keyed by the file's identity in its manifest**: its path, its
//!   generation and the hash of its sealed bytes. A write, a rename, a
//!   removal or a restore gives the file another generation (or none), so a
//!   kept content is never given for a file that changed: it is simply no
//!   longer asked for, and goes with the oldest.
//! - **Bounded**: `LIMIT` bytes in all (64 MB on a computer, 16 MB on a
//!   phone, whose memory is tighter and whose one process keeps them all),
//!   the least recently read going first;
//!   a file larger than `LARGEST` is never kept (a message with its
//!   attachments, a database: read or streamed as before).
//! - **Let go** with its store (`sealed::uninstall`, `files::unmount`, and
//!   when the store is dropped).

use std::collections::{BTreeMap, HashMap};
use zeroize::Zeroizing;

/// The most kept in all, in bytes: 64 MB on a computer, 16 MB on a phone.
#[cfg(not(target_os = "android"))]
pub(crate) const LIMIT: usize = 64 << 20;
/// The most kept in all, in bytes: 64 MB on a computer, 16 MB on a phone.
#[cfg(target_os = "android")]
pub(crate) const LIMIT: usize = 16 << 20;
/// The largest file kept, in bytes.
pub(crate) const LARGEST: usize = 1 << 20;

/// Contents read, by identity, the least recently read first out.
pub(crate) struct Contents {
    limit: usize,
    largest: usize,
    held: usize,
    tick: u64,
    /// By key: the content and when it was last read.
    kept: HashMap<String, (Zeroizing<Vec<u8>>, u64)>,
    /// By when last read: its key.
    order: BTreeMap<u64, String>,
}

impl Default for Contents {
    fn default() -> Contents {
        Contents::new(LIMIT, LARGEST)
    }
}

impl Contents {
    pub(crate) fn new(limit: usize, largest: usize) -> Contents {
        Contents { limit, largest: largest.min(limit), held: 0, tick: 0, kept: HashMap::new(), order: BTreeMap::new() }
    }

    /// A file's key: its generation, the hash of its sealed bytes and its path (none without a hash: never kept).
    pub(crate) fn key(path: &str, generation: u64, hash: &str) -> Option<String> {
        (!hash.is_empty()).then(|| format!("{generation}\u{1f}{hash}\u{1f}{path}"))
    }

    /// The content kept under `key`, copied, now the most recently read.
    pub(crate) fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        self.tick += 1;
        let tick = self.tick;
        let (bytes, last) = self.kept.get_mut(key)?;
        self.order.remove(last);
        *last = tick;
        self.order.insert(tick, key.to_string());
        Some(bytes.to_vec())
    }

    /// `bytes` kept under `key`, the least recently read let go for room; a content larger than `largest`, never.
    pub(crate) fn put(&mut self, key: String, bytes: &[u8]) {
        if bytes.len() > self.largest || self.kept.contains_key(&key) {
            return;
        }
        while self.held + bytes.len() > self.limit {
            let Some((_, oldest)) = self.order.pop_first() else { break };
            if let Some((gone, _)) = self.kept.remove(&oldest) {
                self.held -= gone.len();
            }
        }
        self.tick += 1;
        self.held += bytes.len();
        self.order.insert(self.tick, key.clone());
        self.kept.insert(key, (Zeroizing::new(bytes.to_vec()), self.tick));
    }

    /// The contents of `path`, and of every file below it, let go at once
    /// (a file removed or purged, a client's files erased), each buffer zeroed.
    pub(crate) fn forget_under(&mut self, path: &str) {
        let below = format!("{path}/");
        let gone: Vec<String> = self.kept.keys().filter(|key| key.splitn(3, '\u{1f}').nth(2).is_some_and(|p| p == path || p.starts_with(&below))).cloned().collect();
        for key in gone {
            if let Some((bytes, tick)) = self.kept.remove(&key) {
                self.held -= bytes.len();
                self.order.remove(&tick);
            }
        }
    }

    /// Everything let go, each buffer zeroed.
    pub(crate) fn clear(&mut self) {
        self.kept.clear();
        self.order.clear();
        self.held = 0;
    }

    /// The bytes held now.
    pub(crate) fn held(&self) -> usize {
        self.held
    }

    /// How many contents are held now.
    pub(crate) fn count(&self) -> usize {
        self.kept.len()
    }

    /// Another bound (tests): what is held beyond it goes at the next `put`.
    #[cfg(test)]
    pub(crate) fn bound(&mut self, limit: usize, largest: usize) {
        self.limit = limit;
        self.largest = largest.min(limit);
    }
}
