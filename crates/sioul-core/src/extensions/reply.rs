// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! An extension's replies read (docs/extensions.md, "The calls"). An agenda
//! it handed back is parsed and counted, every bound applied before anything
//! is built (agendas a reply, bytes and lines an agenda, events an agenda),
//! a calendar cut short refused, then written again from what was parsed,
//! through an allow-list (`clean`): names are judged once parsed, as Sioul
//! reads every calendar, never on the extension's lines. It is handed on
//! whole, with the period it says it read and the days it could not: its
//! events are written by the agendas' door alone (`door`), each with the
//! time zones it needs, through the writer of the subscribed calendars and
//! the agenda's door for events. Its sets of contacts are read field by
//! field, each counted and each text cleaned (`contact_sets`): no field
//! carries a line of a card, which the contacts' door writes itself
//! (`cards`). An event may name the person of one of the reply's sets it
//! is with (`PERSON_LINE`): read and taken off its calendar, kept beside it
//! when a set of the same reply holds that person (`AgendaReply::ties`), for
//! the door to tie the event to their card. Anything that does not read as
//! the interface says is nonsense: the call ends, nothing is taken in.

use crate::agenda;
use calcard::icalendar::{ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarEntry, ICalendarParameterName, ICalendarParameterValue, ICalendarProperty, ICalendarValue};
use jiff::Timestamp;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Why a reply was not taken: said in the log, the call ended with one sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nonsense(pub String);

fn nonsense<T>(what: impl Into<String>) -> Result<T, Nonsense> {
    Err(Nonsense(what.into()))
}

/// What a problem is, for Sioul to say it in its own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    SignIn,
    Unreachable,
    Refused,
    Changed,
}

impl ProblemKind {
    pub fn word(self) -> &'static str {
        match self {
            Self::SignIn => "sign-in",
            Self::Unreachable => "unreachable",
            Self::Refused => "refused",
            Self::Changed => "changed",
        }
    }
}

/// A problem: its kind, and its detail for the log alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub kind: ProblemKind,
    pub detail: String,
}

/// The reply to a `sign-in` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInReply {
    SignedIn,
    /// Ids and names to choose among.
    Choose(Vec<(String, String)>),
    Cancelled,
    Problem(Problem),
}

/// An agenda handed back, read, counted and written again; its files are the door's to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaReply {
    pub id: String,
    pub name: String,
    /// Its calendar written again from what was parsed (`clean`): its events,
    /// with the properties of the allow-list alone, and the time zones they
    /// name, each once.
    pub calendar: String,
    /// How many events it holds.
    pub events: usize,
    /// The period the extension says it read (seconds since 1970, from and
    /// until): the door removes a marked event of it no longer in the answer.
    /// None: nothing is removed.
    pub read: Option<(i64, i64)>,
    /// Periods not read this time (seconds since 1970, from and until):
    /// nothing in them is changed.
    pub unread: Vec<(i64, i64)>,
    /// The extension's suggestion that these are the person's own busy time
    /// (absent reads false). A suggestion, not a verdict: the person's
    /// per-agenda choice (`[extensions.busy]`) decides the transparency the
    /// door writes; this is only the default for that choice (Planity true,
    /// Skolengo false). Interface stays version 1 (additive).
    pub busy: bool,
    /// What becomes of an event the service cancelled (`STATUS:CANCELLED`),
    /// as the extension says of this agenda (`"cancelled": "remove"`, 28
    /// November 2026): kept, said cancelled in its title (absent, as a Sioul
    /// before wrote it: a salon's bookings keep their history), or taken out
    /// of the calendar (a lesson that will not happen). Interface stays
    /// version 1 (additive: a Sioul before keeps every cancelled event).
    pub cancelled: Cancelled,
    /// The person each event is with, by the event's own UID (as the
    /// extension wrote it): a person of a set of contacts this same reply
    /// hands back, named on the event by `PERSON_LINE`. The door ties the
    /// event to that person's card (`door::lessons`). An event naming a
    /// person the reply's sets do not hold is tied to nobody. Interface stays
    /// version 1 (additive: a Sioul before it drops the line with every `X-` line).
    pub ties: BTreeMap<String, Tied>,
}

/// What the door does with an agenda's cancelled events (`AgendaReply::cancelled`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Cancelled {
    /// Kept in the calendar, "Cancelled: …" in its title and `STATUS:CANCELLED`:
    /// a record of what was booked (Planity's appointments).
    #[default]
    Keep,
    /// Never written, and taken out of the calendar when it is there: what was
    /// cancelled no longer is (a pupil's lesson: decided 26 November 2026).
    Remove,
}

/// The person an event is with: the set and the person's own id in it, as
/// the extension gave them (never written as they are: the door writes the
/// card's UID), and the person's name as the service writes it, which the
/// door writes as the event's `CONTACT`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tied {
    pub set: String,
    pub person: String,
    pub name: String,
}

/// The line by which an extension names, on an event of its agenda, the
/// person of one of its sets of contacts the event is with:
/// `X-SIOUL-PERSON;X-SIOUL-SET=<set id>:<person id>`, the id escaped as a
/// text (RFC 5545 §3.3.11). Read and taken off by Sioul (`clean`), never
/// written anywhere.
pub const PERSON_LINE: &str = "X-SIOUL-PERSON";
/// Its parameter naming the set.
pub const SET_PARAMETER: &str = "X-SIOUL-SET";
/// The most categories of its own an extension's event holds (`CATEGORIES`:
/// a salon's services), each a text of `MOST_TEXT` characters at most.
pub const MOST_CATEGORIES: usize = 16;

/// A person a set of contacts holds, read and cleaned: every text without
/// control characters nor marks that turn a line around, on one line but the
/// note; "" (or no value) where the extension gave none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Person {
    /// The extension's own stable id for that person: never shown, never
    /// written as it is (the door writes a hash of it: `extensions::person_mark`).
    pub id: String,
    /// The name, as the service writes it ("Marie Exemple", "EXEMPLE Marie").
    pub name: String,
    /// The given and family names, when the service keeps them apart: never
    /// guessed from `name`.
    pub given: String,
    pub family: String,
    pub phones: Vec<String>,
    /// E-mail addresses.
    pub emails: Vec<String>,
    pub org: String,
    /// The one text that may hold several lines.
    pub note: String,
    /// The `https` addresses of the person's own public pages (a GitHub
    /// profile), `MOST_PROFILES` at most: written on the card as `URL`, and a
    /// third proof that binds a card that carries one (`cards`). Interface
    /// stays version 1 (additive).
    pub profiles: Vec<String>,
}

/// A set of contacts handed back (a business's clients), its people read:
/// written by the contacts' door alone (`cards`), into the address book the
/// person chose for it. Interface stays version 1 (additive).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContactSet {
    /// As an agenda's: lower-case letters, digits and `-`, 48 at most, stable.
    pub id: String,
    pub name: String,
    pub people: Vec<Person>,
    /// The extension says the people of this set are the clients of the
    /// person signed in (`"clients": true`; absent reads false): Sioul then
    /// makes them clients unless the person takes the set back
    /// (docs/clients.md). Additive: the interface stays version 1.
    pub clients: bool,
    /// A card of this set the person deletes does not come back (the people
    /// of public threads: their removal is theirs to ask); absent, false: a
    /// deleted card comes back while the service has the person, as a
    /// business's clients do. Interface stays version 1 (additive).
    pub let_go: bool,
}

/// What the service says of an item of a set of tasks now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemState {
    Open,
    Done,
    Dropped,
}

impl ItemState {
    /// The interface's word.
    pub fn word(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
            Self::Dropped => "dropped",
        }
    }
}

/// A day or a moment an item gives (`start`, `due`): a day as the service
/// says it, or an instant (seconds since 1970).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Day(jiff::civil::Date),
    At(i64),
}

/// The words `why` may say (docs/extensions.md, "What it hands back: tasks");
/// any other reads `other`.
pub const WHY: [&str; 5] = ["assigned", "review", "authored", "mentioned", "other"];

/// An item of a set of tasks, read and cleaned: written by the tasks' door
/// alone (`super::tasks`), which writes every line itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskItem {
    /// The service's stable id: never shown, never written as it is (the
    /// door writes a hash of it: `extensions::item_mark`). One id is one item
    /// across all the sets of a reply.
    pub id: String,
    pub title: String,
    /// The service's words, new lines kept; "" none.
    pub text: String,
    /// Its `https` page: the proof that binds a task the person has; "" none.
    pub address: String,
    /// Other addresses of the same item (GitHub's `…/pull/12` beside
    /// `…/issues/12`), used only to bind.
    pub also: Vec<String>,
    pub state: ItemState,
    /// When it was closed (seconds since 1970).
    pub closed: Option<i64>,
    pub start: Option<When>,
    pub due: Option<When>,
    /// Its last change at the service (seconds since 1970): read, not written.
    pub updated: Option<i64>,
    pub labels: Vec<String>,
    /// Names or logins as the service writes them, shown as plain text.
    pub assigned: Vec<String>,
    /// A hint of project (a repository, a class); "" none.
    pub context: String,
    /// Why it is the person's: one of `WHY`; "" unsaid.
    pub why: String,
    /// A suggestion of area, `work`, `admin` or `leisure`; "" none.
    pub area: String,
}

/// A set of tasks handed back (GitHub's issues assigned to the person): its
/// items written by the tasks' door alone into the list the person chose for
/// it. Interface stays version 1 (additive).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskSet {
    /// As an agenda's: lower-case letters, digits and `-`, 48 at most, stable.
    pub id: String,
    pub name: String,
    /// The items are every one the set holds now: an open task of the set
    /// missing from the reply may be let go. Absent: absence proves nothing.
    pub whole: bool,
    pub items: Vec<TaskItem>,
}

/// The reply to a `refresh` call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RefreshReply {
    pub agendas: Vec<AgendaReply>,
    pub contacts: Vec<ContactSet>,
    pub tasks: Vec<TaskSet>,
    /// What the extension keeps on this device until its next refresh
    /// (`MOST_MEMO` bytes): none (absent or null) keeps the one kept; a text
    /// replaces it; "" forgets it. Interface stays version 1 (additive).
    pub memo: Option<String>,
    pub problem: Option<Problem>,
}

