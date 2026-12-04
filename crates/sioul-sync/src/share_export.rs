// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! The sharing folder written plain (`sioul share export`; docs/database.md,
//! "The way out of the sharing"): what every device sealed in it, opened with
//! the key the passphrase makes, so that it reads without Sioul.
//!
//! Written under a folder you name, never anywhere else, and nothing is
//! written in the sharing folder itself (a copy fetched from its server that
//! does not open is left where it is, unlike an exchange):
//!
//! - `devices/<device>.jsonl`: each device's records, in its rounds' order,
//!   one JSON object a line: `round`, `n` (its number in the round), `clock`
//!   (its hybrid clock: milliseconds since 1970 shifted left by 16 bits, a
//!   counter in the low bits), `at` (those milliseconds, in RFC 3339),
//!   `key` (the entry: a file and, after `#`, a setting or a line of it),
//!   `value` (its new value; null once taken out) and `replaces` (for a file
//!   sealed apart, the content's hash it replaced);
//! - `latest.json`: each entry once, its latest record across devices (the
//!   later clock wins, as an exchange decides), with the device that wrote it;
//! - `files/`: each note, paper or other file sealed apart, as its latest
//!   record names it, opened into its place (`files/<its path>`);
//! - `README.txt`: this layout, in a few lines.
//!
//! A line that does not open (another key's, damaged) is counted, never
//! guessed. The clients' files (`files/clients/…`, their names may be the
//! clients') are written, records and contents, only when asked
//! (`--clients`), as `sioul store export` writes them. The spam filter's table and the texts are not here: the table is
//! remade by training, the texts have their own way out (`sioul texts export`).

use super::{Change, FILES, Line, LineReader, Reference, bound, open, open_round, rounds};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// What the export wrote, and what it could not open.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Exported {
    /// Devices whose records were written.
    pub devices: usize,
    /// Records written, every device together.
    pub records: usize,
    /// Entries in `latest.json`.
    pub entries: usize,
    /// Files sealed apart written under `files/`.
    pub files: usize,
    /// Lines that did not open with this key.
    pub unread: usize,
    /// Files sealed apart that were missing, or did not open.
    pub files_missing: usize,
    /// Records of clients' files left out (`clients` not asked), files and their names.
    pub clients_left: usize,
}

/// The README written beside the export.
const README: &str = "This folder is the sharing folder of Sioul written plain (sioul share export).\n\
\n\
devices/<device>.jsonl  each device's records, one JSON object a line:\n\
                        round, n, clock, at, key, value (null: taken out), replaces\n\
latest.json             each entry once, its latest value, and the device that wrote it\n\
files/                  each note, paper or file sealed apart, as its latest record names it\n\
\n\
A key is a file of Sioul's (config/…, data/…, state/…) and, after #, a setting\n\
or a line of it. Its value is that setting or line as Sioul writes it (TOML, text).\n";

/// The key of a sharing folder from its passphrase, without ever making a
/// seal: a folder with none is refused (`key_for` would write one), and so
/// is one whose seal goes between the look and the read (a sync app
/// replacing it), never sealed anew (review of batch-12-04c, S4).
pub fn key_of(folder: &Path, passphrase: &str) -> Result<[u8; 32], super::Refused> {
    if crate::files::metadata(folder.join("seal.toml")).is_err() {
        return Err(super::Refused::Other(format!("{}: no seal.toml, not a sharing folder of Sioul's", folder.display())));
    }
    super::key_of_seal(&folder.join("seal.toml"), passphrase)
}

