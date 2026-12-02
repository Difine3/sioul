// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! One device rings an alarm of yours (docs/android.md, "One device rings";
//! the waking and a nap's end, `crates/sioul-app/src/wake.rs`): with Sioul on
//! two phones, or a phone and a tablet, the alarm rings on one of them and
//! the others show it without a sound.
//!
//! **Which one.** Among the phones and tablets that share Health, run a
//! Sioul that knows this rule (`Entry::ringer`) and were heard from within a
//! week: those whose own cell for sleep (Settings ▸ Devices, what comes to
//! each device at each time) brings something; when every one of them says
//! nothing comes at night, all of them. Then the one you use most: Sioul
//! opened there on the most days of the two weeks before the alarm's day
//! (`Entry::days`); then the one opened last; then the smallest id. No new
//! setting: to make a tablet stay quiet at night, say in Settings ▸ Devices
//! that nothing comes to it while you sleep.
//!
//! **Never lost before never doubled.** Each device decides for itself from
//! the entries it reads, which may be late. A device shows an alarm silently
//! only when the device it chose says, in its own entry, that it rings that
//! very alarm because it is the one chosen (`Entry::rings`); a device says so
//! only of what it chose itself for. Until the chosen device's word arrives,
//! both ring. Two devices both silent would need both to have chosen the
//! other, each from a stale copy of the other's choice: each counts itself
//! from its own published entry, as the others read it, so the two read the
//! same numbers once each has the other's latest entry.
//!
//! **A device gone quiet rings nothing in another's place.** The chosen
//! device's claim counts only while it was heard lately (`HEARD_LATELY`):
//! a phone whose battery died in the night, lost or switched off, leaves
//! the waking to ring on the others at their look before it. And a device
//! the rule does not cover (not an Android sharing Health) rings its own
//! wakings whatever another claims.

use crate::devices::{Entry, PHONE, RINGER};
use jiff::civil::Date;

/// The days of use kept in an entry (`Entry::days`), and counted before an alarm.
pub const DAYS_KEPT: usize = 14;

/// A device not heard from for this long no longer rings in another's
/// place (the doses' week, `sioul_core::health::SILENT_DAYS`).
const SILENT: i64 = sioul_core::health::SILENT_DAYS * 86_400;

/// The chosen device's claim counts while it was heard this lately (its
/// last start, export or import, by its own clock): twice the hour after
/// which a running Sioul says its entry again (`devices::RESTATED`), so that
/// a phone that died or went away no longer keeps the others silent.
pub const HEARD_LATELY: i64 = 2 * crate::devices::RESTATED;

/// What a device does with an alarm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It rings here.
    Ring,
    /// It shows silently here: `id` rings it, said by its name.
    Quiet { id: String, name: String },
}

/// Whether `e` may ring an alarm in another's place: an Android that knows
/// this rule, shares Health, still shares, heard from within a week (by its
/// own clock: its last start or export).
fn may_ring(e: &Entry, now: i64) -> bool {
    e.kind == PHONE && e.ringer >= RINGER && e.doses && !e.left && now - e.started.max(e.exported) <= SILENT
}

/// Whether `e` says nothing comes to it while you sleep (its own cell, `Entry::cells`).
fn quiet_at_night(e: &Entry) -> bool {
    e.cells.get("sleep").is_some_and(|cell| cell == "none")
}

/// The days of the two weeks before `on` on which Sioul was opened on `e`.
fn used(e: &Entry, on: Date) -> usize {
    let Ok(from) = on.checked_sub(jiff::Span::new().days(i64::try_from(DAYS_KEPT).unwrap_or(14))) else { return 0 };
    e.days.iter().filter_map(|d| d.parse::<Date>().ok()).filter(|d| *d >= from && *d < on).count()
}

/// Whether another device's entry says it replaces `e`, which said nothing newer since.
fn replaced(e: &Entry, all: &[&Entry]) -> bool {
    all.iter().any(|other| other.id != e.id && other.replaces.iter().any(|r| r.id == e.id && r.started == e.started))
}