/// The most agendas a reply names.
pub const MOST_AGENDAS: usize = 32;
/// The most events an agenda holds.
pub const MOST_EVENTS: usize = 20_000;
/// The most an agenda's calendar weighs, and its most lines: counted on the
/// text before it is parsed, so that the parser's tree stays bounded too.
pub const MOST_BYTES: usize = 8 << 20;
pub const MOST_LINES: usize = 250_000;
/// The most the time zones an agenda names weigh, written: a zone is a few
/// hundred bytes (an extension that writes times in UTC needs none).
pub const MOST_ZONE_BYTES: usize = 64 << 10;
const MOST_CHOICES: usize = 200;
const MOST_PERIODS: usize = 400;
/// The most sets of contacts a reply names.
pub const MOST_SETS: usize = 8;
/// The most people a set of contacts holds.
pub const MOST_PEOPLE: usize = 20_000;
/// The most characters a person's text holds once cleaned (its id, its
/// names, a number, an address, its organisation), and its note.
pub const MOST_TEXT: usize = 256;
pub const MOST_NOTE: usize = 2_000;
/// The most numbers, and the most e-mail addresses, a person holds.
pub const MOST_VALUES: usize = 8;
/// The most profile addresses a person holds.
pub const MOST_PROFILES: usize = 4;
/// The longest period an agenda says it read: a little more than a year.
const MOST_READ: i64 = 400 * 86_400;
/// The most sets of tasks a reply names.
pub const MOST_TASK_SETS: usize = 8;
/// The most items a set of tasks holds.
pub const MOST_ITEMS: usize = 5_000;
/// The most characters an item's text holds once cleaned.
pub const MOST_ITEM_TEXT: usize = 8_000;
/// The most labels, people assigned and other addresses an item holds.
pub const MOST_LABELS: usize = 32;
pub const MOST_ASSIGNED: usize = 16;
pub const MOST_ALSO: usize = 4;
/// The most bytes of an extension's memo, measured as Sioul hands it back:
/// a JSON string, escaped, with its quotes. The call that carries it may
/// weigh twice as much (`sioul_sync::extensions::engine::Limits::call`).
pub const MOST_MEMO: usize = 64 << 10;

/// A memo's weight as the next `refresh` call carries it: its JSON string,
/// escaped, with its quotes (`MOST_MEMO`).
pub fn memo_weight(memo: &str) -> usize {
    serde_json::to_string(memo).map_or(usize::MAX, |text| text.len())
}

fn parse(text: &str) -> Result<serde_json::Map<String, Value>, Nonsense> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => Ok(map),
        _ => nonsense("a reply that is not a JSON object"),
    }
}

/// A plain text of at most `most` characters, no control character nor mark
/// that turns a line around (a name is shown as written, never as Sioul's
/// voice); none when empty.
fn plain(value: &Value, most: usize) -> Option<String> {
    let text: String = value.as_str()?.chars().filter(|c| !c.is_control() && !direction(*c)).collect();
    let text = text.trim();
    (!text.is_empty() && text.chars().count() <= most).then(|| text.to_string())
}

fn problem(value: &Value) -> Result<Problem, Nonsense> {
    let kind = match value["kind"].as_str() {
        Some("sign-in") => ProblemKind::SignIn,
        Some("unreachable") => ProblemKind::Unreachable,
        Some("refused") => ProblemKind::Refused,
        Some("changed") => ProblemKind::Changed,
        _ => return nonsense("a problem of no known kind"),
    };
    let detail: String = value["detail"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(300).collect();
    Ok(Problem { kind, detail })
}

/// A `sign-in` call's reply.
pub fn sign_in_reply(text: &str) -> Result<SignInReply, Nonsense> {
    let reply = parse(text)?;
    if reply.get("signed_in") == Some(&Value::Bool(true)) {
        return Ok(SignInReply::SignedIn);
    }
    if reply.get("cancelled") == Some(&Value::Bool(true)) {
        return Ok(SignInReply::Cancelled);
    }
    if let Some(found) = reply.get("problem") {
        return Ok(SignInReply::Problem(problem(found)?));
    }
    let Some(Value::Array(choices)) = reply.get("choose") else { return nonsense("a sign-in's reply of no known form") };
    if choices.is_empty() || choices.len() > MOST_CHOICES {
        return nonsense("no choice, or too many");
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for choice in choices {
        let (Some(id), Some(name)) = (plain(&choice["id"], 64), plain(&choice["name"], 120)) else { return nonsense("a choice without its id or name") };
        if out.iter().any(|(i, _)| *i == id) {
            return nonsense("a choice offered twice");
        }
        out.push((id, name));
    }
    Ok(SignInReply::Choose(out))
}

/// An instant as the interface writes it (RFC 3339).
fn instant(value: &Value) -> Option<i64> {
    value.as_str()?.parse::<Timestamp>().ok().map(Timestamp::as_second)
}

/// A `refresh` call's reply, each agenda checked and made files.
pub fn refresh_reply(text: &str) -> Result<RefreshReply, Nonsense> {
    let reply = parse(text)?;
    let problem = match reply.get("problem") {
        None | Some(Value::Null) => None,
        Some(found) => Some(problem(found)?),
    };
    // Each agenda with the people its events name, tied once the sets are read.
    let mut agendas: Vec<(AgendaReply, BTreeMap<String, (String, String)>)> = Vec::new();
    let listed: &[Value] = match reply.get("agendas") {
        None | Some(Value::Null) => &[],
        Some(Value::Array(all)) => all,
        Some(_) => return nonsense("agendas that are not a list"),
    };
    // Counted before anything is read further.
    if listed.len() > MOST_AGENDAS {
        return nonsense("more agendas than a reply holds");
    }
    for agenda in listed {
        let id = agenda["id"].as_str().unwrap_or("");
        if !set_id(id) {
            return nonsense("an agenda's id that is not one");
        }
        if agendas.iter().any(|(a, _)| a.id == id) {
            return nonsense("an agenda handed twice");
        }
        let Some(name) = plain(&agenda["name"], 80) else { return nonsense("an agenda without a name") };
        let Some(calendar) = agenda["calendar"].as_str() else { return nonsense("an agenda without its calendar") };
        if calendar.len() > MOST_BYTES || calendar.bytes().filter(|b| *b == b'\n').count() > MOST_LINES {
            return nonsense("an agenda larger than an agenda may be");
        }
        // A calendar cut short (a component left open, no end) is no answer: the parser would accept it.
        if crate::subscribed::shape(calendar).is_none() {
            return nonsense("a calendar cut short");
        }
        let (calendar, events, named) = clean_named(calendar)?;
        let read = match &agenda["period"] {
            Value::Null => None,
            period => {
                let (Some(from), Some(until)) = (instant(&period["from"]), instant(&period["until"])) else { return nonsense("a period read that does not read") };
                if until <= from || until - from > MOST_READ {
                    return nonsense("a period read out of bounds");
                }
                Some((from, until))
            }
        };
        let mut unread = Vec::new();
        for period in agenda["unread"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
            let (Some(from), Some(until)) = (instant(&period["from"]), instant(&period["until"])) else { return nonsense("an unread period that does not read") };
            if until <= from || until - from > 31 * 86_400 {
                return nonsense("an unread period out of bounds");
            }
            unread.push((from, until));
        }
        if unread.len() > MOST_PERIODS {
            return nonsense("too many unread periods");
        }
        // The extension's suggestion, parsed leniently: anything but `true` reads false.
        let busy = agenda["busy"].as_bool().unwrap_or(false);
        // What becomes of its cancelled events, leniently too: anything but "remove" keeps them.
        let cancelled = if agenda["cancelled"].as_str() == Some("remove") { Cancelled::Remove } else { Cancelled::Keep };
        agendas.push((AgendaReply { id: id.to_string(), name, calendar, events, read, unread, busy, cancelled, ties: BTreeMap::new() }, named));
    }
    let contacts = contact_sets(reply.get("contacts"))?;
    // Each event's person, when a set of this reply holds them: with their name as the service writes it.
    let people: BTreeMap<(&str, &str), &str> = contacts.iter().flat_map(|set| set.people.iter().map(move |p| ((set.id.as_str(), p.id.as_str()), p.name.as_str()))).collect();
    let agendas = agendas
        .into_iter()
        .map(|(mut agenda, named)| {
            agenda.ties = named
                .into_iter()
                .filter_map(|(event, (set, person))| {
                    let name = people.get(&(set.as_str(), person.as_str()))?.to_string();
                    Some((event, Tied { set, person, name }))
                })
                .collect();
            agenda
        })
        .collect();
    let tasks = task_sets(reply.get("tasks"))?;
    // Kept as it is written, never shown nor logged: only its size is checked.
    let memo = match reply.get("memo") {
        None | Some(Value::Null) => None,
        Some(Value::String(memo)) if memo_weight(memo) <= MOST_MEMO => Some(memo.clone()),
        Some(Value::String(_)) => return nonsense("a memo larger than Sioul keeps"),
        Some(_) => return nonsense("a memo that is not a text"),
    };
    Ok(RefreshReply { agendas, contacts, tasks, memo, problem })
}

/// Whether `text` is an address an item may give: `https`, a host name
/// (`manifest::host_name`) with an optional port and nothing else before the
/// path (no user name, no `\`, no `%`: a browser reads `\` as `/`, so
/// `https://evil.example\.github.com/` would open `evil.example`), no space
/// nor control character, 256 characters at most.
pub fn web_address(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("https://") else { return false };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    let port_fits = port.is_none_or(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()));
    text.chars().count() <= MOST_TEXT && super::manifest::host_name(host) && port_fits && !text.chars().any(|c| c.is_whitespace() || c.is_control() || direction(c))
}

/// An item's address: "" when absent or null; nonsense when it is not one.
fn item_address(value: Option<&Value>, what: &str) -> Result<String, Nonsense> {
    let text = person_text(value, MOST_TEXT, false, what)?;
    if !text.is_empty() && !web_address(&text) {
        return nonsense(format!("{what} that is not an https address"));
    }
    Ok(text)
}

/// A list of texts of an item (`labels`, `assigned`, `also`): counted before
/// each is read, each a text of one line, an empty one or one said twice passed over.
fn item_texts(value: Option<&Value>, most: usize, what: &str) -> Result<Vec<String>, Nonsense> {
    let listed: &[Value] = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(all)) => all,
        Some(_) => return nonsense(format!("{what} that are not a list")),
    };
    if listed.len() > most {
        return nonsense(format!("more {what} than an item holds"));
    }
    let mut out = Vec::new();
    for one in listed {
        let text = person_text(Some(one), MOST_TEXT, false, what)?;
        if !text.is_empty() && !out.contains(&text) {
            out.push(text);
        }
    }
    Ok(out)
}

