// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Captures of a web bookmark (docs/bookmarks.md, "Capture"): one page, or
//! a paginated list followed page after page, made in Sioul's own web view
//! while the person watches. The view saves each page as an archive
//! (MHTML); this module does the rest, the same on every device:
//!
//! - **each page**: its final DOM (`NNN.html.gz`), its archive as the engine
//!   wrote it (`NNN.mhtml.gz`), its text with its tables (`NNN.md`, plain);
//!   at the end, every page's text one after the other (`text.md`); the
//!   record (`capture.toml`, format 1) says when, how, how it ended, and
//!   whether it ran in a pinned site's sign-in (`session`);
//! - **following a list** (`Run`): the next page found in the captured DOM
//!   (`pager`); a challenge pauses (`challenge`), the page not kept; a page
//!   whose text is the one before's means the step has not shown yet; a page
//!   seen before ends it (a pager that loops back); 200 pages, then the
//!   person may go on for 200 more;
//! - **kept**: the last 3 captures with content per bookmark, plus those
//!   the person keeps; older ones go (the store keeps them a while among
//!   its earlier versions, as every removal).
//!
//! Every file is written through the store's door, sealed, never over a
//! file there. Pace and settling are the window's (a page every 6 to 8 s):
//! nothing here waits.

use super::challenge;
use super::dom::Dom;
use super::extract;
use super::mhtml;
use super::pager::{self, Rule};
pub use super::keep::{prune, remove, set_agents, set_keep};
use super::{Error, FOLDER, FORMAT};
use crate::clients::door::{self, Door, Expect};
use ammonia::url::Url;
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::sync::Arc;

/// The most pages a capture takes before it asks to go on.
pub const LIMIT: usize = 200;
/// Captures with content kept per bookmark (besides those kept by hand).
pub const KEPT: usize = 3;
/// How many times a page found the same as the one before is saved again before the capture stops.
pub const SAME_TRIES: u8 = 4;

/// How a capture ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EndedBy {
    /// Still running (never written so at the end).
    Running,
    /// No next page: the list's end, or a single page saved.
    End,
    /// Stop was pressed.
    Stop,
    /// A page seen before, or a step that never showed.
    Repeat,
    /// The limit, and the person did not go on.
    Limit,
    /// A page that did not load or could not be saved.
    Error,
    /// Its view closed, or Sioul ended, before its end.
    Closed,
}

impl EndedBy {
    pub fn as_str(self) -> &'static str {
        match self {
            EndedBy::Running => "running",
            EndedBy::End => "end",
            EndedBy::Stop => "stop",
            EndedBy::Repeat => "repeat",
            EndedBy::Limit => "limit",
            EndedBy::Error => "error",
            EndedBy::Closed => "closed",
        }
    }

    pub fn parse(text: &str) -> Option<EndedBy> {
        [EndedBy::End, EndedBy::Stop, EndedBy::Repeat, EndedBy::Limit, EndedBy::Error, EndedBy::Closed].into_iter().find(|e| e.as_str() == text)
    }
}

/// How a capture was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    /// The page shown, alone.
    Page,
    /// The page shown, then each next page found, to the list's end.
    Follow,
    /// The pages of the capture's same domain, found by their links and
    /// kept breadth first until no new page remains or the limit is reached.
    Site,
}

/// One page of a capture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub n: usize,
    pub address: String,
    #[serde(default)]
    pub title: String,
    pub saved: String,
    /// "sha256:…" of its text: a repeat, and "unchanged since" later.
    pub text_hash: String,
    /// The rows of its text's tables.
    #[serde(default)]
    pub rows: usize,
    #[serde(default)]
    pub bytes: Bytes,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bytes {
    pub html: u64,
    pub mhtml: u64,
    pub md: u64,
}

/// A capture's record (`capture.toml`, format 1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    #[serde(default = "super::format_one")]
    pub format: u32,
    pub bookmark: String,
    /// Its folder's name in the store, from when it started ("20261203-194012").
    pub id: String,
    pub started: String,
    #[serde(default)]
    pub ended: String,
    pub how: How,
    pub ended_by: EndedBy,
    /// How the next page was found, for a list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Rule>,
    /// The pinned site whose sign-in it ran in, by its id; none outside every pinned site's domain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The person's word on agents: "open" or "closed"; unsaid, closed for a
    /// capture made in a pinned site's sign-in, open for any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<String>,
    /// Kept by the person: never removed to make room.
    #[serde(default)]
    pub keep: bool,
    /// What made it: "Qt WebEngine 6.11.2", "Android WebView …".
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub sioul: String,
    #[serde(default, rename = "page")]
    pub pages: Vec<Page>,
}

