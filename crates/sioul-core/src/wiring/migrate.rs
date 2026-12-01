// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Older settings converted into rules of the list (docs/rules.md, "Older
//! settings into rules"; the design's phase 4 brought forward): what the
//! readers show (`readers`) becomes rules the engine runs, each doing exactly
//! what its setting did, and the rules an older Sioul saved are brought to
//! this one's shape. Nothing converts by itself: `plan` says what each
//! setting becomes and what stays where it is and why (`sioul rules migrate
//! --dry-run`, Settings ▸ Rules ▸ "See what changes"); `apply` does it as one
//! change of the list, which `undo` takes back whole.
//!
//! One converter per older format:
//! - **a project's route** ("tie it to this project"): a rule of the same
//!   conditions and action; the tie is the one the route writes, found when
//!   it is there, so that route and rule tie once;
//! - **a route's task** ("make a task from its model"): a rule naming the
//!   project's model, whose task keeps the route's identifier
//!   (`routetasks::uid`), so that the route on a device that still runs it
//!   and the rule here make one task;
//! - **a topic's sender rule**: "Always this topic" becomes "give it this
//!   topic"; "Never this topic" stays (an action of phase 4);
//! - **Mail's filters** stay, in their order, run at each fetch by the
//!   filters themselves: the engine cannot move mail yet (phase 4);
//! - **a budget's mail rule** stays: planning a movement comes in phase 3;
//! - **a rule an older Sioul saved**: the phase it needs written (`needs`),
//!   a call's ring followed by an action of the engine read as the call
//!   coming in.
//!
//! Each converted rule says where it came from (`Rule::origin`), and its id
//! is worked out from that place, so that two devices converting write one
//! rule, and a second conversion finds nothing left to do. The older
//! settings stay written: a Sioul before this one runs them as before (it
//! keeps a rule with `origin` as written, unknown, never run), and here the
//! rule and its setting write the same thing, once.

use crate::i18n::Translator;
use crate::wiring::readers::ReadRule;
use crate::wiring::store::{Rule, Rules};
use crate::wiring::words::{self, Names};
use serde::Serialize;

/// What one older setting becomes, or why it stays.
#[derive(Debug, Clone, Serialize)]
pub struct Change {
    /// "project-route", "route-task", "topic-sender", "mail-filter", "budget-mail-rule", "rule".
    pub kind: &'static str,
    /// Where it is (`Rule::origin`).
    pub origin: String,
    /// The setting, said as a rule.
    pub sentence: String,
    /// Why it stays where it is, in words; "" when it becomes a rule.
    pub why: String,
}

/// What a conversion would do.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Plan {
    /// The rules it adds.
    #[serde(skip)]
    pub rules: Vec<Rule>,
    /// Your rules it brings to this Sioul's shape.
    #[serde(skip)]
    pub updated: Vec<Rule>,
    /// What becomes a rule, said.
    pub becomes: Vec<Change>,
    /// What stays where it is, and why.
    pub stays: Vec<Change>,
}

impl Plan {
    /// How many older settings can become rules (what the list offers).
    pub fn count(&self) -> usize {
        self.rules.len() + self.updated.len()
    }
}

/// The id of the rule converted from a setting: the same on every device.
pub fn id_of(origin: &str) -> String {
    crate::holders::uuid_v5(&crate::holders::NAMESPACE, &format!("migrated\n{origin}"))
}

/// Where a read rule comes from, as `Rule::origin` says it: its id without "read:".
fn origin_of(read: &ReadRule) -> String {
    read.rule.id.strip_prefix("read:").unwrap_or(&read.rule.id).to_string()
}