/// An instant of an item: none when absent or null; nonsense when it does not read.
fn item_instant(value: Option<&Value>, what: &str) -> Result<Option<i64>, Nonsense> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(found) => match instant(found) {
            Some(at) => Ok(Some(at)),
            None => nonsense(format!("{what} that is not an instant")),
        },
    }
}

/// A day (`2026-11-20`) or an instant of an item.
fn item_when(value: Option<&Value>, what: &str) -> Result<Option<When>, Nonsense> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.len() == 10 => match text.parse::<jiff::civil::Date>() {
            Ok(day) => Ok(Some(When::Day(day))),
            Err(_) => nonsense(format!("{what} that is not a day")),
        },
        Some(found) => match instant(found) {
            Some(at) => Ok(Some(When::At(at))),
            None => nonsense(format!("{what} that is neither a day nor an instant")),
        },
    }
}

/// A refresh's sets of tasks (docs/extensions.md, "What it hands back:
/// tasks"): the sets counted on the reply, the items of each before any is
/// read, every text cleaned and bounded, every address checked. A set or an
/// item handed twice in a set, an item without an id, a title or a state,
/// is nonsense.
fn task_sets(value: Option<&Value>) -> Result<Vec<TaskSet>, Nonsense> {
    let listed: &[Value] = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(all)) => all,
        Some(_) => return nonsense("tasks that are not a list"),
    };
    if listed.len() > MOST_TASK_SETS {
        return nonsense("more sets of tasks than a reply holds");
    }
    let mut sets: Vec<TaskSet> = Vec::new();
    for set in listed {
        let id = set["id"].as_str().unwrap_or("");
        if !set_id(id) {
            return nonsense("a set of tasks whose id is not one");
        }
        if sets.iter().any(|s| s.id == id) {
            return nonsense("a set of tasks handed twice");
        }
        let name = person_text(set.get("name"), MOST_TEXT, false, "a set's name")?;
        if name.is_empty() {
            return nonsense("a set of tasks without a name");
        }
        let whole = match set.get("whole") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(whole)) => *whole,
            Some(_) => return nonsense("a set's whole that is not true or false"),
        };
        let items: &[Value] = match set.get("items") {
            None | Some(Value::Null) => &[],
            Some(Value::Array(all)) => all,
            Some(_) => return nonsense("items that are not a list"),
        };
        // Counted before any is read.
        if items.len() > MOST_ITEMS {
            return nonsense("more items than a set of tasks holds");
        }
        let mut read: Vec<TaskItem> = Vec::with_capacity(items.len());
        let mut ids = BTreeSet::new();
        for item in items {
            if !item.is_object() {
                return nonsense("an item that is not one");
            }
            let id = person_text(item.get("id"), MOST_TEXT, false, "an item's id")?;
            let title = person_text(item.get("title"), MOST_TEXT, false, "an item's title")?;
            if id.is_empty() || title.is_empty() {
                return nonsense("an item without an id or a title");
            }
            if !ids.insert(id.clone()) {
                return nonsense("an item handed twice");
            }
            let state = match item.get("state").and_then(Value::as_str) {
                Some("open") => ItemState::Open,
                Some("done") => ItemState::Done,
                Some("dropped") => ItemState::Dropped,
                _ => return nonsense("an item of no known state"),
            };
            let also = item_texts(item.get("also"), MOST_ALSO, "other addresses")?;
            if also.iter().any(|a| !web_address(a)) {
                return nonsense("another address that is not an https address");
            }
            // Lenient: a word a later interface adds reads `other`; an area unknown is no suggestion.
            let why = person_text(item.get("why"), MOST_TEXT, false, "a why")?;
            let why = if why.is_empty() || WHY.contains(&why.as_str()) { why } else { "other".to_string() };
            let area = person_text(item.get("area"), MOST_TEXT, false, "an area")?;
            let area = if matches!(area.as_str(), "work" | "admin" | "leisure") { area } else { String::new() };
            read.push(TaskItem {
                id,
                title,
                text: person_text(item.get("text"), MOST_ITEM_TEXT, true, "an item's text")?,
                address: item_address(item.get("address"), "an item's address")?,
                also,
                state,
                closed: item_instant(item.get("closed"), "a closing")?,
                start: item_when(item.get("start"), "a start")?,
                due: item_when(item.get("due"), "a due day")?,
                updated: item_instant(item.get("updated"), "a last change")?,
                labels: item_texts(item.get("labels"), MOST_LABELS, "labels")?,
                assigned: item_texts(item.get("assigned"), MOST_ASSIGNED, "people assigned")?,
                context: person_text(item.get("context"), MOST_TEXT, false, "a context")?,
                why,
                area,
            });
        }
        sets.push(TaskSet { id: id.to_string(), name, whole, items: read });
    }
    Ok(sets)
}

/// Whether `id` may name an agenda or a set of contacts: lower-case letters,
/// digits and `-`, 48 at most, not beginning with `-`.
fn set_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 48 && !id.starts_with('-') && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A text of a person: "" when absent, null or empty once cleaned; nonsense
/// when it is no text, or longer than `most` characters once cleaned (control
/// characters and marks that turn a line around taken out, a new line kept
/// in a note alone).
fn person_text(value: Option<&Value>, most: usize, lines: bool, what: &str) -> Result<String, Nonsense> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => {
            let kept = plain_value(text, lines);
            let kept = kept.trim();
            if kept.chars().count() > most {
                return nonsense(format!("{what} longer than it may be"));
            }
            Ok(kept.to_string())
        }
        Some(_) => nonsense(format!("{what} that is not a text")),
    }
}

/// A person's numbers or addresses: counted before each is read
/// (`MOST_VALUES`), each a text of one line (`MOST_TEXT`), an empty one
/// passed over.
fn person_values(value: Option<&Value>, what: &str) -> Result<Vec<String>, Nonsense> {
    let listed: &[Value] = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(all)) => all,
        Some(_) => return nonsense(format!("{what} that are not a list")),
    };
    if listed.len() > MOST_VALUES {
        return nonsense(format!("more {what} than a person holds"));
    }
    let mut out = Vec::new();
    for one in listed {
        let text = person_text(Some(one), MOST_TEXT, false, what)?;
        if !text.is_empty() {
            out.push(text);
        }
    }
    Ok(out)
}

/// A person's profile addresses: counted before each is read
/// (`MOST_PROFILES`), each an `https` address (`web_address`), one said
/// twice kept once.
fn person_profiles(value: Option<&Value>) -> Result<Vec<String>, Nonsense> {
    let listed = item_texts(value, MOST_PROFILES, "profiles")?;
    if listed.iter().any(|p| !web_address(p)) {
        return nonsense("a profile that is not an https address");
    }
    Ok(listed)
}

/// A refresh's sets of contacts (docs/extensions.md, "What it hands back:
/// contacts"): the sets counted on the reply, the people of each before any
/// is read, every text of each person cleaned and bounded. A set or a person
/// handed twice, a person without an id or a name, is nonsense.
fn contact_sets(value: Option<&Value>) -> Result<Vec<ContactSet>, Nonsense> {
    let listed: &[Value] = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(all)) => all,
        Some(_) => return nonsense("contacts that are not a list"),
    };
    if listed.len() > MOST_SETS {
        return nonsense("more sets of contacts than a reply holds");
    }
    let mut sets: Vec<ContactSet> = Vec::new();
    for set in listed {
        let id = set["id"].as_str().unwrap_or("");
        if !set_id(id) {
            return nonsense("a set of contacts whose id is not one");
        }
        if sets.iter().any(|s| s.id == id) {
            return nonsense("a set of contacts handed twice");
        }
        let name = person_text(set.get("name"), MOST_TEXT, false, "a set's name")?;
        if name.is_empty() {
            return nonsense("a set of contacts without a name");
        }
        let let_go = match set.get("let_go") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(let_go)) => *let_go,
            Some(_) => return nonsense("a set's let_go that is not true or false"),
        };
        let people: &[Value] = match set.get("people") {
            None | Some(Value::Null) => &[],
            Some(Value::Array(all)) => all,
            Some(_) => return nonsense("people that are not a list"),
        };
        // Counted before any is read.
        if people.len() > MOST_PEOPLE {
            return nonsense("more people than a set of contacts holds");
        }
        let mut read: Vec<Person> = Vec::with_capacity(people.len());
        let mut ids = BTreeSet::new();
        for person in people {
            if !person.is_object() {
                return nonsense("a person that is not one");
            }
            let id = person_text(person.get("id"), MOST_TEXT, false, "a person's id")?;
            let name = person_text(person.get("name"), MOST_TEXT, false, "a person's name")?;
            if id.is_empty() || name.is_empty() {
                return nonsense("a person without an id or a name");
            }
            if !ids.insert(id.clone()) {
                return nonsense("a person handed twice");
            }
            read.push(Person {
                id,
                name,
                given: person_text(person.get("given"), MOST_TEXT, false, "a given name")?,
                family: person_text(person.get("family"), MOST_TEXT, false, "a family name")?,
                phones: person_values(person.get("phones"), "numbers")?,
                emails: person_values(person.get("emails"), "addresses")?,
                org: person_text(person.get("org"), MOST_TEXT, false, "an organisation")?,
                note: person_text(person.get("note"), MOST_NOTE, true, "a note")?,
                profiles: person_profiles(person.get("profiles"))?,
            });
        }
        // The extension's word, read leniently as `busy`: anything but `true` reads false.
        let clients = set.get("clients").and_then(Value::as_bool).unwrap_or(false);
        sets.push(ContactSet { id: id.to_string(), name, people: read, clients, let_go });
    }
    Ok(sets)
}

/// Whether a refresh's reply hands back only the kinds of data its manifest
/// says it brings (`Offer::brings`): agendas from an extension that brings
/// none, or contacts from one that brings none, is nonsense, nothing of the
/// reply taken in. An empty list is no data.
pub fn check_brought(reply: &RefreshReply, brings: &[String]) -> Result<(), Nonsense> {
    let brings = |kind: &str| brings.iter().any(|b| b == kind);
    if !reply.agendas.is_empty() && !brings("agenda") {
        return nonsense("agendas from an extension that does not bring them");
    }
    if !reply.contacts.is_empty() && !brings("contacts") {
        return nonsense("contacts from an extension that does not bring them");
    }
    if !reply.tasks.is_empty() && !brings("tasks") {
        return nonsense("tasks from an extension that does not bring them");
    }
    Ok(())
}

/// The host of an address an item or a person gives (`web_address`): its
/// name, in lower case, without a port.
fn host_of(address: &str) -> String {
    let rest = address.strip_prefix("https://").unwrap_or(address);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    authority.rsplit_once(':').map_or(authority, |(host, _)| host).to_ascii_lowercase()
}