impl Record {
    /// Whether agents may read it: the person's word first, on any capture
    /// (Sioul knows a sign-in only by a pinned site's domain, so the person can close
    /// any capture that shows what is theirs: review of the bookmarks, S4); unsaid,
    /// always, but for a capture made in a pinned site's sign-in, closed until
    /// the person opens it (the decision of 3 December 2026).
    pub fn open_to_agents(&self) -> bool {
        match self.agents.as_deref() {
            Some("open") => true,
            Some("closed") => false,
            _ => self.session.is_none(),
        }
    }

    /// The name its export folder takes: when it started, in a form that sorts ("2026-12-03 19.40.12").
    pub fn folder_name(&self) -> String {
        let id = &self.id;
        if id.len() >= 15 && id.as_bytes()[8] == b'-' {
            format!("{}-{}-{} {}.{}.{}{}", &id[0..4], &id[4..6], &id[6..8], &id[9..11], &id[11..13], &id[13..15], &id[15..])
        } else {
            id.clone()
        }
    }

    /// Every row of its tables.
    pub fn rows(&self) -> usize {
        self.pages.iter().map(|p| p.rows).sum()
    }
}

/// A capture found: its folder in the store and its record.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub folder: String,
    pub record: Record,
}

fn captures_of(bookmark: &str) -> String {
    format!("{FOLDER}/captures/{bookmark}")
}

fn valid_capture(id: &str) -> bool {
    (15..=20).contains(&id.len()) && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

/// A bookmark's captures, the newest first; one whose record does not read is left out.
pub fn list(door: &dyn Door, bookmark: &str) -> Result<Vec<Found>, Error> {
    if !super::valid_id(bookmark) {
        return Err(Error::NotFound);
    }
    let mut out = Vec::new();
    for folder in door.folders(&captures_of(bookmark))? {
        let id = door::name_of(&folder);
        if !valid_capture(id) {
            continue;
        }
        match door.read_text(&format!("{folder}/capture.toml")) {
            Ok(Some((text, _))) => {
                if let Ok(record) = toml::from_str::<Record>(&text)
                    && record.bookmark == bookmark
                {
                    out.push(Found { folder, record });
                }
            }
            Err(crate::clients::Error::NotOpen) => return Err(Error::NotOpen),
            _ => {}
        }
    }
    out.sort_by(|a, b| b.record.id.cmp(&a.record.id));
    Ok(out)
}

/// One capture of a bookmark, by its id or "last".
pub fn find(door: &dyn Door, bookmark: &str, which: &str) -> Result<Found, Error> {
    let all = list(door, bookmark)?;
    let which = which.trim();
    if which.is_empty() || which == "last" {
        return all.into_iter().next().ok_or(Error::NotFound);
    }
    all.into_iter().find(|f| f.record.id == which || f.record.id.starts_with(&which.replace(['-', ' ', ':', '.'], ""))).ok_or(Error::NotFound)
}

/// A page's text as saved (`NNN.md`).
pub fn page_text(door: &dyn Door, found: &Found, n: usize) -> Result<String, Error> {
    match door.read_text(&format!("{}/{n:03}.md", found.folder))? {
        Some((text, _)) => Ok(text),
        None => Err(Error::NotFound),
    }
}

pub(super) fn write_record(door: &dyn Door, folder: &str, record: &Record) -> Result<(), Error> {
    let text = toml::to_string(record).map_err(|e| Error::Io(e.to_string()))?;
    door.write(&format!("{folder}/capture.toml"), text.as_bytes(), Expect::Any)?;
    Ok(())
}

/// The pinned site whose sign-in a page at `address` runs in: the first
/// site whose domain is the page's (`sites::domain_of`, the rule Android
/// uses for "another domain"). What Sioul can know without reading the page.
pub fn session_of(sites: &[crate::sites::Site], address: &str) -> Option<String> {
    let domain = crate::sites::domain_of(&crate::sites::host_of(address));
    if domain.is_empty() {
        return None;
    }
    sites.iter().find(|s| crate::sites::domain_of(&crate::sites::host_of(&s.url)) == domain).map(|s| s.id.clone())
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = encoder.write_all(bytes);
    encoder.finish().unwrap_or_default()
}

/// A gzipped file's bytes back.
pub fn gunzip(bytes: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out).ok()?;
    Some(out)
}