/// Every device's records in `folder`, opened with `key`, written plain under
/// `to` (a folder that does not exist yet, or is empty: the caller checks
/// it); the clients' files' only with `clients`. Nothing is written in `folder`.
pub fn export_plain(folder: &Path, key: &[u8; 32], to: &Path, clients: bool) -> Result<Exported, String> {
    let fail = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    let devices_dir = to.join("devices");
    crate::files::create_dir_all(&devices_dir).map_err(|e| fail(&devices_dir, e))?;
    let mut out = Exported::default();
    // Each entry's latest record: (clock, device) wins, as `newer` decides in an exchange.
    let mut latest: BTreeMap<String, (u64, String, Option<String>)> = BTreeMap::new();
    for (device, list) in rounds(folder) {
        let mut lines = String::new();
        for round in list {
            let Ok(file) = open_round(folder, &device, round) else { continue };
            let mut reader = LineReader::new(file);
            while let Some((bytes, _)) = reader.next() {
                let Some(line) = std::str::from_utf8(&bytes).ok().and_then(|text| serde_json::from_str::<Line>(text.trim_end()).ok()) else {
                    out.unread += 1;
                    continue;
                };
                let Some(change) = open(key, &bound(&device, round, line.n, line.c), &line.s).and_then(|plain| serde_json::from_slice::<Change>(&plain).ok()) else {
                    out.unread += 1;
                    continue;
                };
                if !clients && change.k.starts_with(super::CLIENT_FILES_STORE) {
                    out.clients_left += 1;
                    continue;
                }
                let ms = (line.c >> 16) as i64;
                let at = jiff::Timestamp::from_millisecond(ms).map(|t| t.to_string()).unwrap_or_default();
                let record = serde_json::json!({ "round": round, "n": line.n, "clock": line.c, "at": at, "key": change.k, "value": change.v, "replaces": change.b });
                lines.push_str(&record.to_string());
                lines.push('\n');
                out.records += 1;
                let wins = latest.get(&change.k).is_none_or(|(clock, writer, _)| (line.c, device.as_str()) > (*clock, writer.as_str()));
                if wins {
                    latest.insert(change.k.clone(), (line.c, device.clone(), change.v.clone()));
                }
            }
        }
        let path = devices_dir.join(format!("{device}.jsonl"));
        crate::files::write(&path, lines).map_err(|e| fail(&path, e))?;
        out.devices += 1;
    }
    // The files sealed apart, each as its latest record names it.
    for (entry, (_, _, value)) in &latest {
        let (Some(rest), Some(value)) = (entry.strip_prefix(FILES), value) else { continue };
        let Some(place) = within(&to.join("files"), rest.trim_end_matches('#')) else {
            out.files_missing += 1;
            continue;
        };
        let Ok(reference) = serde_json::from_str::<Reference>(value) else { continue };
        if let Some(parent) = place.parent() {
            crate::files::create_dir_all(parent).map_err(|e| fail(parent, e))?;
        }
        match crate::blobs::get_from(folder, key, &reference.h, &place) {
            Ok(()) => out.files += 1,
            Err(_) => out.files_missing += 1,
        }
    }
    let shown: serde_json::Map<String, serde_json::Value> = latest.into_iter().map(|(k, (clock, device, value))| (k, serde_json::json!({ "value": value, "device": device, "clock": clock }))).collect();
    out.entries = shown.len();
    let path = to.join("latest.json");
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(shown)).map_err(|e| e.to_string())?;
    crate::files::write(&path, text).map_err(|e| fail(&path, e))?;
    let readme = to.join("README.txt");
    crate::files::write(&readme, README).map_err(|e| fail(&readme, e))?;
    Ok(out)
}

