// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Requests from MCP for a local-only rule preview. Only the rule is queued;
//! preview results are computed and shown by the app, never stored here.

use crate::wiring::store::Rule;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const MAX_PENDING: usize = 8;
const KEEP_SECONDS: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub id: String,
    pub asked_at: i64,
    pub rule: Rule,
}

fn path() -> PathBuf {
    crate::config::state_dir().join("rules").join("private-preview-requests.json")
}

fn read(path: &Path) -> Result<Vec<Request>, String> {
    match crate::files::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("Cannot read private rule preview requests: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("Cannot read private rule preview requests: {e}")),
    }
}

fn write(path: &Path, requests: &[Request]) -> Result<(), String> {
    let bytes = serde_json::to_vec(requests).map_err(|e| format!("Cannot encode private rule preview request: {e}"))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let temporary = path.with_file_name(format!(".{name}.{}.new", std::process::id()));
    crate::files::write_whole(path, &temporary, &bytes).map_err(|e| format!("Cannot save private rule preview request: {e}"))
}

fn fresh(requests: &mut Vec<Request>, now: i64) {
    requests.retain(|request| request.asked_at > now - KEEP_SECONDS);
    if requests.len() > MAX_PENDING {
        requests.drain(..requests.len() - MAX_PENDING);
    }
}

/// Queue a rule for the app's separate, user-only review.
pub fn enqueue(rule: &Rule) -> Result<String, String> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = path();
    crate::filelock::with_lock(&path, || {
        let now = crate::zone::now().timestamp().as_second();
        let mut requests = read(&path)?;
        fresh(&mut requests, now);
        let id = format!("{now}-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        requests.push(Request { id: id.clone(), asked_at: now, rule: rule.clone() });
        fresh(&mut requests, now);
        write(&path, &requests)?;
        Ok(id)
    })
}

/// Take queued requests for the app. No preview content is read or written.
pub fn take() -> Result<Vec<Request>, String> {
    let path = path();
    crate::filelock::with_lock(&path, || {
        let now = crate::zone::now().timestamp().as_second();
        let mut requests = read(&path)?;
        fresh(&mut requests, now);
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        let taken = requests.clone();
        write(&path, &[])?;
        Ok(taken)
    })
}