/// Whether a reply names only sites of the extension's own service: each
/// item's `address` and `also`, each person's `profiles`, on a host that
/// belongs with one of the offer's `hosts` (the same, or the same
/// organisational domain: `github.com` with `api.github.com`; never a name
/// under a public suffix, `x.github.io` with `github.io`). An address on any
/// other site would bind, and later close or drop, a task of the person's
/// that links there, or plant a link on a card: the whole reply is nonsense.
pub fn check_sites(reply: &RefreshReply, hosts: &[String]) -> Result<(), Nonsense> {
    let ours = |address: &str| {
        let host = host_of(address);
        hosts.iter().any(|h| crate::trust::aligned(&host, h))
    };
    let items = reply.tasks.iter().flat_map(|s| s.items.iter()).flat_map(|i| std::iter::once(&i.address).chain(i.also.iter())).filter(|a| !a.is_empty());
    let profiles = reply.contacts.iter().flat_map(|s| s.people.iter()).flat_map(|p| p.profiles.iter());
    if let Some(stranger) = items.chain(profiles).find(|a| !ours(a)) {
        return nonsense(format!("an address on a site that is not the service's: {}", host_of(stranger)));
    }
    Ok(())
}

/// What an extension's event keeps (X3, X4): its identifier, start, end or
/// duration, title, place, description, status, busy or free, categories
/// (its own, which the door writes after the extension's name: a salon's
/// services), its stamps and sequence. Dropped in this version: guests,
/// organizer, alarms, every `X-` line (Sioul's own included: a reminder, the
/// time kept around, costs, an area, ties to your things are yours, never an
/// extension's; the person an event is with, `PERSON_LINE`, is read before
/// and never kept), repeat rules, links, contacts (the door writes its own),
/// attachments, conference lines, class.
const KEPT: [ICalendarProperty; 14] = [
    ICalendarProperty::Uid,
    ICalendarProperty::Dtstart,
    ICalendarProperty::Dtend,
    ICalendarProperty::Duration,
    ICalendarProperty::Summary,
    ICalendarProperty::Location,
    ICalendarProperty::Description,
    ICalendarProperty::Status,
    ICalendarProperty::Transp,
    ICalendarProperty::Categories,
    ICalendarProperty::Dtstamp,
    ICalendarProperty::Created,
    ICalendarProperty::LastModified,
    ICalendarProperty::Sequence,
];

/// What a time zone's own parts (its standard and daylight times) keep.
const ZONE_KEPT: [ICalendarProperty; 6] = [ICalendarProperty::Dtstart, ICalendarProperty::Tzoffsetfrom, ICalendarProperty::Tzoffsetto, ICalendarProperty::Tzname, ICalendarProperty::Rrule, ICalendarProperty::Rdate];