/// `rest` (a path as a record names it, `/` between its parts) under `base`;
/// none for one that would leave it (`..`, a root, a drive): a record is
/// data from another device, never trusted as a place.
fn within(base: &Path, rest: &str) -> Option<PathBuf> {
    let relative = Path::new(rest);
    if rest.is_empty() || !relative.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(base.join(relative))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::tests::{append_to, record_of};

    /// The way out of the sharing (TODO §5 item 7, C2): every device's
    /// records opened plain, each entry's latest value, a note sealed apart
    /// opened into its place; a line of another key counted, never written;
    /// nothing written in the sharing folder; a folder without a seal refused.
    #[test]
    fn the_sharing_folder_is_written_plain_without_sioul() {
        use sha2::Digest;
        let base = std::env::temp_dir().join(format!("sioul-share-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (folder, to) = (base.join("shared"), base.join("out"));
        std::fs::create_dir_all(&folder).unwrap();
        let key = super::super::key_for(&folder, "a passphrase of words").unwrap();
        assert_eq!(key_of(&folder, "a passphrase of words"), Ok(key));
        assert_eq!(key_of(&folder, "another"), Err(super::super::Refused::WrongPassphrase));
        assert!(matches!(key_of(&base.join("nothing"), "a passphrase of words"), Err(super::super::Refused::Other(_))), "no seal made");
        assert!(!base.join("nothing").exists());
        // A seal gone between the look and the read: refused, never sealed anew.
        assert!(matches!(super::super::key_of_seal(&base.join("gone").join("seal.toml"), "a passphrase of words"), Err(super::super::Refused::Other(_))));
        assert!(!base.join("gone").exists());
        let (desk, phone) = ("11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222");
        let change = |k: &str, v: Option<&str>| Change { k: k.into(), v: v.map(str::to_string), b: String::new(), build: String::new(), f: 0 };
        // A note sealed apart: its content in blobs/, its record naming it.
        let note = base.join("note.md");
        std::fs::write(&note, "# Groceries\n").unwrap();
        let hash: String = sha2::Sha256::digest(b"# Groceries\n").iter().map(|b| format!("{b:02x}")).collect();
        crate::blobs::put(&folder, &key, &note, &hash).unwrap();
        let reference = super::super::reference(&hash, 12, 0);
        append_to(&folder.join(format!("{desk}-1.jsonl")), &(record_of(&key, desk, 1, 100 << 16, &change("config/quiet.toml#rest", Some("20"))) + &record_of(&key, desk, 2, 101 << 16, &change("files/notes/Groceries.md", Some(&reference)))));
        // The phone changed the setting later; a line of another key in its round.
        append_to(&folder.join(format!("{phone}-1.jsonl")), &(record_of(&key, phone, 1, 200 << 16, &change("config/quiet.toml#rest", Some("30"))) + &record_of(&[9u8; 32], phone, 2, 201 << 16, &change("config/x", Some("y")))));
        let listed = |dir: &Path| -> Vec<String> {
            let mut all: Vec<String> = std::fs::read_dir(dir).unwrap().filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().to_string()).collect();
            all.sort();
            all
        };
        let before = listed(&folder);
        // A client's file, its name the client's: written only when asked.
        crate::blobs::put(&folder, &key, &note, &hash).unwrap();
        append_to(&folder.join(format!("{desk}-1.jsonl")), &record_of(&key, desk, 3, 102 << 16, &change("files/clients/studio-lumen/notes/call.md", Some(&reference))));
        let done = export_plain(&folder, &key, &to, false).unwrap();
        assert_eq!(listed(&folder), before, "nothing written in the sharing folder");
        assert_eq!((done.devices, done.records, done.entries, done.files, done.unread, done.files_missing, done.clients_left), (2, 3, 2, 1, 1, 0, 1));
        assert!(!std::fs::read_to_string(to.join("devices").join(format!("{desk}.jsonl"))).unwrap().contains("studio-lumen") && !to.join("files").join("clients").exists());
        let with = base.join("with-clients");
        let done = export_plain(&folder, &key, &with, true).unwrap();
        assert_eq!((done.records, done.files, done.clients_left), (4, 2, 0));
        assert_eq!(std::fs::read_to_string(with.join("files").join("clients").join("studio-lumen").join("notes").join("call.md")).unwrap(), "# Groceries\n");
        let desk_lines = std::fs::read_to_string(to.join("devices").join(format!("{desk}.jsonl"))).unwrap();
        assert!(desk_lines.contains("\"key\":\"config/quiet.toml#rest\"") && desk_lines.contains("\"value\":\"20\""), "{desk_lines}");
        let latest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(to.join("latest.json")).unwrap()).unwrap();
        assert_eq!(latest["config/quiet.toml#rest"]["value"], "30", "the later clock wins");
        assert_eq!(latest["config/quiet.toml#rest"]["device"], phone);
        assert_eq!(std::fs::read_to_string(to.join("files").join("notes").join("Groceries.md")).unwrap(), "# Groceries\n");
        assert!(to.join("README.txt").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_record_s_path_never_leaves_the_export() {
        let base = Path::new("/out/files");
        assert_eq!(within(base, "notes/a.md"), Some(base.join("notes/a.md")));
        for bad in ["", "../x", "notes/../../x", "/etc/passwd"] {
            assert_eq!(within(base, bad), None, "{bad}");
        }
    }
}