/// What converting would do: each older setting the readers show (`read`),
/// either a rule (none converted already: a rule of the list says that
/// origin) or why it stays; each rule of yours an older Sioul saved, brought
/// to this one's shape.
pub fn plan(read: &[ReadRule], own: &Rules, names: &Names, tr: &Translator) -> Plan {
    let mut out = Plan::default();
    if own.read_only() {
        return out;
    }
    let converted: std::collections::BTreeSet<&str> = own.rules.iter().map(|r| r.origin.as_str()).filter(|o| !o.is_empty()).collect();
    for r in read {
        let origin = origin_of(r);
        if converted.contains(origin.as_str()) {
            continue;
        }
        let sentence = words::sentence(&r.rule, names, tr);
        let why = match (r.source.kind, r.rule.then.action.as_str()) {
            ("project-route" | "route-task", _) | ("topic-sender", "give-topic") => None,
            ("topic-sender", _) => Some("rules-stays-never-topic"),
            ("mail-filter", _) => Some("rules-stays-filter"),
            ("budget-mail-rule", _) => Some("rules-stays-mail-rule"),
            _ => Some("rules-stays-unknown"),
        };
        let change = Change { kind: r.source.kind, origin: origin.clone(), sentence, why: why.map(|w| tr.text(w, None)).unwrap_or_default() };
        match why {
            Some(_) => out.stays.push(change),
            None => {
                let rule = Rule { id: id_of(&origin), on: r.rule.on, origin, when: r.rule.when.clone(), then: r.rule.then.clone(), ..Rule::default() };
                // A setting that could not run as a rule here (a model gone, a value of the wrong shape) stays, said.
                if let Some(problem) = (Rule { on: true, ..rule.clone() }).problem() {
                    out.stays.push(Change { why: tr.text(problem, None), ..change });
                    continue;
                }
                out.becomes.push(change);
                out.rules.push(rule);
            }
        }
    }
    for rule in own.rules.iter().filter(|r| r.unknown.is_empty() && crate::wiring::declare::available(r.needs)) {
        let mut shaped = rule.clone();
        // A call's ring followed by something the engine does: what such a rule meant is a call coming in.
        if shaped.when.kind == "call" && shaped.when.event == "rings" && crate::wiring::declare::by_engine(&shaped.then.kind, &shaped.then.action) {
            shaped.when.event = "comes-in".into();
        }
        let needed = shaped.needed();
        if needed > 1 && shaped.needs < needed {
            shaped.needs = needed;
        }
        if shaped != *rule {
            out.becomes.push(Change { kind: "rule", origin: rule.id.clone(), sentence: words::sentence(&shaped, names, tr), why: String::new() });
            out.updated.push(shaped);
        }
    }
    out
}

/// What a conversion did, for its Undo: each rule as it wrote it, your rules
/// before and after, the ids it gave routes.
#[derive(Debug, Clone, Default)]
pub struct Applied {
    /// The rules it added, as written.
    pub added: Vec<Rule>,
    /// Your rules as they were before it changed them, and as it left them.
    pub before: Vec<Rule>,
    pub after: Vec<Rule>,
    /// The ids it gave routes written without one (`projects::give_route_ids`): (project, id).
    pub ids: Vec<(String, String)>,
}

impl Applied {
    pub fn count(&self) -> usize {
        self.added.len() + self.before.len()
    }
}

/// The conversion done in one change of the list (`Rules::change`), each
/// rule added acting from `now`; a rule another device added meanwhile
/// (the same id, the same origin) left as it is.
pub fn apply(rules: &mut Rules, plan: &Plan, now: i64) -> Result<Applied, String> {
    let mut applied = Applied::default();
    for rule in &plan.rules {
        if rules.get(&rule.id).is_some() {
            continue;
        }
        let id = rules.put(rule.clone(), now)?;
        applied.added.extend(rules.get(&id).cloned());
    }
    for rule in &plan.updated {
        let Some(was) = rules.get(&rule.id).cloned() else { continue };
        // Its stored `needs` raised by `put` itself, never lowered; a ring read as a call coming in.
        let mut changed = rule.clone();
        changed.kept = was.kept.clone();
        rules.put(changed, now)?;
        if let Some(now_there) = rules.get(&rule.id).filter(|r| **r != was) {
            applied.after.push(now_there.clone());
            applied.before.push(was);
        }
    }
    Ok(applied)
}

