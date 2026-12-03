// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Tasks and events in the rules (docs/rules.md, "Tasks and events"):
//! what can happen to them (`events`), what a condition reads on them
//! (`holds`), and the pass that runs the rules about them (`Engine::on_items`).
//!
//! As every rule, made to converge, not to fire: the pass is handed every
//! task and event this device has (the window each minute, the phone at its
//! background step), and for each rule and each object that shows its event
//! now, its result must exist, once on every device (`Acts::touched`, and
//! what it makes named from the rule and the object). Each event is a state
//! the object is in, read from its file:
//!
//! - a task **is made** (`CREATED`), **is done** (its `COMPLETED`), **comes
//!   due** (its date asked is today or past, still open);
//! - an event **is made** (`CREATED`, else `DTSTAMP`), **moves** (its start
//!   is not the one this device saw before), **is over** (its end passed).
//!
//! Never on what was there before the rule (`Rule::since`), nor on what
//! happened more than a week ago (`engine::NEWEST`); never on what the same
//! rule made, a chain stopping at `declare::CHAIN`. A repeating task done
//! goes to its next turn and keeps no completion: it is never "done" here; a
//! repeating event is read by its first time, so it never "moves" nor "is
//! over" here. "Moves" compares with the starts this device saw before
//! (`Starts`, its own file, never shared): an event seen for the first time
//! never moved; a move is one object of its own (the event and its new
//! start), so that the next move acts again and two devices that both see
//! one act once.

use crate::agenda::EventRef;
use crate::i18n::Translator;
use crate::links::{self, Edge, LocalLinks};
use crate::notice::{self, Notice};
use crate::tasks::{Status, Task};
use crate::text::contains_word;
use crate::wiring::acts::{self, Act};
use crate::wiring::engine::{self, Engine, Outcome};
use crate::wiring::store::{Condition, Join, Param, Rule, When};
use crate::wiring::{declare, store, words};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A task or an event as a rule reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// "task" or "event".
    pub kind: &'static str,
    /// `sioul:task/<UID>`, `sioul:event/<UID>`.
    pub address: String,
    pub title: String,
    /// Its list or calendar, "account/id".
    pub list: String,
    pub projects: Vec<String>,
    /// A task's categories.
    pub tags: Vec<String>,
    /// Its cards' UIDs.
    pub contacts: Vec<String>,
    /// A task tied to a draft.
    pub draft: bool,
    /// An event with guests.
    pub guests: bool,
    /// When it was made, Unix seconds; 0 unsaid.
    pub created: i64,
    /// A task: when it was done.
    pub done: Option<i64>,
    /// A task: open (to do, or under way).
    pub open: bool,
    /// A task: its date asked, the day.
    pub due: Option<jiff::civil::Date>,
    /// An event: its first start and end, Unix seconds; 0 unreadable.
    pub start: i64,
    pub end: i64,
    /// An event that comes back, or cancelled.
    pub recurring: bool,
    pub cancelled: bool,
}

/// A task as a rule reads it.
pub fn of_task(task: &Task) -> Item {
    Item {
        kind: "task",
        address: links::task_uri(&task.uid),
        title: task.title.clone(),
        list: task.list_id.clone(),
        projects: task.projects.clone(),
        tags: task.categories.clone(),
        contacts: task.contacts.iter().map(|c| links::id_of(&c.uri)).collect(),
        draft: task.links.iter().any(|l| links::kind_of(&l.uri) == links::Kind::Draft),
        created: task.created,
        done: (task.status == Status::Completed).then_some(task.completed).flatten(),
        open: matches!(task.status, Status::NeedsAction | Status::InProcess),
        due: task.due.get(..10).and_then(|d| d.parse().ok()),
        ..Item::default()
    }
}

/// An event as a rule reads it, in its calendar ("account/id").
pub fn of_event(event: &EventRef, calendar: &str) -> Item {
    Item {
        kind: "event",
        address: links::event_uri(&event.uid),
        title: event.summary.clone(),
        list: calendar.to_string(),
        projects: event.projects.clone(),
        contacts: event.contacts.iter().map(|c| links::id_of(c)).collect(),
        guests: !event.guests.is_empty(),
        created: event.created,
        start: event.start,
        end: event.end,
        recurring: event.recurring,
        cancelled: event.cancelled,
        ..Item::default()
    }
}