/// The device chosen to ring an alarm of the day `on` (its local date), among
/// `me` and the `others` as this device reads them, at `now` (Unix seconds);
/// none when none of them may ring (this device not one either).
pub fn chosen<'a>(me: &'a Entry, others: &'a [Entry], on: Date, now: i64) -> Option<&'a Entry> {
    let all: Vec<&Entry> = std::iter::once(me).chain(others.iter().filter(|e| e.id != me.id)).collect();
    let able: Vec<&Entry> = all.iter().copied().filter(|e| (e.id == me.id || (may_ring(e, now) && !replaced(e, &all))) && may_ring_here(e, me, now)).collect();
    let awake: Vec<&Entry> = able.iter().copied().filter(|e| !quiet_at_night(e)).collect();
    let pool = if awake.is_empty() { able } else { awake };
    pool.into_iter().max_by(|a, b| (used(a, on), a.started).cmp(&(used(b, on), b.started)).then_with(|| b.id.cmp(&a.id)))
}

/// This device rings under the rule only while it is an Android that shares
/// Health itself; the others as `may_ring` says.
fn may_ring_here(e: &Entry, me: &Entry, now: i64) -> bool {
    if e.id == me.id { e.kind == PHONE && e.doses && !e.left } else { may_ring(e, now) }
}

/// What this device (`me`, its entry as published) does with the alarm at
/// `at` (Unix seconds), of the day `on`: silent only when the device it
/// chose is another that says it rings that alarm (`Entry::rings`).
pub fn verdict(me: &Entry, others: &[Entry], at: i64, on: Date, now: i64) -> Verdict {
    // A device the rule does not cover rings its own wakings, whatever another claims.
    if !may_ring_here(me, me, now) {
        return Verdict::Ring;
    }
    match chosen(me, others, on, now) {
        Some(c) if c.id != me.id && c.rings.contains(&at) && heard_lately(c, now) => Verdict::Quiet { id: c.id.clone(), name: c.name.clone() },
        _ => Verdict::Ring,
    }
}

/// Whether `e` was heard from within `HEARD_LATELY` of `now`.
fn heard_lately(e: &Entry, now: i64) -> bool {
    now - e.started.max(e.exported).max(e.imported) <= HEARD_LATELY
}