fn hash(text: &str) -> String {
    let digest = sha2::Sha256::digest(text.as_bytes());
    format!("sha256:{}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

fn stamp_now() -> (String, String) {
    let now = crate::zone::now();
    (now.strftime("%Y%m%d-%H%M%S").to_string(), now.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string())
}

fn normalize_address(address: &str) -> String {
    let Ok(mut url) = Url::parse(address) else { return address.to_string() };
    url.set_fragment(None);
    url.to_string()
}

/// What the window does after a page was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The page was kept (its number); load `next` at the calm pace, or the capture ended (`ended`).
    Saved { page: usize, next: Option<String> },
    /// A site's check: the page was not kept. Wait for the person, then give the next page that loads.
    Challenge,
    /// The view shows a page of another site than the capture's (a click,
    /// a sign-in's detour): not kept. Wait, as at a challenge, until it is
    /// back on the capture's site (review of the bookmarks, S1).
    Elsewhere,
    /// The same text as the page before: the step has not shown yet. Save the page again in 2 s.
    Unchanged,
    /// The limit reached: ask "Go on for 200 more" (`go_on`), else end with `EndedBy::Limit`.
    Limit { pages: usize },
    /// Over: the record as written.
    Ended(Box<Record>),
}

/// One capture under way.
pub struct Run {
    door: Arc<dyn Door>,
    folder: String,
    record: Record,
    learned: Option<Rule>,
    hashes: Vec<String>,
    addresses: Vec<String>,
    after_a_list: bool,
    limit: usize,
    same: u8,
    /// The next page, held while the limit asks.
    waiting: Option<String>,
    /// The site of its first page (`sites::domain_of`): no page of another is kept.
    site: String,
    /// Whole-site captures: same-domain pages found in document order.
    queue: Vec<String>,
}

impl Run {
    /// A capture of `bookmark` started: its folder and its record ("running").
    pub fn start(door: Arc<dyn Door>, bookmark: &str, how: How, session: Option<String>, engine: &str) -> Result<Run, Error> {
        if !super::valid_id(bookmark) {
            return Err(Error::NotFound);
        }
        super::get(door.as_ref(), bookmark)?;
        let (mut id, started) = stamp_now();
        let taken: Vec<String> = door.folders(&captures_of(bookmark))?.iter().map(|f| door::name_of(f).to_string()).collect();
        if taken.contains(&id) {
            id = (2..).map(|n| format!("{id}-{n}")).find(|c| !taken.contains(c)).unwrap_or(id);
        }
        let record = Record {
            format: FORMAT,
            bookmark: bookmark.to_string(),
            id: id.clone(),
            started,
            ended: String::new(),
            how,
            ended_by: EndedBy::Running,
            next: None,
            session,
            agents: None,
            keep: false,
            engine: engine.to_string(),
            sioul: env!("CARGO_PKG_VERSION").to_string(),
            pages: Vec::new(),
        };
        let folder = format!("{}/{id}", captures_of(bookmark));
        write_record(door.as_ref(), &folder, &record)?;
        Ok(Run { door, folder, record, learned: None, hashes: Vec::new(), addresses: Vec::new(), after_a_list: false, limit: LIMIT, same: 0, waiting: None, site: String::new(), queue: Vec::new() })
    }

    pub fn record(&self) -> &Record {
        &self.record
    }

    /// The page the view shows, saved as an archive (`mhtml`), with the address the view shows (`shown`, used when the archive names none).
    pub fn page(&mut self, archive: &[u8], shown: &str) -> Result<Step, Error> {
        let Some(read) = mhtml::read(archive) else { return Err(Error::Refused("the page's archive")) };
        let address = if read.address.is_empty() { shown.to_string() } else { read.address.clone() };
        let dom = Dom::parse(&read.html);
        if challenge::is_challenge(&dom, &read.locations, self.after_a_list) {
            return Ok(Step::Challenge);
        }
        // Only the capture's own site is kept: a page the view wandered to
        // (a link clicked, a popup, a sign-in's detour) waits to come back.
        let site = crate::sites::domain_of(&crate::sites::host_of(&address));
        if !self.site.is_empty() && site != self.site {
            return Ok(Step::Elsewhere);
        }
        let text = extract::markdown(&dom, &address);
        let hashed = hash(&text);
        if self.hashes.last() == Some(&hashed) {
            if self.record.how == How::Site {
                if let Some(next) = self.next_site() {
                    if self.record.pages.len() >= self.limit {
                        self.waiting = Some(next);
                        return Ok(Step::Limit { pages: self.record.pages.len() });
                    }
                    return Ok(Step::Saved { page: self.record.pages.len(), next: Some(next) });
                }
                return self.finish(EndedBy::End).map(|r| Step::Ended(Box::new(r)));
            }
            self.same += 1;
            if self.same < SAME_TRIES {
                return Ok(Step::Unchanged);
            }
            return self.finish(EndedBy::Repeat).map(|r| Step::Ended(Box::new(r)));
        }
        if self.hashes.contains(&hashed) {
            if self.record.how == How::Site {
                if let Some(next) = self.next_site() {
                    if self.record.pages.len() >= self.limit {
                        self.waiting = Some(next);
                        return Ok(Step::Limit { pages: self.record.pages.len() });
                    }
                    return Ok(Step::Saved { page: self.record.pages.len(), next: Some(next) });
                }
                return self.finish(EndedBy::End).map(|r| Step::Ended(Box::new(r)));
            }
            return self.finish(EndedBy::Repeat).map(|r| Step::Ended(Box::new(r)));
        }
        self.same = 0;
        let n = self.record.pages.len() + 1;
        let (_, saved) = stamp_now();
        let header = format!("## Page {n} · {address} · {}", &saved[..16.min(saved.len())].replace('T', " "));
        let md = format!("{header}\n\n{text}\n");
        let html = gzip(read.html.as_bytes());
        let mht = gzip(archive);
        let folder = self.folder.clone();
        self.door.write_unversioned(&format!("{folder}/{n:03}.html.gz"), &html, Expect::Absent)?;
        self.door.write_unversioned(&format!("{folder}/{n:03}.mhtml.gz"), &mht, Expect::Absent)?;
        self.door.write(&format!("{folder}/{n:03}.md"), md.as_bytes(), Expect::Absent)?;
        let rows = extract::table_rows(&text);
        self.record.pages.push(Page { n, address: address.clone(), title: dom.title(), saved, text_hash: hashed.clone(), rows, bytes: Bytes { html: html.len() as u64, mhtml: mht.len() as u64, md: md.len() as u64 } });
        self.hashes.push(hashed);
        self.addresses.push(address.clone());
        if self.site.is_empty() {
            self.site = site;
        }
        self.after_a_list = dom.first("table").is_some();
        write_record(self.door.as_ref(), &folder, &self.record)?;
        if self.record.how == How::Page {
            return self.finish(EndedBy::End).map(|r| Step::Ended(Box::new(r)));
        }
        if self.record.how == How::Site {
            self.discover_site(&dom, &address);
            let Some(next) = self.next_site() else {
                return self.finish(EndedBy::End).map(|r| Step::Ended(Box::new(r)));
            };
            if n >= self.limit {
                self.waiting = Some(next);
                return Ok(Step::Limit { pages: n });
            }
            return Ok(Step::Saved { page: n, next: Some(next) });
        }
        let next = pager::next(&dom, &address, self.learned.as_ref());
        let Some(next) = next else { return self.finish(EndedBy::End).map(|r| Step::Ended(Box::new(r))) };
        if self.addresses.contains(&next.address) {
            return self.finish(EndedBy::Repeat).map(|r| Step::Ended(Box::new(r)));
        }
        // Learned once; a parameter's step not known on the page it was found on (0) is learned on the next.
        if self.learned.is_none() || matches!(self.learned, Some(Rule::Param { step: 0, .. })) && self.learned.as_ref() != Some(&next.rule) {
            self.learned = Some(next.rule.clone());
            self.record.next = Some(next.rule.clone());
            write_record(self.door.as_ref(), &folder, &self.record)?;
        }
        if n >= self.limit {
            self.waiting = Some(next.address);
            return Ok(Step::Limit { pages: n });
        }
        Ok(Step::Saved { page: n, next: Some(next.address) })
    }

    /// Find same-domain pages in one captured DOM and enqueue them in
    /// document order. Assets, file links and addresses already seen or queued
    /// are left out.
    fn discover_site(&mut self, dom: &Dom, address: &str) {
        let Some(base) = Url::parse(address).ok() else { return };
        for element in dom.elements() {
            if !matches!(element.tag(), "a" | "area") {
                continue;
            }
            let Some(href) = element.attr("href") else { continue };
            let Some(found) = extract::absolute(&href, Some(&base)) else { continue };
            let Ok(mut url) = Url::parse(&found) else { continue };
            if !matches!(url.scheme(), "http" | "https") {
                continue;
            }
            url.set_fragment(None);
            let Some(host) = url.host_str() else { continue };
            if crate::sites::domain_of(host) != self.site {
                continue;
            }
            let path = url.path().to_ascii_lowercase();
            let extension = path.rsplit('.').next().unwrap_or("");
            if matches!(extension, "pdf" | "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "zip" | "gz" | "mp3" | "mp4") {
                continue;
            }
            let found = url.to_string();
            if self.addresses.iter().any(|a| normalize_address(a) == found)
                || self.queue.iter().any(|a| a == &found) {
                continue;
            }
            self.queue.push(found);
        }
    }

    fn next_site(&mut self) -> Option<String> {
        while !self.queue.is_empty() {
            let address = self.queue.remove(0);
            if !self.addresses.iter().any(|a| normalize_address(a) == address) {
                return Some(address);
            }
        }
        None
    }

    /// "Go on for 200 more": the next page to load.
    pub fn go_on(&mut self) -> Option<String> {
        self.limit = self.record.pages.len() + LIMIT;
        self.waiting.take()
    }

    /// The capture ended: its record written with its end, every page's text
    /// in `text.md`, older captures beyond the kept ones removed.
    pub fn finish(&mut self, by: EndedBy) -> Result<Record, Error> {
        if self.record.ended_by != EndedBy::Running {
            return Ok(self.record.clone());
        }
        let by = if by == EndedBy::Running { EndedBy::Closed } else { by };
        let (_, ended) = stamp_now();
        self.record.ended = ended;
        self.record.ended_by = by;
        let mut all = String::new();
        for page in &self.record.pages {
            if let Some((text, _)) = self.door.read_text(&format!("{}/{:03}.md", self.folder, page.n))? {
                all.push_str(&text);
                all.push('\n');
            }
        }
        if !all.is_empty() {
            self.door.write(&format!("{}/text.md", self.folder), all.as_bytes(), Expect::Any)?;
        }
        write_record(self.door.as_ref(), &self.folder, &self.record)?;
        let _ = prune(self.door.as_ref(), &self.record.bookmark);
        Ok(self.record.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookmarks::{self, New};
    use crate::clients::door::Memory;

    fn list_page(n: usize, last: usize) -> String {
        let rows: String = (0..12).map(|r| format!("<tr><td>Host {n}-{r}</td><td>V2</td><td><a href=\"/g/{n}-{r}.pdf\">Garanties</a></td></tr>")).collect();
        let next = if n < last { format!("<li class=\"page-item page-next\"><a class=page-link rel=next href=\"?page={}\">Page suivante</a></li>", n + 1) } else { String::new() };
        format!("<html><head><title>Liste</title></head><body><main><h1>Liste</h1><table><thead><tr><th>Nom</th><th>Version</th><th>Garanties</th></tr></thead><tbody>{rows}</tbody></table><ul>{next}</ul></main></body></html>")
    }

    fn address(n: usize) -> String {
        if n == 0 { "https://list.example/hosts".into() } else { format!("https://list.example/hosts?page={n}") }
    }

    fn web(door: &dyn Door) -> String {
        bookmarks::add(door, New { address: Some("https://list.example/hosts".into()), folder: "Santé".into(), ..New::default() }).unwrap().id
    }

    #[test]
    fn a_list_followed_to_its_end() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut run = Run::start(door.clone(), &id, How::Follow, None, "test").unwrap();
        let mut n = 0;
        let ended = loop {
            match run.page(&mhtml::make(&address(n), &list_page(n, 4), &[]), &address(n)).unwrap() {
                Step::Saved { next, .. } => {
                    n += 1;
                    assert_eq!(next.as_deref(), Some(address(n).as_str()));
                }
                Step::Ended(record) => break record,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!((ended.pages.len(), ended.ended_by, ended.rows()), (5, EndedBy::End, 60));
        assert_eq!(ended.next, Some(Rule::Rel));
        let found = find(door.as_ref(), &id, "last").unwrap();
        let text = door.read_text(&format!("{}/text.md", found.folder)).unwrap().unwrap().0;
        assert_eq!(extract::table_rows(&text), 60);
        assert!(text.contains("## Page 5 · https://list.example/hosts?page=4"), "{text}");
        let dom = gunzip(&door.read(&format!("{}/002.html.gz", found.folder)).unwrap().unwrap().bytes).unwrap();
        assert!(String::from_utf8(dom).unwrap().contains("Host 1-0"));
        assert!(door.read(&format!("{}/005.mhtml.gz", found.folder)).unwrap().is_some());
    }

    #[test]
    fn a_whole_site_is_followed_breadth_first() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut run = Run::start(door.clone(), &id, How::Site, None, "test").unwrap();
        let root = "https://list.example/";
        let about = "https://list.example/about";
        let docs = "https://list.example/docs";
        let root_page = "<html><head><title>Root</title></head><body><main><h1>Root</h1><a href=\"/about\">About</a><a href=\"/docs\">Docs</a><a href=\"https://elsewhere.example/page\">Elsewhere</a></main></body></html>";
        match run.page(&mhtml::make(root, root_page, &[]), root).unwrap() {
            Step::Saved { page: 1, next } => assert_eq!(next.as_deref(), Some(about)),
            other => panic!("{other:?}"),
        }
        let about_page = "<html><head><title>About</title></head><body><main><h1>About</h1><a href=\"/docs\">Docs again</a><a href=\"/contact\">Contact</a></main></body></html>";
        match run.page(&mhtml::make(about, about_page, &[]), about).unwrap() {
            Step::Saved { page: 2, next } => assert_eq!(next.as_deref(), Some(docs)),
            other => panic!("{other:?}"),
        }
        let docs_page = "<html><head><title>Docs</title></head><body><main><h1>Docs</h1><a href=\"/contact\">Contact</a></main></body></html>";
        match run.page(&mhtml::make(docs, docs_page, &[]), docs).unwrap() {
            Step::Saved { page: 3, next } => assert_eq!(next.as_deref(), Some("https://list.example/contact")),
            other => panic!("{other:?}"),
        }
        let contact = "<html><head><title>Contact</title></head><body><main><h1>Contact</h1></main></body></html>";
        match run.page(&mhtml::make("https://list.example/contact", contact, &[]), "https://list.example/contact").unwrap() {
            Step::Ended(record) => assert_eq!((record.how, record.ended_by, record.pages.len()), (How::Site, EndedBy::End, 4)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_challenge_pauses_and_a_repeat_ends() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut run = Run::start(door.clone(), &id, How::Follow, None, "test").unwrap();
        assert!(matches!(run.page(&mhtml::make(&address(0), &list_page(0, 9), &[]), &address(0)).unwrap(), Step::Saved { .. }));
        let wall = "<html><head><title>Just a moment...</title></head><body><div class=cf-turnstile></div></body></html>";
        assert_eq!(run.page(&mhtml::make(&address(1), wall, &[]), &address(1)).unwrap(), Step::Challenge);
        // The same page as before: the step has not shown yet, four times, then a repeat.
        for _ in 0..3 {
            assert_eq!(run.page(&mhtml::make(&address(0), &list_page(0, 9), &[]), &address(0)).unwrap(), Step::Unchanged);
        }
        match run.page(&mhtml::make(&address(0), &list_page(0, 9), &[]), &address(0)).unwrap() {
            Step::Ended(record) => assert_eq!((record.ended_by, record.pages.len()), (EndedBy::Repeat, 1)),
            other => panic!("{other:?}"),
        }
    }

    /// A page of another site, shown while a list is followed, is never kept: the capture waits for its own site (S1).
    #[test]
    fn a_page_of_another_site_is_not_kept() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut run = Run::start(door.clone(), &id, How::Follow, None, "test").unwrap();
        assert!(matches!(run.page(&mhtml::make(&address(0), &list_page(0, 3), &[]), &address(0)).unwrap(), Step::Saved { .. }));
        let away = "https://account.insurer.example/claims";
        assert_eq!(run.page(&mhtml::make(away, &list_page(7, 9), &[]), away).unwrap(), Step::Elsewhere);
        assert!(matches!(run.page(&mhtml::make(&address(1), &list_page(1, 3), &[]), &address(1)).unwrap(), Step::Saved { page: 2, .. }));
        assert!(run.record().pages.iter().all(|p| p.address.starts_with("https://list.example/")));
    }

    #[test]
    fn the_limit_asks_and_goes_on() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut run = Run::start(door.clone(), &id, How::Follow, None, "test").unwrap();
        run.limit = 2;
        assert!(matches!(run.page(&mhtml::make(&address(0), &list_page(0, 9), &[]), &address(0)).unwrap(), Step::Saved { .. }));
        assert_eq!(run.page(&mhtml::make(&address(1), &list_page(1, 9), &[]), &address(1)).unwrap(), Step::Limit { pages: 2 });
        assert_eq!(run.go_on().as_deref(), Some(address(2).as_str()));
        assert_eq!(run.limit, 2 + LIMIT);
        let record = run.finish(EndedBy::Stop).unwrap();
        assert_eq!((record.ended_by, record.pages.len()), (EndedBy::Stop, 2));
    }

    /// The last three captures with content are kept, and any kept by hand; a sign-in's capture is closed until opened.
    #[test]
    fn keeping_and_agents() {
        let door: Arc<dyn Door> = Arc::new(Memory::new());
        let id = web(door.as_ref());
        let mut ids = Vec::new();
        for i in 0..5 {
            let mut run = Run::start(door.clone(), &id, How::Page, (i == 4).then(|| "insurer".to_string()), "test").unwrap();
            // Two captures in one second: told apart.
            let page = list_page(i, 0);
            match run.page(&mhtml::make(&address(0), &page, &[]), &address(0)).unwrap() {
                Step::Ended(record) => ids.push(record.id.clone()),
                other => panic!("{other:?}"),
            }
            if i == 0 {
                set_keep(door.as_ref(), &id, &ids[0], true).unwrap();
            }
        }
        let kept: Vec<String> = list(door.as_ref(), &id).unwrap().into_iter().map(|f| f.record.id).collect();
        assert_eq!(kept.len(), 4, "{kept:?}");
        assert!(kept.contains(&ids[0]) && kept.contains(&ids[4]) && !kept.contains(&ids[1]), "{kept:?} {ids:?}");
        let signed = find(door.as_ref(), &id, "last").unwrap().record;
        assert!(signed.session.is_some() && !signed.open_to_agents());
        assert!(set_agents(door.as_ref(), &id, &signed.id, true).unwrap().open_to_agents());
        assert!(find(door.as_ref(), &id, &ids[2]).unwrap().record.open_to_agents());
        // The person's word closes any capture, one made outside every pinned site too (S4).
        assert!(!set_agents(door.as_ref(), &id, &ids[2], false).unwrap().open_to_agents());
        assert!(!find(door.as_ref(), &id, &ids[2]).unwrap().record.open_to_agents());
    }

    #[test]
    fn a_session_is_known_by_the_domain() {
        let site = |id: &str, url: &str| crate::sites::Site {
            id: id.into(),
            name: id.into(),
            url: url.into(),
            kind: String::new(),
            categories: Vec::new(),
            realtime: false,
            muted: false,
            background: false,
            microphone: false,
            camera: false,
            screen: false,
            clipboard: false,
            discard: false,
            announced_by: Vec::new(),
            area: crate::areas::Area::ADMIN,
            personal: false,
        };
        let sites = [site("insurer", "https://www.insurer.example/account"), site("bank", "https://bank.example")];
        assert_eq!(session_of(&sites, "https://claims.insurer.example/list?page=2").as_deref(), Some("insurer"));
        assert_eq!(session_of(&sites, "https://list.example/hosts"), None);
    }
}