/// Every task and event this device has, as rules read them; an event's
/// calendar from the folder its file is in. Time blocks (a task's time) are
/// left out: they are the task's.
pub fn here() -> Vec<Item> {
    let zone = crate::zone::current();
    let mut out: Vec<Item> = crate::tasks::all(&zone).iter().map(of_task).collect();
    let calendars: Vec<(PathBuf, String)> = crate::vdir::collections(crate::vdir::Kind::Calendars).into_iter().map(|c| (c.dir.clone(), format!("{}/{}", c.account, c.id))).collect();
    for event in crate::agenda::event_refs().iter().filter(|e| e.task.is_empty() && !e.uid.is_empty()) {
        let dir = Path::new(&event.key).parent().map(Path::to_path_buf).unwrap_or_default();
        let calendar = calendars.iter().find(|(d, _)| *d == dir).map(|(_, id)| id.clone()).unwrap_or_default();
        out.push(of_event(event, &calendar));
    }
    out
}

/// The starts this device saw of each event, by address (`moves`): its own
/// file in the rules' state folder, never shared (each device compares with
/// what it saw; what a move makes is named from the move, the same on each).
pub struct Starts {
    path: PathBuf,
    /// Each event's start as this device last saw it.
    pub seen: BTreeMap<String, i64>,
    /// When this device first saw each event (Unix seconds; 0: there before
    /// the first look): an event without CREATED "is made" then.
    pub first: BTreeMap<String, i64>,
    /// When a pass last looked (Unix seconds; 0 never): a pass after a rule
    /// newer than it only records, and acts on no move nor first sight.
    pub at: i64,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct StartsFile {
    #[serde(default)]
    seen: BTreeMap<String, i64>,
    #[serde(default)]
    first: BTreeMap<String, i64>,
    #[serde(default)]
    at: i64,
}

impl Starts {
    pub fn path() -> PathBuf {
        crate::config::state_dir().join("rules").join("starts.json")
    }

    pub fn load(path: &Path) -> Starts {
        let file: StartsFile = crate::files::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Starts { path: path.to_path_buf(), seen: file.seen, first: file.first, at: file.at }
    }

    /// Written when it changed.
    pub fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            crate::files::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string(&StartsFile { seen: self.seen.clone(), first: self.first.clone(), at: self.at }).map_err(|e| e.to_string())?;
        crate::files::write(&self.path, &text).map_err(|e| format!("{}: {e}", self.path.display()))
    }
}