/// The alarms of `alarms` ((Unix seconds, the day) each) this device rings as
/// the one chosen: what its entry says it rings (`Entry::rings`), in order.
pub fn claims(me: &Entry, others: &[Entry], alarms: &[(i64, Date)], now: i64) -> Vec<i64> {
    let mut out: Vec<i64> = alarms.iter().filter(|(_, on)| chosen(me, others, *on, now).is_some_and(|c| c.id == me.id)).map(|(at, _)| *at).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `days` with `today` added (once), the last `DAYS_KEPT` kept, oldest first:
/// what an entry says of the days Sioul was opened there.
pub fn with_day(days: &[String], today: Date) -> Vec<String> {
    let mut kept: Vec<Date> = days.iter().filter_map(|d| d.parse::<Date>().ok()).filter(|d| *d <= today).collect();
    kept.push(today);
    kept.sort_unstable();
    kept.dedup();
    let skip = kept.len().saturating_sub(DAYS_KEPT);
    kept.into_iter().skip(skip).map(|d| d.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::COMPUTER;
    use jiff::civil::date;

    const NOW: i64 = 1_796_200_000;

    fn phone(id: &str, days: &[&str]) -> Entry {
        Entry { id: id.into(), name: format!("phone {id}"), kind: PHONE.into(), ringer: RINGER, doses: true, started: NOW - 3600, exported: NOW - 60, days: days.iter().map(|d| (*d).to_string()).collect(), ..Entry::default() }
    }

    fn week(from: u8, to: u8) -> Vec<String> {
        (from..=to).map(|d| format!("2026-11-{d:02}")).collect()
    }

    const AT: i64 = NOW + 12 * 3600;
    fn on() -> Date {
        date(2026, 12, 3)
    }

    #[test]
    fn two_phones_one_alarm_the_one_used_most_rings_the_other_shows_it_silently() {
        let mut most = phone("a", &[]);
        most.days = week(20, 30);
        let mut less = phone("b", &[]);
        less.days = week(28, 30);
        // Before the chosen phone says it rings it, both ring.
        assert_eq!(verdict(&less, std::slice::from_ref(&most), AT, on(), NOW), Verdict::Ring, "no word from the chosen phone yet: never lost");
        assert_eq!(verdict(&most, std::slice::from_ref(&less), AT, on(), NOW), Verdict::Ring);
        // The phone used most says it rings it: the other shows it silently.
        assert_eq!(claims(&most, std::slice::from_ref(&less), &[(AT, on())], NOW), vec![AT]);
        assert!(claims(&less, std::slice::from_ref(&most), &[(AT, on())], NOW).is_empty(), "the other claims nothing");
        most.rings = vec![AT];
        assert_eq!(verdict(&less, std::slice::from_ref(&most), AT, on(), NOW), Verdict::Quiet { id: "a".into(), name: "phone a".into() });
        assert_eq!(verdict(&most, std::slice::from_ref(&less), AT, on(), NOW), Verdict::Ring);
        // A claim of another alarm is no claim of this one.
        most.rings = vec![AT + 86_400];
        assert_eq!(verdict(&less, std::slice::from_ref(&most), AT, on(), NOW), Verdict::Ring);
    }

    #[test]
    fn a_device_that_says_nothing_comes_at_night_leaves_the_alarm_to_the_other() {
        let mut tablet = phone("a", &[]);
        tablet.days = week(16, 30);
        tablet.cells.insert("sleep".into(), "none".into());
        let mut bedside = phone("b", &[]);
        bedside.days = week(29, 30);
        assert_eq!(chosen(&tablet, std::slice::from_ref(&bedside), on(), NOW).map(|e| e.id.as_str()), Some("b"));
        bedside.rings = vec![AT];
        assert!(matches!(verdict(&tablet, std::slice::from_ref(&bedside), AT, on(), NOW), Verdict::Quiet { .. }));
        // Both say nothing comes at night: the one used most rings all the same, never none.
        bedside.cells.insert("sleep".into(), "none".into());
        assert_eq!(chosen(&tablet, std::slice::from_ref(&bedside), on(), NOW).map(|e| e.id.as_str()), Some("a"));
    }

    #[test]
    fn an_older_sioul_a_computer_a_silent_or_unshared_device_is_never_chosen() {
        let mut me = phone("b", &[]);
        me.days = week(29, 30);
        let mut older = phone("a", &[]);
        older.days = week(1, 30);
        older.ringer = 0;
        older.rings = vec![AT];
        let mut computer = phone("c", &[]);
        computer.kind = COMPUTER.into();
        computer.days = week(1, 30);
        computer.rings = vec![AT];
        let mut away = phone("d", &[]);
        away.days = week(1, 30);
        away.exported = NOW - 8 * 86_400;
        away.started = away.exported;
        away.rings = vec![AT];
        let mut apart = phone("e", &[]);
        apart.days = week(1, 30);
        apart.doses = false;
        apart.rings = vec![AT];
        let others = [older, computer, away, apart];
        assert_eq!(chosen(&me, &others, on(), NOW).map(|e| e.id.as_str()), Some("b"));
        assert_eq!(verdict(&me, &others, AT, on(), NOW), Verdict::Ring);
    }

    #[test]
    fn a_phone_replaced_never_holds_the_alarm() {
        let mut me = phone("b", &[]);
        me.days = week(29, 30);
        let mut dead = phone("a", &[]);
        dead.days = week(1, 30);
        dead.rings = vec![AT];
        me.replaces.push(crate::devices::Replaced { id: "a".into(), started: dead.started, heard: 0 });
        assert_eq!(verdict(&me, std::slice::from_ref(&dead), AT, on(), NOW), Verdict::Ring);
    }

    #[test]
    fn ties_go_to_the_one_opened_last_then_the_smallest_id_alike_on_both_sides() {
        let mut a = phone("a", &[]);
        let mut b = phone("b", &[]);
        a.days = week(25, 30);
        b.days = week(25, 30);
        assert_eq!(chosen(&a, std::slice::from_ref(&b), on(), NOW).map(|e| e.id.as_str()), Some("a"));
        assert_eq!(chosen(&b, std::slice::from_ref(&a), on(), NOW).map(|e| e.id.as_str()), Some("a"), "both sides choose the same");
        b.started = NOW - 60;
        assert_eq!(chosen(&a, std::slice::from_ref(&b), on(), NOW).map(|e| e.id.as_str()), Some("b"));
        assert_eq!(chosen(&b, std::slice::from_ref(&a), on(), NOW).map(|e| e.id.as_str()), Some("b"));
    }

    #[test]
    fn alone_a_phone_rings_and_says_it_rings() {
        let me = phone("a", &[]);
        assert_eq!(verdict(&me, &[], AT, on(), NOW), Verdict::Ring);
        assert_eq!(claims(&me, &[], &[(AT, on())], NOW), vec![AT]);
        // Sharing nothing of Health: it rings, and claims nothing for the others.
        let mut apart = me.clone();
        apart.doses = false;
        assert!(claims(&apart, &[], &[(AT, on())], NOW).is_empty());
        assert_eq!(verdict(&apart, &[], AT, on(), NOW), Verdict::Ring);
        // Its own wakings ring even when a phone that shares Health claims the same minute.
        let mut other = phone("b", &[]);
        other.days = week(1, 30);
        other.rings = vec![AT];
        assert_eq!(verdict(&apart, std::slice::from_ref(&other), AT, on(), NOW), Verdict::Ring, "a waking of its own Health, never left to another");
    }

    #[test]
    fn a_chosen_phone_not_heard_lately_never_keeps_the_others_silent() {
        let mut most = phone("a", &[]);
        most.days = week(16, 30);
        most.rings = vec![AT];
        let mut me = phone("b", &[]);
        me.days = week(29, 30);
        assert!(matches!(verdict(&me, std::slice::from_ref(&most), AT, on(), NOW), Verdict::Quiet { .. }), "heard a minute ago: it rings, this one is quiet");
        // Its battery died five hours before the waking: still chosen (heard within the week), yet this one rings.
        most.started = AT - 5 * 3600;
        most.exported = most.started;
        most.imported = most.started;
        assert_eq!(chosen(&me, std::slice::from_ref(&most), on(), AT - 600).map(|e| e.id.as_str()), Some("a"));
        assert_eq!(verdict(&me, std::slice::from_ref(&most), AT, on(), AT - 600), Verdict::Ring, "never lost");
        // Heard within the two hours: it still rings in this one's place.
        most.exported = AT - 600 - HEARD_LATELY;
        assert!(matches!(verdict(&me, std::slice::from_ref(&most), AT, on(), AT - 600), Verdict::Quiet { .. }));
    }

    #[test]
    fn the_days_kept_are_the_last_two_weeks_once_each() {
        let days = week(1, 30);
        let kept = with_day(&days, date(2026, 12, 1));
        assert_eq!(kept.len(), DAYS_KEPT);
        assert_eq!(kept.last().map(String::as_str), Some("2026-12-01"));
        assert_eq!(with_day(&kept, date(2026, 12, 1)), kept, "a second opening the same day changes nothing");
        assert_eq!(used(&Entry { days: kept, ..Entry::default() }, date(2026, 12, 2)), DAYS_KEPT);
    }
}
