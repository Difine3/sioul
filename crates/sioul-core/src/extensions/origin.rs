// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Where the extensions' list may come from (docs/extensions.md, "The
//! origin: exactly what is checked"). The list is trusted by its origin, not
//! by a signature: the extensions' repository on GitHub, read over HTTPS from
//! its one fixed address, every address it is sent to on the way one of
//! GitHub's own hosts; or an address the person set on this device and said
//! once that they trust (`state::State::source`), read from there alone.
//! Each extension's file is then held to the SHA-256 the list names, and the
//! list's serial never goes back (`state::State::accept`).
//!
//! Only the decision lives here, with no network: the fetch that follows it,
//! answer by answer, is `sioul_sync::extensions::read_manifest`.

use crate::config::EXTENSIONS_MANIFEST;

/// GitHub's own hosts, the only ones the repository's list may be read from
/// or sent to: its raw files, its pages (a repository renamed or moved sends
/// there first), and where its releases' files are kept.
pub const GITHUB_HOSTS: [&str; 4] = ["raw.githubusercontent.com", "github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"];

/// Where a list's address may lead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The extensions' repository (`EXTENSIONS_MANIFEST`): GitHub's hosts alone.
    Repository,
    /// An `https` address the person trusts: its own host alone, on port 443.
    Address(String),
    /// A file on this device the person trusts (a path, or `file://`).
    Device,
}

/// Why a list's address is not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Neither the repository's address nor the one the person trusts.
    NotTrusted,
    /// Not an `https` address that names a host plainly (no user, no other
    /// port, nothing but letters, digits, dots and dashes in its name).
    NotHttps,
    /// It sent Sioul to a host its origin does not cover.
    Elsewhere(String),
    /// More than `MOST_HOPS` sendings on.
    TooManyHops,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotTrusted => write!(f, "the list's origin: an address this device has not been told to trust"),
            Self::NotHttps => write!(f, "the list's origin: not a plain https address"),
            Self::Elsewhere(host) => write!(f, "the list's origin: it sent Sioul to another host ({host})"),
            Self::TooManyHops => write!(f, "the list's origin: sent on too many times"),
        }
    }
}

/// The most times a list's address may send Sioul on.
pub const MOST_HOPS: usize = 5;

/// Whether `address` is the extensions' repository's own.
pub fn is_repository(address: &str) -> bool {
    address.trim() == EXTENSIONS_MANIFEST
}

/// A file on this device: a `file://` address, or an absolute path.
pub fn is_local(address: &str) -> bool {
    address.starts_with("file://") || std::path::Path::new(address).is_absolute()
}

/// The host of a plain `https` address, in lower case: `https://`, a host
/// of letters, digits, dots and dashes (so that every program reads the same
/// host from it), port 443 or none, then a path, a query or nothing. Any
/// user, other port, `\`, `%` or other character in the host: none.
pub fn https_host(address: &str) -> Option<String> {
    let rest = address.get(..8).filter(|s| s.eq_ignore_ascii_case("https://")).map(|_| &address[8..])?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let host = authority.strip_suffix(":443").unwrap_or(authority);
    let plain = !host.is_empty() && host.len() <= 253 && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') && !host.starts_with(['.', '-']) && !host.ends_with(['.', '-']) && !host.contains("..");
    plain.then(|| host.to_ascii_lowercase())
}

/// The origin of the list at `address`, given the one address other than the
/// repository's that this device trusts (`state::State::source`, empty when
/// none): refused when it is neither.
pub fn of(address: &str, trusted: &str) -> Result<Origin, Refusal> {
    let address = address.trim();
    if is_repository(address) {
        return Ok(Origin::Repository);
    }
    if trusted.is_empty() || address != trusted.trim() {
        return Err(Refusal::NotTrusted);
    }
    if is_local(address) {
        return Ok(Origin::Device);
    }
    https_host(address).map(Origin::Address).ok_or(Refusal::NotHttps)
}

impl Origin {
    /// Whether the list may be read from `address`, the first or one it was
    /// sent to: `https`, on a host this origin covers.
    pub fn allows(&self, address: &str) -> Result<(), Refusal> {
        let host = https_host(address).ok_or(Refusal::NotHttps)?;
        let covered = match self {
            Self::Repository => GITHUB_HOSTS.contains(&host.as_str()),
            Self::Address(own) => host == *own,
            Self::Device => false,
        };
        if covered { Ok(()) } else { Err(Refusal::Elsewhere(host)) }
    }
}

/// Where an answer that sends on (`Location`) leads from `from`: an absolute
/// `https` address, one that begins with `//` (the same scheme), or a path
/// from the root (the same host). Anything else (a relative path, another
/// scheme): none, refused.
pub fn sent_to(from: &str, location: &str) -> Option<String> {
    let location = location.trim();
    if location.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) {
        return Some(location.to_string());
    }
    if let Some(rest) = location.strip_prefix("//") {
        return Some(format!("https://{rest}"));
    }
    if location.starts_with('/') {
        let host = https_host(from)?;
        return Some(format!("https://{host}{location}"));
    }
    None
}