/// Whether a pass over tasks and events is worth making now: the task
/// lists' and calendars' files changed since the last pass (their number and
/// newest time, read without opening any), or a quarter of an hour went by
/// (a date asked comes, an event ends). `path`: the starts' file, whose
/// time says when the last pass was.
pub fn worth_a_pass(path: &Path, now: i64) -> bool {
    let last = crate::files::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    if now - last >= 15 * 60 {
        return true;
    }
    let newest = [crate::vdir::Kind::Calendars]
        .iter()
        .flat_map(|kind| crate::vdir::collections(*kind))
        .flat_map(|c| c.items())
        .filter_map(|file| crate::files::metadata(&file).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .max()
        .unwrap_or(0);
    newest >= last
}

/// The object a move is: the event's address and its new start
/// (`sioul:event/<UID>#moved-<start>`), so that each move is one of its own.
pub fn moved_object(address: &str, start: i64) -> String {
    format!("{address}#moved-{start}")
}

/// The thing an object names: a move's event.
pub fn base_of(object: &str) -> &str {
    object.split_once("#moved-").map_or(object, |(base, _)| base)
}

/// What happens to an item now that a rule may follow, each with the moment
/// it happened (Unix seconds) and the object it is (a move's own): a task
/// made, done, due; an event made, moved (`before`: the start seen before),
/// over. `today` in your time zone.
pub fn events(item: &Item, before: Option<i64>, now: i64, today: jiff::civil::Date) -> Vec<(&'static str, i64, String)> {
    let mut out = Vec::new();
    if item.created > 0 {
        out.push(("is-made", item.created, item.address.clone()));
    }
    match item.kind {
        "task" => {
            if let Some(done) = item.done {
                out.push(("is-done", done, item.address.clone()));
            }
            if let Some(due) = item.due.filter(|d| item.open && *d <= today) {
                let at = due.to_zoned(crate::zone::current()).map_or(now, |z| z.timestamp().as_second());
                out.push(("comes-due", at, item.address.clone()));
            }
        }
        _ => {
            let once = !item.recurring && !item.cancelled && item.start > 0;
            if before.is_some_and(|was| once && was != item.start) {
                out.push(("moves", now, moved_object(&item.address, item.start)));
            }
            if once && item.end > 0 && item.end <= now {
                out.push(("is-over", item.end, item.address.clone()));
            }
        }
    }
    out
}

/// Whether a test turns its condition around.
fn turned(test: &str) -> bool {
    matches!(test, "is-not" | "missing" | "not-contains")
}

/// Whether an item shows the conditions: all of them, or one.
pub fn holds(when: &When, item: &Item) -> bool {
    let each = |c: &Condition| holds_one(c, item);
    match when.join {
        Join::All => !when.conditions.is_empty() && when.conditions.iter().all(each),
        Join::Any => when.conditions.iter().any(each),
    }
}

fn holds_one(c: &Condition, item: &Item) -> bool {
    let values: Vec<&str> = c.value.iter().map(|v| v.trim()).filter(|v| !v.is_empty()).collect();
    let among = |one: &dyn Fn(&str) -> bool| if turned(&c.test) { !values.iter().any(|v| one(v)) } else { values.iter().any(|v| one(v)) };
    let folded = |t: &str| -> String { crate::text::fold(t.trim()).into_iter().collect() };
    match (c.field.as_str(), c.test.as_str()) {
        ("title", _) => values.iter().any(|w| contains_word(&item.title, w)),
        ("list" | "calendar", _) => among(&|v| item.list == v),
        ("project", _) => among(&|v| item.projects.iter().any(|p| p == v)),
        ("tag", _) => among(&|v| item.tags.iter().any(|t| folded(t) == folded(v))),
        ("contact", _) => among(&|v| item.contacts.iter().any(|c| c == v)),
        ("draft", "exists") => item.draft,
        ("draft", "missing") => !item.draft,
        ("guests", "exists") => item.guests,
        ("guests", "missing") => !item.guests,
        _ => false,
    }
}

impl Engine<'_> {
    /// The rules about tasks and events (yours that run, and the presets
    /// the engine runs) over `items`: each item, each event it shows now
    /// (`events`), each rule that follows it, its conditions holding, the
    /// moment after the rule's `since` and within the week; each acting
    /// once, what it did said in the outcome. The starts seen are kept in
    /// `starts` (written when they changed): the first look at an event
    /// records it and acts on no move.
    pub fn on_items(&self, items: &[Item], starts: &mut Starts, tr: &Translator) -> Outcome {
        let mut out = Outcome { problems: self.problems.clone(), ..Outcome::default() };
        if self.rules.read_only() {
            return out;
        }
        let presets = engine::presets_from(&self.config, self.presets_since);
        let rules: Vec<&Rule> = self.rules.running().chain(&presets).filter(|r| matches!(r.when.kind.as_str(), "task" | "event")).collect();
        let now = self.now.timestamp().as_second();
        let today = self.now.date();
        let mut records: Vec<Act> = Vec::new();
        let mut new_ties: Vec<Edge> = Vec::new();
        let mut done: Vec<engine::Done> = Vec::new();
        let mut subjects: Vec<(String, String)> = Vec::new();
        // Never looked, or not since a rule newer than the last look: this pass records what is there and acts on
        // no move nor first sight (a rule made again weeks later never acts on what moved meanwhile).
        let baseline = starts.at == 0 || rules.iter().any(|r| r.since > starts.at);
        for item in items {
            let before = starts.seen.get(&item.address).copied();
            if item.kind == "event" {
                if !item.recurring && item.start > 0 && before != Some(item.start) {
                    starts.seen.insert(item.address.clone(), item.start);
                }
                if !starts.first.contains_key(&item.address) {
                    starts.first.insert(item.address.clone(), if baseline { 0 } else { now });
                }
            }
            if rules.is_empty() {
                continue;
            }
            // An event without CREATED is made when this device first saw it (DTSTAMP is its last change).
            let mut item = item.clone();
            if item.kind == "event" && item.created == 0 {
                item.created = starts.first.get(&item.address).copied().unwrap_or(0);
            }
            let item = &item;
            let before = if baseline { None } else { before };
            for (event, at, object) in events(item, before, now, today) {
                for rule in rules.iter().filter(|r| r.when.kind == item.kind && r.when.event == event) {
                    if at < rule.since || at < now - engine::NEWEST {
                        continue;
                    }
                    if self.acts.touched(&rule.id, &object) || records.iter().any(|a| a.rule == rule.id && a.object == object && a.pending.is_empty()) {
                        continue;
                    }
                    if !holds(&rule.when, item) {
                        continue;
                    }
                    if self.acts.made_by(&item.address, &rule.id) {
                        continue;
                    }
                    let depth = self.acts.depth_of(&item.address);
                    if depth >= declare::CHAIN {
                        out.refused.push(engine::Refused { rule: rule.id.clone(), object: object.clone(), why: "rules-refused-chain", waits: false });
                        continue;
                    }
                    if subjects.iter().all(|(a, _)| *a != object) {
                        subjects.push((object.clone(), item.title.clone()));
                    }
                    let base = Act { at: self.now.timestamp().as_millisecond(), rule: rule.id.clone(), object: object.clone(), depth: depth + 1, same: engine::same(rule), ..Act::default() };
                    match self.act_on_item(rule, item, event, at, base.clone(), tr) {
                        Ok(Some((act, files, notice, tie))) => {
                            out.notices.extend(notice);
                            new_ties.extend(tie);
                            records.push(act.clone());
                            if act.wrote || act.act == "tell" {
                                done.push(engine::Done { said: crate::agentwrites::Said { at: act.at, line: String::new(), files }, line: String::new(), act });
                            }
                        }
                        Ok(None) => {}
                        Err(why) => {
                            let waits = !matches!(why, "rules-refused-no-model" | "rules-refused-read-only");
                            if waits && !self.acts.is_pending(&rule.id, &object) {
                                records.push(Act { act: rule.then.action.clone(), pending: why.to_string(), ..base });
                            }
                            out.refused.push(engine::Refused { rule: rule.id.clone(), object: object.clone(), why, waits });
                        }
                    }
                }
            }
        }
        starts.at = now;
        if let Err(e) = starts.save() {
            out.problems.push(e);
        }
        if !new_ties.is_empty()
            && let Err(e) = LocalLinks::add_all(&self.place.ties, &new_ties)
        {
            out.problems.push(e);
        }
        if let Err(e) = acts::append(&self.place.log(), &records) {
            out.problems.push(e);
        }
        let mut names = words::Names::default();
        for model in &self.models {
            names.models.insert(model.id.clone(), model.model.name.clone());
        }
        names.subjects.extend(subjects);
        for d in &mut done {
            d.line = words::act_line(&d.act, &names, tr);
            d.said.line = d.line.clone();
        }
        out.done = done;
        out
    }

    /// `on_items` over this device's tasks and events, its starts read and
    /// written under their file's lock: the window's minute and the phone's
    /// background step never pass at once (two would both see one move).
    pub fn on_items_here(&self, items: impl FnOnce() -> Vec<Item>, tr: &Translator) -> Outcome {
        let path = Starts::path();
        // Refused, nothing acts this time: the next pass, a minute later,
        // sees the same starts and acts once.
        let acted: Result<Outcome, crate::filelock::LockRefused> = crate::filelock::with_lock(&path, || {
            let mut starts = Starts::load(&path);
            Ok(self.on_items(&items(), &mut starts, tr))
        });
        acted.unwrap_or_else(|refused| {
            eprintln!("sioul: rules: {refused}");
            Outcome::default()
        })
    }

    /// One rule's act on one task or event: a notice, or a task from a
    /// model; its act, the files it wrote, its notice, its tie ("made from").
    #[allow(clippy::type_complexity)]
    fn act_on_item(&self, rule: &Rule, item: &Item, event: &str, at: i64, base: Act, tr: &Translator) -> Result<Option<(Act, Vec<crate::agentwrites::FileChange>, Option<Notice>, Option<Edge>)>, &'static str> {
        let fixed = |key: &str| rule.then.with.get(key).and_then(Param::text).filter(|t| !t.is_empty());
        match (rule.then.kind.as_str(), rule.then.action.as_str()) {
            ("none", "tell") => {
                let level = fixed("level").unwrap_or_else(|| "now".to_string());
                if !self.tells_here && level == "now" {
                    return Err("rules-refused-elsewhere");
                }
                let notice = (level == "now").then(|| {
                    let title = fixed("words").map(|w| crate::masking::text(&w)).unwrap_or_else(|| tr.text("rules-tell-title", None));
                    let mut args = crate::i18n::args();
                    args.set("title", crate::masking::text(&item.title));
                    args.set("event", format!("{}-{event}", item.kind));
                    let body = tr.text("rules-tell-body-item", Some(&args));
                    Notice::new(base.object.clone(), notice::Kind::Minor, title, body).action(tr.text("notify-open-message", None), notice::Act::Open { address: item.address.clone(), hint: String::new() })
                });
                if let Some(notice) = &notice
                    && !(self.moment)(notice)
                {
                    return Err("rules-refused-moment");
                }
                Ok(Some((Act { act: "tell".into(), result: level.clone(), wrote: level == "now", ..base }, Vec::new(), notice, None)))
            }
            ("task", "make") => {
                let id = fixed("model").ok_or("rules-refused-no-model")?;
                let model = engine::builtin_model(&id, tr).or_else(|| store::model(&self.models, &id).map(|m| m.model.clone())).ok_or("rules-refused-no-model")?;
                let title = match rule.then.with.get("title") {
                    Some(Param::Text(text)) if !text.trim().is_empty() => format!("{} {}", model.prefix.trim(), crate::masking::text(text.trim())),
                    _ => format!("{} {}", model.prefix.trim(), crate::masking::text(item.title.trim())),
                };
                let title = title.trim().to_string();
                let project = match fixed("project") {
                    Some(id) => Some(self.store.as_ref().and_then(|s| s.get(&id)).map(|p| p.id.clone()).ok_or("rules-refused-no-project")?),
                    None => item.projects.first().cloned().or_else(|| Some(model.project.clone()).filter(|p| !p.is_empty())),
                };
                let list = match fixed("list") {
                    Some(named) => (self.find_list)(&named),
                    None => (self.lists)(&model),
                }
                .ok_or("rules-refused-no-list")?;
                if list.read_only {
                    return Err("rules-refused-read-only");
                }
                let uid = engine::task_uid(&rule.id, &base.object);
                let task = links::task_uri(&uid);
                let path = list.dir.join(format!("{uid}.ics"));
                let stamp = jiff::Timestamp::from_second(at).map_or_else(|_| self.now.clone(), |t| t.to_zoned(self.zone.clone()));
                let days = match rule.then.with.get("days") {
                    Some(Param::Number(n)) => u32::try_from(*n).ok(),
                    Some(Param::Text(t)) => t.trim().parse().ok(),
                    _ => None,
                }
                .or(model.business_days)
                .unwrap_or(crate::routetasks::UNSAID_DAYS);
                let found = (self.known)(&uid) || crate::files::metadata(&path).is_ok();
                let tie = Edge { from: task.clone(), to: base_of(&base.object).to_string(), how: engine::MADE.into() };
                let mut act = Act { act: "task".into(), result: task, wrote: !found, list: format!("{}/{}", list.account, list.id), ..base };
                let mut files = Vec::new();
                if !found {
                    let due = self.workdays.date_asked(stamp.date(), days);
                    let edit = crate::tasks::TaskEdit { title, due: due.to_string(), estimate: model.estimate.unwrap_or(0), projects: project.into_iter().collect(), supplies: model.supplies.clone(), ..crate::tasks::TaskEdit::default() };
                    let text = crate::tasks::new_task(&edit, &uid, &self.zone, &stamp)
                        .and_then(|text| crate::tasks::add_lines(&text, &[format!("{}:{}", crate::routetasks::ORIGIN, crate::lines::escape(base_of(&act.object))), format!("{}:{}", engine::RULE, crate::lines::escape(&rule.id))], &stamp))
                        .map_err(|_| "rules-refused-write")?;
                    act.digest = engine::digest(text.as_bytes());
                    crate::vdir::write_item(&path, &text).map_err(|_| "rules-refused-write")?;
                    files.push(crate::agentwrites::FileChange { path, before: None, after: Some(text) });
                }
                Ok(Some((act, files, None, Some(tie))))
            }
            _ => Err("rules-problem-coming"),
        }
    }
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