/// A rule as an Undo compares it: what it does and whether it is on.
fn same(a: &Rule, b: &Rule) -> bool {
    (a.on, &a.when, &a.then, &a.origin, a.needs) == (b.on, &b.when, &b.then, &b.origin, b.needs)
}

/// A conversion taken back whole, only while everything it wrote is as it
/// left it: the rules it added removed, yours put back as they were. A rule
/// changed since (here or on another device) refuses the whole Undo,
/// `undo-too-late`, and nothing changes.
pub fn undo(rules: &mut Rules, applied: &Applied) -> Result<(), String> {
    let untouched = applied.added.iter().all(|r| rules.get(&r.id).is_none_or(|now| same(now, r))) && applied.after.iter().all(|r| rules.get(&r.id).is_some_and(|now| same(now, r)));
    if !untouched {
        return Err("undo-too-late".to_string());
    }
    for rule in &applied.added {
        rules.remove(&rule.id);
    }
    for rule in &applied.before {
        if let Some(place) = rules.rules.iter_mut().find(|r| r.id == rule.id) {
            let kept = place.kept.clone();
            *place = Rule { kept, ..rule.clone() };
        }
    }
    Ok(())
}

/// What the readers show on this device: projects' routes (each marked
/// retired where a rule does its work), budgets' mail rules, Mail's
/// filters, topics' sender rules.
pub fn read_here(config: &crate::config::Config) -> Vec<ReadRule> {
    let projects = config.places().and_then(|places| crate::projects::ProjectStore::open(&places).ok());
    let ledger = config.records_root().and_then(|root| crate::budget::Ledger::load(&root).ok());
    let said = crate::topics::labels::Said::load();
    crate::wiring::readers::read_all(projects.as_ref(), ledger.as_ref(), &config.mail.filters, &said)
}

/// What converting would do on this device (the dry run).
pub fn plan_here(config: &crate::config::Config, tr: &Translator) -> Result<Plan, String> {
    let rules = Rules::load(&crate::wiring::store::path())?;
    let projects = config.places().and_then(|places| crate::projects::ProjectStore::open(&places).ok());
    let names = Names::load(config, projects.as_ref(), &rules);
    Ok(plan(&read_here(config), &rules, &names, tr))
}

/// The conversion on this device, as one act: first an id for every route
/// without one (their identity: a converted rule names a route by its id
/// alone, `projects::give_route_ids`), then the rules added in one change of
/// the list. Undone whole by `undo_here`.
pub fn convert_here(config: &crate::config::Config, tr: &Translator, now: i64) -> Result<Applied, String> {
    let file = config.places().and_then(|places| crate::projects::ProjectStore::open(&places).ok()).map(|s| s.file());
    let ids = match &file {
        Some(file) if crate::files::Probe::present(file.as_path()) => crate::projects::give_route_ids(file)?,
        _ => Vec::new(),
    };
    let read = read_here(config);
    let projects = config.places().and_then(|places| crate::projects::ProjectStore::open(&places).ok());
    let done = Rules::change(&crate::wiring::store::path(), |rules| {
        let names = Names::load(config, projects.as_ref(), rules);
        let plan = plan(&read, rules, &names, tr);
        apply(rules, &plan, now)
    })
    .and_then(|r| r);
    match done {
        Ok(mut applied) => {
            applied.ids = ids;
            Ok(applied)
        }
        Err(e) => {
            // Nothing converted: the routes' ids taken off again, as they were.
            if let Some(file) = &file {
                let _ = crate::projects::take_route_ids(file, &ids);
            }
            Err(e)
        }
    }
}

/// A conversion undone on this device: its rules (`undo`), then the ids it gave routes.
pub fn undo_here(config: &crate::config::Config, applied: &Applied) -> Result<(), String> {
    Rules::change(&crate::wiring::store::path(), |rules| undo(rules, applied)).and_then(|r| r)?;
    if let Some(file) = config.places().and_then(|places| crate::projects::ProjectStore::open(&places).ok()).map(|s| s.file()) {
        crate::projects::take_route_ids(&file, &applied.ids)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "migrate_tests.rs"]
mod tests;