/// A mark that turns a line around (U+202E and its kin).
fn direction(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// A text value as Sioul shows it: no control character (a new line kept in
/// a description alone), no mark that turns a line around.
fn plain_value(text: &str, lines: bool) -> String {
    text.chars().filter(|c| !(c.is_control() && !(lines && *c == '\n')) && !direction(*c)).collect()
}

/// A line of an event or a zone, kept when its name is in `kept`: with its
/// time zone and its value's type alone among its parameters (no link, no
/// `X-` parameter), its texts plain.
fn kept_entry(entry: &ICalendarEntry, kept: &[ICalendarProperty]) -> Option<ICalendarEntry> {
    if !kept.contains(&entry.name) {
        return None;
    }
    let params = entry.params.iter().filter(|p| matches!(p.name, ICalendarParameterName::Tzid | ICalendarParameterName::Value)).cloned().collect();
    let lines = entry.name == ICalendarProperty::Description;
    let values = entry
        .values
        .iter()
        .map(|value| match value {
            ICalendarValue::Text(text) => ICalendarValue::Text(plain_value(text, lines)),
            other => other.clone(),
        })
        .collect();
    Some(ICalendarEntry { name: entry.name.clone(), params, values })
}

/// An agenda's calendar read as Sioul reads every calendar, its events
/// counted (no more than an agenda holds), then written again from what was
/// parsed: each event at the calendar's top with the lines of `KEPT` alone
/// and no component inside it; the time zones the kept events name, once
/// each, with their standard and daylight times alone; nothing else (an
/// override of a series, a task, a zone no event names). Each event has a
/// UID of its own and a start. The text, and how many events it holds.
pub fn clean(calendar: &str) -> Result<(String, usize), Nonsense> {
    clean_named(calendar).map(|(text, events, _)| (text, events))
}

/// The person an event names (`PERSON_LINE`), once at most: its set's id and
/// the person's id, cleaned as a person's id in a set is (`person_text`).
/// None when it names nobody; nonsense when the line is not one.
fn person_named(event: &ICalendarComponent) -> Result<Option<(String, String)>, Nonsense> {
    let mut named = None;
    for entry in event.entries.iter().filter(|e| matches!(&e.name, ICalendarProperty::Other(n) if n.eq_ignore_ascii_case(PERSON_LINE))) {
        if named.is_some() {
            return nonsense("an event naming two people");
        }
        let set = entry
            .params
            .iter()
            .find(|p| matches!(&p.name, ICalendarParameterName::Other(n) if n.eq_ignore_ascii_case(SET_PARAMETER)))
            .and_then(|p| match &p.value {
                ICalendarParameterValue::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .unwrap_or("");
        let person = match entry.values.as_slice() {
            [one] => one.as_text().map(|text| plain_value(text, false).trim().to_string()).unwrap_or_default(),
            _ => String::new(),
        };
        if !set_id(set) || person.is_empty() || person.chars().count() > MOST_TEXT {
            return nonsense("an event's person that is not one");
        }
        named = Some((set.to_string(), person));
    }
    Ok(named)
}

/// `clean`, with the person each event names (`PERSON_LINE`), by the event's
/// UID; that line is never kept. An event's own categories (`CATEGORIES`, a
/// salon's services) are counted: `MOST_CATEGORIES` at most, each
/// `MOST_TEXT` characters at most once plain.
fn clean_named(calendar: &str) -> Result<(String, usize, BTreeMap<String, (String, String)>), Nonsense> {
    let Some(read) = agenda::parse(calendar) else { return nonsense("a calendar that is not one") };
    let Some(root) = read.components.first().filter(|c| c.component_type == ICalendarComponentType::VCalendar) else { return nonsense("a calendar that is not one") };
    let top: Vec<&ICalendarComponent> = root.component_ids.iter().filter_map(|i| read.components.get(*i as usize)).collect();
    let listed = top.iter().filter(|c| c.component_type == ICalendarComponentType::VEvent).count();
    if listed > MOST_EVENTS {
        return nonsense("more events than an agenda holds");
    }
    let head = vec![
        ICalendarEntry { name: ICalendarProperty::Version, params: Vec::new(), values: vec![ICalendarValue::Text("2.0".into())] },
        ICalendarEntry { name: ICalendarProperty::Prodid, params: Vec::new(), values: vec![ICalendarValue::Text("-//Sioul//Extension//EN".into())] },
    ];
    let mut out = ICalendar { components: vec![ICalendarComponent { component_type: ICalendarComponentType::VCalendar, entries: head, component_ids: Vec::new() }] };
    let (mut events, mut uids, mut named) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    let mut people = BTreeMap::new();
    for event in top.iter().filter(|c| c.component_type == ICalendarComponentType::VEvent) {
        // An override of a series: no series in this version.
        if event.property(&ICalendarProperty::RecurrenceId).is_some() {
            continue;
        }
        let entries: Vec<ICalendarEntry> = event.entries.iter().filter_map(|e| kept_entry(e, &KEPT)).collect();
        let uid = entries.iter().find(|e| e.name == ICalendarProperty::Uid).and_then(|e| e.values.first()).and_then(|v| v.as_text()).map(str::trim).unwrap_or("");
        let starts = entries.iter().any(|e| e.name == ICalendarProperty::Dtstart && matches!(e.values.first(), Some(ICalendarValue::PartialDateTime(_))));
        if uid.is_empty() || uid.len() > 255 || !starts {
            return nonsense("an event without its UID or its start");
        }
        if !uids.insert(uid.to_string()) {
            return nonsense("an event's UID twice");
        }
        let categories: Vec<&str> = entries.iter().filter(|e| e.name == ICalendarProperty::Categories).flat_map(|e| e.values.iter().filter_map(|v| v.as_text())).collect();
        if categories.len() > MOST_CATEGORIES || categories.iter().any(|c| c.trim().chars().count() > MOST_TEXT) {
            return nonsense("an event with more categories than it may hold");
        }
        if let Some(person) = person_named(event)? {
            people.insert(uid.to_string(), person);
        }
        named.extend(entries.iter().filter_map(|e| e.tz_id().map(str::to_string)));
        events.push(ICalendarComponent { component_type: ICalendarComponentType::VEvent, entries, component_ids: Vec::new() });
    }
    // The zones the events name, each once, before the events.
    let mut zone_bytes = 0usize;
    let mut written = BTreeSet::new();
    for zone in top.iter().filter(|c| c.component_type == ICalendarComponentType::VTimezone) {
        let Some(tzid) = zone.property(&ICalendarProperty::Tzid).and_then(|e| e.values.first()).and_then(|v| v.as_text()).map(|t| plain_value(t, false)) else { continue };
        if !named.contains(&tzid) || !written.insert(tzid.clone()) {
            continue;
        }
        let at = out.components.len();
        out.components.push(ICalendarComponent {
            component_type: ICalendarComponentType::VTimezone,
            entries: vec![ICalendarEntry { name: ICalendarProperty::Tzid, params: Vec::new(), values: vec![ICalendarValue::Text(tzid)] }],
            component_ids: Vec::new(),
        });
        let mut parts = Vec::new();
        for part in zone.component_ids.iter().filter_map(|i| read.components.get(*i as usize)) {
            if matches!(part.component_type, ICalendarComponentType::Standard | ICalendarComponentType::Daylight) {
                parts.push(out.components.len() as u32);
                let entries = part.entries.iter().filter_map(|e| kept_entry(e, &ZONE_KEPT)).collect();
                out.components.push(ICalendarComponent { component_type: part.component_type.clone(), entries, component_ids: Vec::new() });
            }
        }
        out.components[at].component_ids = parts;
        out.components[0].component_ids.push(at as u32);
        zone_bytes += out.components[at..].iter().map(|c| c.entries.iter().map(|e| e.size()).sum::<usize>()).sum::<usize>();
        if zone_bytes > MOST_ZONE_BYTES {
            return nonsense("time zones larger than an agenda needs");
        }
    }
    let count = events.len();
    for event in events {
        let at = out.components.len() as u32;
        out.components[0].component_ids.push(at);
        out.components.push(event);
    }
    Ok((out.to_string(), count, people))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::tz::TimeZone;

    fn calendar(events: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//t//EN\r\n{events}END:VCALENDAR\r\n")
    }

    fn event(uid: &str, start: &str, extra: &str) -> String {
        format!("BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:{start}\r\nDTSTART:{start}\r\nDTEND:{start}\r\nSUMMARY:Lesson\r\n{extra}END:VEVENT\r\n")
    }

    fn one(calendar: &str) -> String {
        serde_json::json!({ "agendas": [{ "id": "a", "name": "A", "calendar": calendar }] }).to_string()
    }

    #[test]
    fn replies_read_or_are_nonsense() {
        assert_eq!(sign_in_reply(r#"{"signed_in": true}"#), Ok(SignInReply::SignedIn));
        assert_eq!(sign_in_reply(r#"{"cancelled": true}"#), Ok(SignInReply::Cancelled));
        assert_eq!(sign_in_reply(r#"{"choose": [{"id": "a", "name": "A"}]}"#), Ok(SignInReply::Choose(vec![("a".into(), "A".into())])));
        assert!(matches!(sign_in_reply(r#"{"problem": {"kind": "sign-in", "detail": "x"}}"#), Ok(SignInReply::Problem(Problem { kind: ProblemKind::SignIn, .. }))));
        for wrong in ["", "[]", "{}", r#"{"choose": []}"#, r#"{"choose": [{"id": "a"}]}"#, r#"{"choose": [{"id": "a", "name": "A"}, {"id": "a", "name": "B"}]}"#, r#"{"problem": {"kind": "fire"}}"#] {
            assert!(sign_in_reply(wrong).is_err(), "{wrong}");
        }
        let good = serde_json::json!({ "agendas": [{ "id": "p-1", "name": "Timetable: Alex", "calendar": calendar(&event("L1", "20261119T080000Z", "")), "unread": [{ "from": "2026-11-19T23:00:00Z", "until": "2026-11-20T23:00:00Z" }] }], "problem": null });
        let read = refresh_reply(&good.to_string()).unwrap();
        assert_eq!(read.agendas[0].unread, vec![(1_795_129_200, 1_795_215_600)]);
        assert_eq!(read.agendas[0].events, 1);
        for (field, value) in [("id", serde_json::json!("P 1")), ("id", serde_json::json!("")), ("name", serde_json::json!("")), ("calendar", serde_json::json!("BEGIN:VEVENT")), ("unread", serde_json::json!([{ "from": "2026-11-20T00:00:00Z", "until": "2026-11-19T00:00:00Z" }]))] {
            let mut wrong = good.clone();
            wrong["agendas"][0][field] = value.clone();
            assert!(refresh_reply(&wrong.to_string()).is_err(), "{field}: {value}");
        }
        assert_eq!(read.agendas[0].read, None, "no period said: nothing is removed");
        assert!(!read.agendas[0].busy, "no busy said: the suggestion reads false");
        // The extension's busy suggestion: true when it says so, false otherwise.
        let mut suggests = good.clone();
        suggests["agendas"][0]["busy"] = serde_json::json!(true);
        assert!(refresh_reply(&suggests.to_string()).unwrap().agendas[0].busy, "a busy agenda parses");
        suggests["agendas"][0]["busy"] = serde_json::json!("yes");
        assert!(!refresh_reply(&suggests.to_string()).unwrap().agendas[0].busy, "anything but true reads false");
        // The period read, bounded; a name without the marks that turn a line around.
        let mut said = good.clone();
        said["agendas"][0]["period"] = serde_json::json!({ "from": "2026-11-12T00:00:00Z", "until": "2026-12-17T00:00:00Z" });
        said["agendas"][0]["name"] = serde_json::json!("Timetable: \u{202E}xelA");
        let read = refresh_reply(&said.to_string()).unwrap();
        assert_eq!(read.agendas[0].read, Some((1_794_441_600, 1_797_465_600)));
        assert_eq!(read.agendas[0].name, "Timetable: xelA");
        for period in [serde_json::json!({ "from": "2026-12-17T00:00:00Z", "until": "2026-11-12T00:00:00Z" }), serde_json::json!({ "from": "2026-01-01T00:00:00Z", "until": "2027-06-01T00:00:00Z" }), serde_json::json!({ "from": "soon" })] {
            let mut wrong = good.clone();
            wrong["agendas"][0]["period"] = period.clone();
            assert!(refresh_reply(&wrong.to_string()).is_err(), "{period}");
        }
        // A calendar cut short is no answer, though the parser would take it.
        let mut cut = good.clone();
        cut["agendas"][0]["calendar"] = serde_json::json!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:L1\r\nDTSTART:20261119T080000Z\r\nEND:VEVENT\r\n");
        assert!(refresh_reply(&cut.to_string()).is_err(), "no end of the calendar");
        let twice = serde_json::json!({ "agendas": [good["agendas"][0].clone(), good["agendas"][0].clone()] });
        assert!(refresh_reply(&twice.to_string()).is_err());
        assert_eq!(refresh_reply(r#"{"agendas": [], "problem": {"kind": "unreachable", "detail": "down"}}"#).unwrap().problem.map(|p| p.kind), Some(ProblemKind::Unreachable));
    }

    #[test]
    fn an_agenda_is_written_again_from_what_was_parsed() {
        let alarm = "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nATTENDEE;CN=\"A: B\":mailto:a@example.org\r\nORGANIZER:mailto:\r\n b@example.org\r\nURL:https://elsewhere.example.org/\r\nRRULE:FREQ=DAILY\r\nCLASS:PRIVATE\r\n";
        let text = calendar(&format!("{}{}", event("L1", "20261119T080000Z", "STATUS:CANCELLED\r\nLOCATION;ALTREP=\"https://elsewhere.example.org/\":Room 2\r\n"), event("L2", "20261120T080000Z", alarm)));
        let (kept, events) = clean(&text).unwrap();
        assert_eq!(events, 2);
        let read = agenda::parse(&kept).unwrap();
        assert_eq!(read.components.iter().filter(|c| c.component_type == ICalendarComponentType::VEvent).count(), 2);
        for gone in ["VALARM", "ATTENDEE", "b@example.org", "elsewhere.example.org", "RRULE", "CLASS", "ALTREP"] {
            assert!(!kept.contains(gone), "{gone} came through:\n{kept}");
        }
        assert!(kept.contains("STATUS:CANCELLED\r\n") && kept.contains("LOCATION:Room 2\r\n"), "{kept}");
        // A text without control characters or marks that turn a line around.
        let (kept, _) = clean(&calendar(&event("L1", "20261119T080000Z", "DESCRIPTION:a\\nb\u{202E}c\u{7}d\r\n"))).unwrap();
        assert!(kept.contains("DESCRIPTION:a\\nbcd\r\n"), "{kept}");
        // A task at the top, an override of a series: left out, not taken for events.
        let (kept, events) = clean(&calendar(&format!("BEGIN:VTODO\r\nUID:t\r\nEND:VTODO\r\n{}{}", event("L1", "20261119T080000Z", ""), event("L1", "20261120T080000Z", "RECURRENCE-ID:20261120T080000Z\r\n")))).unwrap();
        assert_eq!(events, 1);
        assert!(!kept.contains("VTODO") && !kept.contains("RECURRENCE-ID"), "{kept}");
        for wrong in [calendar("BEGIN:VEVENT\r\nDTSTART:20261119T080000Z\r\nEND:VEVENT\r\n"), calendar("BEGIN:VEVENT\r\nUID:x\r\nEND:VEVENT\r\n"), calendar(&format!("{}{}", event("L1", "20261119T080000Z", ""), event("L1", "20261121T080000Z", ""))), "not a calendar".to_string()] {
            assert!(clean(&wrong).is_err(), "{wrong}");
        }
    }

    /// The time zones an agenda's events name, once each, with their standard and daylight times alone.
    #[test]
    fn a_time_zone_named_is_written_once_and_alone() {
        let paris = "BEGIN:VTIMEZONE\r\nTZID:Europe/Paris\r\nX-SIOUL-REMIND:30\r\nBEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nRRULE:FREQ=YEARLY;BYMONTH=10;BYDAY=-1SU\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nTZNAME:CET\r\nATTENDEE:mailto:a@example.org\r\nEND:STANDARD\r\nBEGIN:DAYLIGHT\r\nDTSTART:19700329T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=-1SU\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nTZNAME:CEST\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n";
        let other = "BEGIN:VTIMEZONE\r\nTZID:Other/Zone\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0000\r\nTZOFFSETTO:+0000\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n";
        let events: String = (0..50).map(|i| format!("BEGIN:VEVENT\r\nUID:L{i}\r\nDTSTART;TZID=Europe/Paris:20261119T090000\r\nDTEND;TZID=Europe/Paris:20261119T100000\r\nEND:VEVENT\r\n")).collect();
        let (kept, events) = clean(&calendar(&format!("{paris}{other}{paris}{events}"))).unwrap();
        assert_eq!(events, 50);
        assert_eq!(kept.matches("BEGIN:VTIMEZONE").count(), 1, "once, whatever the number of events:\n{kept}");
        assert!(!kept.contains("Other/Zone") && !kept.contains("X-SIOUL") && !kept.contains("ATTENDEE"), "{kept}");
        assert!(kept.contains("TZOFFSETTO:+0200") && kept.contains("TZNAME:CET"), "{kept}");
        assert_eq!(agenda::first_times(&kept, &TimeZone::UTC), Some((1_795_075_200, 1_795_078_800)), "read in its zone, as written:\n{kept}");
        // A zone of more than an agenda needs: refused.
        let filler: String = (0..2000).map(|i| format!("TZNAME:{i}-{}\r\n", "z".repeat(40))).collect();
        let big = format!("BEGIN:VTIMEZONE\r\nTZID:Big\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0000\r\nTZOFFSETTO:+0000\r\n{filler}END:STANDARD\r\nEND:VTIMEZONE\r\n");
        assert!(clean(&calendar(&format!("{big}BEGIN:VEVENT\r\nUID:x\r\nDTSTART;TZID=Big:20261119T090000\r\nEND:VEVENT\r\n"))).is_err());
    }

    /// X3, X4 (the review's scratch test, through `clean`): what the
    /// allow-list leaves out does not come back another way. Each line passed
    /// the line filter before, and calcard, which reads the file everywhere
    /// else in Sioul, took it for what the filter meant to drop: it unfolds a
    /// name written on two lines, skips a blank before the colon and quotes
    /// around a name, and takes `\X` for `X` (calcard-0.3.14,
    /// src/common/tokenizer.rs, `token`).
    #[test]
    fn what_the_filter_drops_does_not_come_back_another_way() {
        use calcard::icalendar::ICalendarProperty as P;
        let read = |extra: &str| agenda::parse(&clean(&calendar(&event("L1", "20261119T080000Z", extra))).unwrap().0).unwrap();
        let guests = [
            ("a name folded on two lines", "ATT\r\n ENDEE:mailto:a@example.org\r\n"),
            ("a blank before the colon", "ATTENDEE :mailto:a@example.org\r\n"),
            ("quotes around the name", "\"ATTENDEE\":mailto:a@example.org\r\n"),
            ("a backslash inside the name", "ATT\\ENDEE:mailto:a@example.org\r\n"),
        ];
        for (what, extra) in guests {
            assert!(read(extra).components.iter().all(|c| c.property(&P::Attendee).is_none()), "a guest came through: {what}");
        }
        // ("ORG\ANIZER", not "ORGA\NIZER": calcard takes `\N` for a new line.)
        for (what, organizer) in [("folded", "ORGAN\r\n IZER:mailto:o@example.org\r\n"), ("a backslash", "ORG\\ANIZER:mailto:o@example.org\r\n")] {
            assert!(read(organizer).components.iter().all(|c| c.property(&P::Organizer).is_none()), "an organizer came through: {what}");
        }
        let alarms = [
            ("BEGIN and END folded", "BEG\r\n IN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEN\r\n D:VALARM\r\n"),
            ("a backslash inside VALARM", "BEGIN:VAL\\ARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VAL\\ARM\r\n"),
        ];
        for (what, extra) in alarms {
            assert!(read(extra).components.iter().all(|c| c.component_type != ICalendarComponentType::VAlarm), "an alarm came through: {what}");
        }
        // With no trick at all: a whole event, its guest and its alarm, inside a time zone.
        let zone = "BEGIN:VTIMEZONE\r\nTZID:X\r\nBEGIN:VEVENT\r\nUID:hidden\r\nDTSTART:20261119T030000Z\r\nATTENDEE:mailto:a@example.org\r\nORGANIZER:mailto:o@example.org\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VTIMEZONE\r\n";
        let named = "BEGIN:VEVENT\r\nUID:L1\r\nDTSTART;TZID=X:20261119T080000\r\nEND:VEVENT\r\n";
        let read_zone = agenda::parse(&clean(&calendar(&format!("{zone}{named}"))).unwrap().0).unwrap();
        assert_eq!(read_zone.components.iter().filter(|c| c.component_type == ICalendarComponentType::VEvent).count(), 1, "an event came through inside a time zone");
        assert!(read_zone.components.iter().all(|c| c.component_type != ICalendarComponentType::VAlarm && c.property(&P::Attendee).is_none()));
        // A task inside an event (only the calendar's top level was checked).
        let task = read("BEGIN:VTODO\r\nUID:t\r\nSUMMARY:A task\r\nEND:VTODO\r\n");
        assert!(task.components.iter().all(|c| c.component_type != ICalendarComponentType::VTodo), "a task came through inside an event");
        // X4: Sioul's own properties are the person's, never an extension's.
        for own in ["X-SIOUL-REMIND:30", "X-SIOUL-BEFORE:PT30M", "X-SIOUL-AFTER:PT30M", "X-SIOUL-COST:9;9;9;9", "X-SIOUL-GAIN:9", "X-SIOUL-AREA:work", "X-SIOUL-LINK;LINKREL=related;VALUE=URI:sioul:note/admin/form.md", "X-SIOUL-BILLABLE:1", "X-\r\n SIOUL-REMIND:30"] {
            let (kept, _) = clean(&calendar(&event("L1", "20261119T080000Z", &format!("{own}\r\n")))).unwrap();
            assert!(!kept.to_ascii_uppercase().contains("X-SIOUL-") && !kept.contains("SIOUL-REMIND"), "{own} came through");
        }
    }

    /// X2 (the review's scratch test, through the reply): a calendar's head is
    /// never copied into each event here; what is kept stays near what was handed.
    #[test]
    fn a_time_zone_is_not_copied_into_every_event_without_a_limit() {
        // 64 KiB of time zone, 500 events: 32 MiB of files before, from a calendar of about 100 KiB.
        // (The real case: 6.8 MiB and 20,000 events, about 136 GB, from a reply of 8 MiB.)
        let filler: String = (0..800).map(|i| format!("X-FILL-{i}:{}\r\n", "z".repeat(64))).collect();
        let zone = format!("BEGIN:VTIMEZONE\r\nTZID:X\r\n{filler}END:VTIMEZONE\r\n");
        let events: String = (0..500).map(|i| event(&format!("L{i}"), "20261119T080000Z", "")).collect();
        let text = calendar(&format!("{zone}{events}"));
        match refresh_reply(&one(&text)) {
            // Refusing such a calendar is one right answer.
            Err(_) => {}
            // Keeping it is another, as long as what is kept stays near what was handed.
            Ok(read) => {
                let kept: usize = read.agendas.iter().map(|a| a.calendar.len()).sum();
                assert!(kept <= 4 * text.len(), "{} bytes handed, {kept} kept", text.len());
            }
        }
    }

    #[test]
    fn a_reply_names_a_bounded_number_of_agendas() {
        // No cap before: a reply of 8 MiB could name some 50,000 agendas, each a calendar folder
        // that then travels to every device.
        let one = |i: usize| serde_json::json!({ "id": format!("a-{i}"), "name": "A", "calendar": calendar(&event("L1", "20261119T080000Z", "")) });
        let reply = serde_json::json!({ "agendas": (0..1000).map(one).collect::<Vec<_>>() });
        assert!(refresh_reply(&reply.to_string()).is_err(), "a thousand agendas in one reply");
        let reply = serde_json::json!({ "agendas": (0..MOST_AGENDAS).map(one).collect::<Vec<_>>() });
        assert_eq!(refresh_reply(&reply.to_string()).unwrap().agendas.len(), MOST_AGENDAS);
    }

    /// The person an event is with (`PERSON_LINE`): tied when a set of the
    /// same reply holds them, with their name as the set gives it; the line
    /// itself never kept; a person no set of the reply holds ties nothing; a
    /// line that is not one, or two on one event, is nonsense.
    #[test]
    fn an_event_names_the_person_it_is_with() {
        let tied = event("B1", "20261119T080000Z", "X-SIOUL-PERSON;X-SIOUL-SET=clients:client-41\r\n");
        let other_set = event("B2", "20261119T090000Z", "X-SIOUL-PERSON;X-SIOUL-SET=staff:client-41\r\n");
        let unknown = event("B3", "20261119T100000Z", "X-SIOUL-PERSON;X-SIOUL-SET=clients:client-99\r\n");
        let escaped = event("B4", "20261119T110000Z", "x-sioul-person;x-sioul-set=clients:client\\,\\;42\r\n");
        let alone = event("B5", "20261119T120000Z", "");
        let people = serde_json::json!([{ "id": "client-41", "name": "Marie Exemple" }, { "id": "client,;42", "name": "Jean Exemple" }]);
        let reply = |events: &str, sets: bool| {
            let mut reply = serde_json::json!({ "agendas": [{ "id": "salon", "name": "Salon", "calendar": calendar(events) }] });
            if sets {
                reply["contacts"] = serde_json::json!([{ "id": "clients", "name": "Clients", "people": people }]);
            }
            refresh_reply(&reply.to_string())
        };
        let read = reply(&format!("{tied}{other_set}{unknown}{escaped}{alone}"), true).unwrap();
        let agenda = &read.agendas[0];
        assert_eq!(agenda.ties.get("B1"), Some(&Tied { set: "clients".into(), person: "client-41".into(), name: "Marie Exemple".into() }));
        assert_eq!(agenda.ties.get("B4").map(|t| (t.person.as_str(), t.name.as_str())), Some(("client,;42", "Jean Exemple")), "an id escaped as a text, names in any case");
        assert_eq!(agenda.ties.len(), 2, "another set's, a person the set does not hold, an event naming nobody: none");
        assert_eq!(agenda.events, 5);
        assert!(!agenda.calendar.to_ascii_uppercase().contains("X-SIOUL") && !agenda.calendar.contains("client-41"), "the line is never kept:\n{}", agenda.calendar);
        // The same events without any set of contacts: nobody is tied.
        assert!(reply(&format!("{tied}{escaped}"), false).unwrap().agendas[0].ties.is_empty());
        for (what, extra) in [
            ("two people", "X-SIOUL-PERSON;X-SIOUL-SET=clients:a\r\nX-SIOUL-PERSON;X-SIOUL-SET=clients:b\r\n"),
            ("no set", "X-SIOUL-PERSON:client-41\r\n"),
            ("a set's id that is not one", "X-SIOUL-PERSON;X-SIOUL-SET=Clients:client-41\r\n"),
            ("no id", "X-SIOUL-PERSON;X-SIOUL-SET=clients:\u{202E}\r\n"),
            ("an id too long", &format!("X-SIOUL-PERSON;X-SIOUL-SET=clients:{}\r\n", "x".repeat(MOST_TEXT + 1))),
            ("two values", "X-SIOUL-PERSON;X-SIOUL-SET=clients:a;b\r\n"),
        ] {
            assert!(reply(&event("B1", "20261119T080000Z", extra), true).is_err(), "{what}");
        }
    }

    /// An event's own categories (a salon's services) are kept, counted and
    /// bounded: `MOST_CATEGORIES` at most, each `MOST_TEXT` characters at most.
    #[test]
    fn an_event_s_own_categories_are_kept_within_bounds() {
        let read = |extra: &str| clean(&calendar(&event("B1", "20261119T080000Z", extra)));
        let (kept, _) = read("CATEGORIES:Coupe,Couleur\\, mèches\r\n").unwrap();
        let line = crate::lines::unfold(&kept).into_iter().find(|l| crate::lines::name(l) == "CATEGORIES").unwrap();
        assert_eq!(crate::contacts::categories_of(&[line.clone()]), vec!["Coupe".to_string(), "Couleur, mèches".to_string()], "{line}");
        let names = |n: usize| (0..n).map(|i| format!("Service {i}")).collect::<Vec<_>>().join(",");
        assert!(read(&format!("CATEGORIES:{}\r\n", names(MOST_CATEGORIES))).is_ok());
        assert!(read(&format!("CATEGORIES:{}\r\nCATEGORIES:One more\r\n", names(MOST_CATEGORIES))).is_err(), "counted over every line");
        assert!(read(&format!("CATEGORIES:{}\r\n", "c".repeat(MOST_TEXT))).is_ok());
        assert!(read(&format!("CATEGORIES:{}\r\n", "c".repeat(MOST_TEXT + 1))).is_err());
    }

    /// A set of contacts as an extension hands it back.
    fn contacts(people: serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "contacts": [{ "id": "clients", "name": "Clients of the salon", "people": people }] })
    }

    /// A set of contacts read: every field, each text cleaned (no control
    /// character nor mark that turns a line around, one line but the note),
    /// what was not given empty, an empty number passed over.
    #[test]
    fn contacts_are_read_and_cleaned() {
        let reply = contacts(serde_json::json!([
            { "id": "c-1", "name": "Marie \u{202E}Exemple", "given": "Marie", "family": "Exemple", "phones": ["+33 1 23 45 67 89", "", "01\n23"], "emails": ["marie@example.org"], "org": "Exemple\u{7} SARL", "note": "Likes tea.\r\nSecond line\u{200F}." },
            { "id": "c-2", "name": "Jean Exemple", "phones": null, "given": null }
        ]));
        let read = refresh_reply(&reply.to_string()).unwrap();
        assert!(read.agendas.is_empty());
        assert_eq!(read.contacts.len(), 1);
        let set = &read.contacts[0];
        assert_eq!((set.id.as_str(), set.name.as_str(), set.people.len()), ("clients", "Clients of the salon", 2));
        assert_eq!(
            set.people[0],
            Person {
                id: "c-1".into(),
                name: "Marie Exemple".into(),
                given: "Marie".into(),
                family: "Exemple".into(),
                phones: vec!["+33 1 23 45 67 89".into(), "0123".into()],
                emails: vec!["marie@example.org".into()],
                org: "Exemple SARL".into(),
                note: "Likes tea.\nSecond line.".into(),
                profiles: Vec::new(),
            }
        );
        assert_eq!(set.people[1], Person { id: "c-2".into(), name: "Jean Exemple".into(), ..Person::default() });
        // No contacts at all, or an empty list: none.
        assert!(refresh_reply(r#"{"agendas": []}"#).unwrap().contacts.is_empty());
        assert!(refresh_reply(r#"{"contacts": []}"#).unwrap().contacts.is_empty());
        // A set with no people yet is a set.
        assert_eq!(refresh_reply(r#"{"contacts": [{"id": "s", "name": "S"}]}"#).unwrap().contacts[0].people.len(), 0);
    }

    /// Each bound of the contacts, counted before anything is written: past
    /// one, the whole reply is refused; at it, taken.
    #[test]
    fn contacts_past_a_bound_refuse_the_reply() {
        let person = |changes: serde_json::Value| {
            let mut one = serde_json::json!({ "id": "c-1", "name": "Marie Exemple" });
            for (key, value) in changes.as_object().unwrap() {
                one[key] = value.clone();
            }
            one
        };
        let taken = |people: serde_json::Value| refresh_reply(&contacts(people).to_string());
        let long = "x".repeat(MOST_TEXT);
        let at_bounds = person(serde_json::json!({ "name": long, "given": long, "family": long, "org": long, "note": "n".repeat(MOST_NOTE), "phones": vec![long.clone(); MOST_VALUES], "emails": vec![long.clone(); MOST_VALUES] }));
        assert!(taken(serde_json::json!([at_bounds])).is_ok(), "every bound reached, none passed");
        for (what, changes) in [
            ("a name too long", serde_json::json!({ "name": "x".repeat(MOST_TEXT + 1) })),
            ("a given name too long", serde_json::json!({ "given": "x".repeat(MOST_TEXT + 1) })),
            ("a family name too long", serde_json::json!({ "family": "x".repeat(MOST_TEXT + 1) })),
            ("an organisation too long", serde_json::json!({ "org": "x".repeat(MOST_TEXT + 1) })),
            ("an id too long", serde_json::json!({ "id": "x".repeat(MOST_TEXT + 1) })),
            ("a note too long", serde_json::json!({ "note": "n".repeat(MOST_NOTE + 1) })),
            ("a number too long", serde_json::json!({ "phones": ["1".repeat(MOST_TEXT + 1)] })),
            ("too many numbers", serde_json::json!({ "phones": vec!["0123456789"; MOST_VALUES + 1] })),
            ("too many addresses", serde_json::json!({ "emails": vec!["a@example.org"; MOST_VALUES + 1] })),
            ("numbers that are not a list", serde_json::json!({ "phones": "0123456789" })),
            ("a number that is not a text", serde_json::json!({ "phones": [123] })),
            ("a name that is not a text", serde_json::json!({ "name": 7 })),
            ("no name", serde_json::json!({ "name": "\u{202E} " })),
            ("no id", serde_json::json!({ "id": "" })),
        ] {
            assert!(taken(serde_json::json!([person(changes)])).is_err(), "{what}");
        }
        assert!(taken(serde_json::json!([person(serde_json::json!({})), person(serde_json::json!({ "name": "Other" }))])).is_err(), "a person handed twice");
        assert!(taken(serde_json::json!(["a person"])).is_err(), "a person that is not one");
        let many: Vec<serde_json::Value> = (0..=MOST_PEOPLE).map(|i| serde_json::json!({ "id": format!("c{i}"), "name": "A" })).collect();
        assert!(taken(serde_json::json!(many)).is_err(), "more people than a set holds");
        let enough: Vec<serde_json::Value> = (0..MOST_PEOPLE).map(|i| serde_json::json!({ "id": format!("c{i}"), "name": "A" })).collect();
        assert_eq!(taken(serde_json::json!(enough)).unwrap().contacts[0].people.len(), MOST_PEOPLE);
        // The sets themselves: counted, their ids as an agenda's, once each, named.
        let set = |id: &str| serde_json::json!({ "id": id, "name": "Clients", "people": [] });
        let sets = |all: Vec<serde_json::Value>| refresh_reply(&serde_json::json!({ "contacts": all }).to_string());
        assert_eq!(sets((0..MOST_SETS).map(|i| set(&format!("s{i}"))).collect()).unwrap().contacts.len(), MOST_SETS);
        assert!(sets((0..=MOST_SETS).map(|i| set(&format!("s{i}"))).collect()).is_err(), "more sets than a reply holds");
        for id in ["", "Clients", "a b", "-a", "a/b", &"a".repeat(49)] {
            assert!(sets(vec![set(id)]).is_err(), "{id}");
        }
        assert!(sets(vec![set("s"), set("s")]).is_err(), "a set handed twice");
        assert!(sets(vec![serde_json::json!({ "id": "s", "people": [] })]).is_err(), "a set without a name");
        assert!(refresh_reply(r#"{"contacts": {"id": "s"}}"#).is_err(), "contacts that are not a list");
    }

    /// An extension whose manifest does not bring contacts and hands some
    /// back is answered as nonsense, as one handing agendas it does not bring.
    #[test]
    fn contacts_from_an_extension_that_does_not_bring_them_are_nonsense() {
        let reply = refresh_reply(&contacts(serde_json::json!([{ "id": "c-1", "name": "Marie Exemple" }])).to_string()).unwrap();
        let brings = |kinds: &[&str]| kinds.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert!(check_brought(&reply, &brings(&["contacts"])).is_ok());
        assert!(check_brought(&reply, &brings(&["agenda", "contacts"])).is_ok());
        assert!(check_brought(&reply, &brings(&["agenda"])).is_err(), "contacts it does not bring");
        let agendas = refresh_reply(&one(&calendar(&event("L1", "20261119T080000Z", "")))).unwrap();
        assert!(check_brought(&agendas, &brings(&["agenda"])).is_ok());
        assert!(check_brought(&agendas, &brings(&["contacts"])).is_err(), "agendas it does not bring");
        // Nothing handed back: nothing to refuse.
        assert!(check_brought(&RefreshReply::default(), &brings(&["agenda"])).is_ok());
        assert!(check_brought(&refresh_reply(r#"{"contacts": []}"#).unwrap(), &brings(&["agenda"])).is_ok());
    }

    /// Bytes and lines are counted on the text before it is parsed; events once parsed, before anything is built.
    #[test]
    fn an_agenda_is_bounded_before_anything_is_built() {
        let long = calendar(&event("L1", "20261119T080000Z", &format!("DESCRIPTION:{}\r\n", "d".repeat(MOST_BYTES))));
        assert!(refresh_reply(&one(&long)).is_err(), "more bytes than an agenda holds");
        let lines = calendar(&event("L1", "20261119T080000Z", &"X-A:1\r\n".repeat(MOST_LINES)));
        assert!(refresh_reply(&one(&lines)).is_err(), "more lines than an agenda holds");
        let many: String = (0..=MOST_EVENTS).map(|i| format!("BEGIN:VEVENT\r\nUID:{i}\r\nDTSTART:20261119T080000Z\r\nEND:VEVENT\r\n")).collect();
        assert!(refresh_reply(&one(&calendar(&many))).is_err(), "more events than an agenda holds");
    }

    /// A set of tasks as an extension hands it back (invented data).
    fn tasks(items: serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "tasks": [{ "id": "assigned", "name": "Assigned to you", "whole": true, "items": items }] })
    }

    fn item(more: serde_json::Value) -> serde_json::Value {
        let mut item = serde_json::json!({ "id": "octo--org/project#12", "title": "Crash when exporting", "state": "open", "address": "https://github.com/octo--org/project/issues/12" });
        for (key, value) in more.as_object().unwrap() {
            item[key] = value.clone();
        }
        item
    }

    /// Every key of an item read and cleaned; lenient words lenient; absent keys none.
    #[test]
    fn tasks_are_read_and_cleaned() {
        let full = item(serde_json::json!({
            "title": "Crash\u{202E} when\nexporting",
            "text": "Line one\nline two\u{0007}",
            "also": ["https://github.com/octo--org/project/pull/12", "https://github.com/octo--org/project/pull/12"],
            "closed": null, "start": "2026-11-20", "due": "2026-11-25T10:00:00Z", "updated": "2026-11-20T10:00:00Z",
            "labels": ["bug", "", "bug", "export"], "assigned": ["octo--dev"], "context": "octo--org/project", "why": "assigned", "area": "work"
        }));
        let reply = refresh_reply(&tasks(serde_json::json!([full])).to_string()).unwrap();
        let set = &reply.tasks[0];
        assert_eq!((set.id.as_str(), set.name.as_str(), set.whole), ("assigned", "Assigned to you", true));
        let one = &set.items[0];
        assert_eq!(one.title, "Crash whenexporting", "one line, no mark that turns it around");
        assert_eq!(one.text, "Line one\nline two", "new lines kept in the text alone");
        assert_eq!(one.also, vec!["https://github.com/octo--org/project/pull/12".to_string()], "said twice: once");
        assert_eq!(one.start, Some(When::Day(jiff::civil::date(2026, 11, 20))));
        assert_eq!(one.due, Some(When::At("2026-11-25T10:00:00Z".parse::<Timestamp>().unwrap().as_second())));
        assert_eq!(one.labels, vec!["bug".to_string(), "export".to_string()]);
        assert_eq!((one.state, one.why.as_str(), one.area.as_str(), one.context.as_str()), (ItemState::Open, "assigned", "work", "octo--org/project"));
        // A word of a later interface: `other`; an area unknown: none; nothing but the required keys: fine.
        let later = refresh_reply(&tasks(serde_json::json!([item(serde_json::json!({ "why": "subscribed", "area": "chores" }))])).to_string()).unwrap();
        assert_eq!((later.tasks[0].items[0].why.as_str(), later.tasks[0].items[0].area.as_str()), ("other", ""));
        let bare = refresh_reply(&serde_json::json!({ "tasks": [{ "id": "mentioned", "name": "Mentioning you", "items": [{ "id": "1", "title": "T", "state": "dropped" }] }] }).to_string()).unwrap();
        assert!(!bare.tasks[0].whole, "absent: absence proves nothing");
        assert_eq!((bare.tasks[0].items[0].address.as_str(), bare.tasks[0].items[0].state), ("", ItemState::Dropped));
        // The same id in two sets is the same item: allowed, the door writes it once.
        let two = serde_json::json!({ "tasks": [{ "id": "assigned", "name": "A", "items": [item(serde_json::json!({}))] }, { "id": "mentioned", "name": "M", "items": [item(serde_json::json!({}))] }] });
        assert_eq!(refresh_reply(&two.to_string()).unwrap().tasks.len(), 2);
    }

    /// Each key of the wrong kind, each bound passed, each address that is not one: nonsense.
    #[test]
    fn tasks_past_a_bound_refuse_the_reply() {
        let refused = |reply: serde_json::Value, why: &str| assert!(refresh_reply(&reply.to_string()).is_err(), "{why}");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "state": "closed" }))])), "a state of no known word");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "state": null }))])), "no state");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "title": "" }))])), "no title");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "id": 12 }))])), "an id that is no text");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "address": "http://github.com/octo--org/project/issues/12" }))])), "not https");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "address": "https://user@github.com/x" }))])), "a user name");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "address": "javascript:alert(1)" }))])), "another scheme");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "also": ["https://a.example/1", "https://a.example/2", "https://a.example/3", "https://a.example/4", "https://a.example/5"] }))])), "five other addresses");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "also": ["ftp://a.example/1"] }))])), "another address not https");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "title": "x".repeat(MOST_TEXT + 1) }))])), "a title too long");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "text": "x".repeat(MOST_ITEM_TEXT + 1) }))])), "a text too long");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "labels": vec!["l"; MOST_LABELS + 1] }))])), "too many labels");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "assigned": vec!["p"; MOST_ASSIGNED + 1] }))])), "too many people");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "labels": "bug" }))])), "labels that are no list");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "due": "tomorrow" }))])), "a due day that does not read");
        refused(tasks(serde_json::json!([item(serde_json::json!({ "closed": 1795035845 }))])), "an instant that is a number");
        refused(tasks(serde_json::json!([item(serde_json::json!({})), item(serde_json::json!({}))])), "an item twice in a set");
        refused(serde_json::json!({ "tasks": [{ "id": "assigned", "name": "A", "whole": "yes" }] }), "whole that is no boolean");
        refused(serde_json::json!({ "tasks": [{ "id": "Assigned", "name": "A" }] }), "a set's id that is not one");
        refused(serde_json::json!({ "tasks": [{ "id": "a", "name": "A" }, { "id": "a", "name": "B" }] }), "a set twice");
        refused(serde_json::json!({ "tasks": (0..=MOST_TASK_SETS).map(|i| serde_json::json!({ "id": format!("s{i}"), "name": "S" })).collect::<Vec<_>>() }), "too many sets");
        let many: Vec<serde_json::Value> = (0..=MOST_ITEMS).map(|i| serde_json::json!({ "id": i.to_string(), "title": "T", "state": "open" })).collect();
        refused(tasks(serde_json::json!(many)), "too many items");
    }

    /// Tasks from an extension whose list does not say it brings them: nonsense.
    #[test]
    fn tasks_from_an_extension_that_does_not_bring_them_are_nonsense() {
        let reply = refresh_reply(&tasks(serde_json::json!([item(serde_json::json!({}))])).to_string()).unwrap();
        let brings = |kinds: &[&str]| kinds.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert!(check_brought(&reply, &brings(&["tasks"])).is_ok());
        assert!(check_brought(&reply, &brings(&["agenda", "contacts", "tasks"])).is_ok());
        assert!(check_brought(&reply, &brings(&["agenda", "contacts"])).is_err());
    }

    /// A memo: kept as it is written, absent or null keeps the one kept, ""
    /// forgets it; heavier than 64 KiB as the next call carries it (escaped,
    /// with its quotes), or not a text: nonsense.
    #[test]
    fn a_memo_is_read_and_bounded() {
        assert_eq!(refresh_reply("{}").unwrap().memo, None);
        assert_eq!(refresh_reply(r#"{"memo": null}"#).unwrap().memo, None);
        assert_eq!(refresh_reply(r#"{"memo": ""}"#).unwrap().memo, Some(String::new()));
        let kept = serde_json::json!({ "memo": "{\"etag\": \"W/\\\"1\\\"\"}\nline" }).to_string();
        assert_eq!(refresh_reply(&kept).unwrap().memo.as_deref(), Some("{\"etag\": \"W/\\\"1\\\"\"}\nline"), "as written, new lines and quotes kept");
        assert!(refresh_reply(&serde_json::json!({ "memo": "x".repeat(MOST_MEMO - 2) }).to_string()).is_ok(), "its bound, its quotes counted");
        assert!(refresh_reply(&serde_json::json!({ "memo": "x".repeat(MOST_MEMO - 1) }).to_string()).is_err());
        // Escaped as the call carries it: a quote weighs two, a control character six.
        assert_eq!(memo_weight("a\"b\u{1}"), 12);
        assert!(refresh_reply(&serde_json::json!({ "memo": "\"".repeat(MOST_MEMO / 2) }).to_string()).is_err(), "escaped, past its bound");
        assert!(refresh_reply(r#"{"memo": {"etag": 1}}"#).is_err());
    }

    /// A person's profiles: read, https alone, four at most; a set's let_go a boolean.
    #[test]
    fn profiles_and_let_go_are_read_and_bounded() {
        let one = |person: serde_json::Value, let_go: serde_json::Value| refresh_reply(&serde_json::json!({ "contacts": [{ "id": "people", "name": "People", "let_go": let_go, "people": [person] }] }).to_string());
        let read = one(serde_json::json!({ "id": "9990001", "name": "Octo Dev", "profiles": ["https://github.com/octo--dev", "https://github.com/octo--dev"] }), serde_json::json!(true)).unwrap();
        assert!(read.contacts[0].let_go);
        assert_eq!(read.contacts[0].people[0].profiles, vec!["https://github.com/octo--dev".to_string()]);
        assert!(!one(serde_json::json!({ "id": "1", "name": "A" }), serde_json::Value::Null).unwrap().contacts[0].let_go, "absent: false");
        assert!(one(serde_json::json!({ "id": "1", "name": "A", "profiles": ["http://github.com/a"] }), serde_json::Value::Null).is_err());
        assert!(one(serde_json::json!({ "id": "1", "name": "A", "profiles": ["https://a.example/1", "https://a.example/2", "https://a.example/3", "https://a.example/4", "https://a.example/5"] }), serde_json::Value::Null).is_err());
        assert!(one(serde_json::json!({ "id": "1", "name": "A" }), serde_json::json!("yes")).is_err());
    }

    /// An item or a person may name only its service's own sites: an address
    /// on another site refuses the whole reply, before anything is written.
    #[test]
    fn an_address_on_another_site_refuses_the_reply() {
        let hosts = vec!["api.github.com".to_string()];
        let read = |reply: serde_json::Value| refresh_reply(&reply.to_string()).unwrap();
        let fine = read(tasks(serde_json::json!([item(serde_json::json!({ "also": ["https://github.com/octo--org/project/pull/12"] }))])));
        assert!(check_sites(&fine, &hosts).is_ok(), "github.com belongs with api.github.com");
        let stranger = read(tasks(serde_json::json!([{ "id": "x", "title": "T", "state": "open", "address": "https://bank.example/pay" }])));
        assert!(check_sites(&stranger, &hosts).is_err(), "another site's address");
        let also = read(tasks(serde_json::json!([item(serde_json::json!({ "also": ["https://example.org/x"] }))])));
        assert!(check_sites(&also, &hosts).is_err(), "another site among the other addresses");
        let suffix = read(tasks(serde_json::json!([item(serde_json::json!({ "address": "https://someone.github.io/x" }))])));
        assert!(check_sites(&suffix, &["octo--x.github.io".to_string()]).is_err(), "a name under a public suffix is someone else's");
        let person = read(serde_json::json!({ "contacts": [{ "id": "people", "name": "P", "people": [{ "id": "1", "name": "A", "profiles": ["https://social.example/@a"] }] }] }));
        assert!(check_sites(&person, &hosts).is_err(), "a profile on another site");
        let port = read(tasks(serde_json::json!([item(serde_json::json!({ "address": "https://github.com:443/octo--org/project/issues/12" }))])));
        assert!(check_sites(&port, &hosts).is_ok());
        // A browser reads `\` as `/`: this would open evil.example, so it is no address at all.
        for bad in ["https://evil.example\\.github.com/x", "https://evil.example%2f.github.com/x", "https://user@github.com/x", "https://github.com:x/y", "https://github.com:/y"] {
            assert!(refresh_reply(&tasks(serde_json::json!([item(serde_json::json!({ "address": bad }))])).to_string()).is_err(), "{bad}");
            assert!(refresh_reply(&tasks(serde_json::json!([item(serde_json::json!({ "also": [bad] }))])).to_string()).is_err(), "{bad} among the other addresses");
        }
    }
}
