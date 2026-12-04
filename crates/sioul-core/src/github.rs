// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! GitHub, as the core knows it now that its issues come through an
//! extension (docs/github.md): what stays in the core, and the move.
//!
//! - **Its notification mail** stays the core's to read, since mail never
//!   crosses into an extension's sandbox: the issue a message is about, from
//!   its thread's root (`thread_of`), and the addresses that issue's task
//!   carries as its link (`addresses`), so that the message is tied to the
//!   task, in any list, whatever made it: Sioul's own connector of 0.1.0
//!   and before, the GitHub extension's door, or the person by hand.
//! - **The move** from Sioul's own connector to the extension (`[github]
//!   enabled` on a device): its four switches become the extension's four
//!   sets' list (`sets`), its list stays where it is (`LIST_ID`), its token
//!   is handed over from the keyring entry it was kept in (`TOKEN_ENTRY`),
//!   its old tasks get the area work written once (`with_work`), and the
//!   routes that name GitHub's sender, which no longer place new issues, are
//!   said once (`sender_routes`).

use crate::card::Card;
use crate::config::GithubSettings;
use crate::lines;

/// The id of the extension GitHub's issues come through.
pub const EXTENSION: &str = "github";
/// The list Sioul's own connector kept them in, on this device (`local/github`):
/// the list the extension's sets are given at the move, when it is there
/// (never made for it since 3 December 2026).
pub const LIST_ID: &str = "github";
/// The keyring entry Sioul's own connector kept its token under: handed to
/// the extension's sign-in at the move, then forgotten.
pub const TOKEN_ENTRY: &str = "GitHub token";
/// GitHub's notification mail's sender, always (GitHub's documentation,
/// "Email notification headers").
pub const SENDER: &str = "notifications@github.com";

/// The extension's sets the connector's switches stand for, each given the
/// GitHub list at the move when its switch is on: assigned, reviews asked,
/// opened by the person (`created`), mentioning the person.
pub fn sets(settings: &GithubSettings) -> Vec<&'static str> {
    [("assigned", settings.assigned), ("reviews", settings.reviews), ("authored", settings.created), ("mentioned", settings.mentioned)].into_iter().filter(|(_, on)| *on).map(|(set, _)| set).collect()
}

/// The issue or pull request a GitHub notification mail is about, from its
/// thread's root (In-Reply-To, else Message-ID): `<owner/repo/issues/12@github.com>`,
/// `<owner/repo/pull/12/c345@github.com>`, `<owner/repo/issue/12/issue_event/6@github.com>`.
/// Only for a message from GitHub's sender; whether its signature proves it
/// is the caller's to check (the Porch's `Trust::Verified`).
pub fn thread_of(card: &Card) -> Option<(String, u64)> {
    if card.from_address.as_deref() != Some(SENDER) {
        return None;
    }
    let root = card.headers.first("In-Reply-To").or(card.message_id.as_deref())?;
    let id = root.trim().trim_start_matches('<').trim_end_matches('>');
    let (path, host) = id.rsplit_once('@')?;
    if host != "github.com" {
        return None;
    }
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        [owner, repo, "issues" | "issue" | "pull", number, ..] if !owner.is_empty() && !repo.is_empty() => Some((format!("{owner}/{repo}"), number.parse().ok()?)),
        _ => None,
    }
}

/// The two addresses of one issue or pull request on GitHub (GitHub sends
/// one to the other): what its task's link may be.
pub fn addresses(repo: &str, number: u64) -> [String; 2] {
    [format!("https://github.com/{repo}/issues/{number}"), format!("https://github.com/{repo}/pull/{number}")]
}

/// The task an issue's mail is tied to: the one, in any list, whose link is
/// that issue's address (either form, compared as addresses); a step of
/// another last. None when no task carries it: mail about an issue that is
/// not one of the person's tasks makes nothing.
pub fn task_of_issue<'a>(tasks: &'a [crate::tasks::Task], repo: &str, number: u64) -> Option<&'a crate::tasks::Task> {
    let wanted: Vec<String> = addresses(repo, number).iter().map(|a| crate::extensions::tasks::address_key(a)).collect();
    // Its links, and the address the extension's door keeps for it (its link written once: a
    // repository renamed since keeps its task, whose numeric id did not change).
    let carries = |task: &crate::tasks::Task| {
        task.links.iter().any(|link| wanted.contains(&crate::extensions::tasks::address_key(&link.uri)))
            || task.brought.as_ref().is_some_and(|b| !b.kept.address.is_empty() && wanted.contains(&crate::extensions::tasks::address_key(&b.kept.address)))
    };
    tasks.iter().filter(|t| carries(t)).min_by_key(|t| (t.parent().is_some(), t.created))
}

/// The ties GitHub's notification mail just arrived makes (`judged`, as the
/// Porch judged it on arrival, its guards kept): each message whose
/// signature proves GitHub's sender (`Trust::Verified`) and whose thread
/// names an issue, tied to the task, in any list, whose link is that issue's
/// address (`task_of_issue`), and to that task's first project; none already
/// there (`ties`). The tasks are read (`tasks`) only when such a message came.
pub fn issue_ties(judged: &[crate::porch::Triaged], ties: &crate::links::LocalLinks, tasks: impl FnOnce() -> Vec<crate::tasks::Task>) -> Vec<crate::links::Edge> {
    ties_of(judged.iter().map(|t| (&t.card, t.trust)), ties, tasks)
}

/// `issue_ties`, from each message's card and its verdict.
fn ties_of<'a>(messages: impl Iterator<Item = (&'a Card, crate::trust::Trust)>, ties: &crate::links::LocalLinks, tasks: impl FnOnce() -> Vec<crate::tasks::Task>) -> Vec<crate::links::Edge> {
    let mut out: Vec<crate::links::Edge> = Vec::new();
    let mut tasks = Some(tasks);
    let mut read: Vec<crate::tasks::Task> = Vec::new();
    for (card, trust) in messages {
        if trust != crate::trust::Trust::Verified {
            continue;
        }
        let (Some((repo, number)), Some(mid)) = (thread_of(card), card.message_id.as_deref()) else { continue };
        if let Some(read_now) = tasks.take() {
            read = read_now();
        }
        let Some(task) = task_of_issue(&read, &repo, number) else { continue };
        let from = crate::links::mail_uri(mid);
        let mut tie = |to: String, how: &str| {
            let edge = crate::links::Edge { from: from.clone(), to, how: how.to_string() };
            if !ties.links.contains(&edge) && !out.contains(&edge) {
                out.push(edge);
            }
        };
        tie(crate::links::task_uri(&task.uid), "link");
        if let Some(project) = task.projects.first() {
            tie(crate::links::project_uri(project), "project");
        }
    }
    out
}

/// Whether a message's first bytes may be GitHub's notification (its
/// sender's address among them): only those are judged further, so that
/// each fetch reads no other message twice.
pub fn may_be_from_github(head: &[u8]) -> bool {
    head.windows(SENDER.len()).any(|w| w.eq_ignore_ascii_case(SENDER.as_bytes()))
}

/// A task Sioul's own connector made (`UID:github:owner/repo#12`) with its
/// area written once, work (the list `local/github` was work until the
/// move); none for any other task, or one that says its area already.
pub fn with_work(text: &str, now: &jiff::Zoned) -> Option<String> {
    let unfolded = lines::unfold(text);
    let ours = unfolded.iter().any(|l| lines::name(l) == "UID" && lines::value(l).trim().starts_with("github:"));
    if !ours || unfolded.iter().any(|l| lines::name(l) == "X-SIOUL-AREA") {
        return None;
    }
    crate::tasks::add_lines(text, &["X-SIOUL-AREA:WORK".to_string()], now).ok()
}

/// The projects whose routes name GitHub's sender (its address, or the
/// domain github.com): those placed issues by the fake message Sioul's own
/// connector made from that sender, and no longer place new ones, which the
/// extension's door asks the routes of by their subject `[owner/repo] Title`
/// alone (their mail they still place). Their titles, each once.
pub fn sender_routes(store: &crate::projects::ProjectStore) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for project in &store.projects {
        let names = project.routes.iter().any(|r| r.from_addresses.iter().any(|a| a.eq_ignore_ascii_case(SENDER)) || r.from_domains.iter().any(|d| d.trim_start_matches('@').eq_ignore_ascii_case("github.com")));
        if names && !out.contains(&project.title) {
            out.push(project.title.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_finds_its_issue() {
        let mail = |headers: &str| Card::from_bytes(format!("From: Someone <notifications@github.com>\r\n{headers}Subject: Re: x\r\n\r\nbody").as_bytes()).unwrap();
        assert_eq!(thread_of(&mail("Message-ID: <octo--org/project/issues/12@github.com>\r\n")), Some(("octo--org/project".into(), 12)));
        assert_eq!(thread_of(&mail("Message-ID: <o/r/pull/7/c99@github.com>\r\nIn-Reply-To: <o/r/pull/7@github.com>\r\n")), Some(("o/r".into(), 7)));
        assert_eq!(thread_of(&mail("Message-ID: <o/r/issue/5/issue_event/1@github.com>\r\n")), Some(("o/r".into(), 5)));
        assert_eq!(thread_of(&mail("Message-ID: <o/r/commit/abc/1@github.com>\r\n")), None);
        assert_eq!(thread_of(&mail("Message-ID: <o/r/issues/1@example.org>\r\n")), None);
        let other = Card::from_bytes(b"From: x@example.org\r\nMessage-ID: <o/r/issues/1@github.com>\r\n\r\n").unwrap();
        assert_eq!(thread_of(&other), None);
        assert_eq!(addresses("octo--org/project", 12), ["https://github.com/octo--org/project/issues/12".to_string(), "https://github.com/octo--org/project/pull/12".to_string()]);
    }

    /// A mail's issue finds its task by the task's link, whatever made it, in
    /// either form; none for an issue no task carries.
    #[test]
    fn an_issue_finds_its_task_by_its_link() {
        let task = |uid: &str, link: &str, created: i64| crate::tasks::Task { uid: uid.into(), created, links: vec![crate::tasks::Link { uri: link.into(), label: String::new(), rel: "related".into() }], ..crate::tasks::Task::default() };
        let tasks = vec![task("mine", "https://GitHub.com/octo--org/project/pull/12/", 20), task("github:octo--org/project#13", "https://github.com/octo--org/project/issues/13", 10), task("other", "https://github.com/octo--org/project/issues/120", 5)];
        assert_eq!(task_of_issue(&tasks, "octo--org/project", 12).map(|t| t.uid.as_str()), Some("mine"), "a task made by hand, its pull form");
        assert_eq!(task_of_issue(&tasks, "octo--org/project", 13).map(|t| t.uid.as_str()), Some("github:octo--org/project#13"));
        assert_eq!(task_of_issue(&tasks, "octo--org/project", 1), None);
        assert!(may_be_from_github(b"From: Someone <Notifications@GitHub.com>\r\n") && !may_be_from_github(b"From: someone@example.org\r\n"));
    }

    /// Proven mail about an issue ties to its task by address and to its
    /// project; unproven mail, or about an issue no task carries, ties
    /// nothing; a tie already there is not made twice; the tasks are read
    /// only when GitHub's mail came.
    #[test]
    fn proven_mail_ties_to_the_task_carrying_its_issue() {
        use crate::trust::Trust;
        let mail = |id: &str| Card::from_bytes(format!("From: Someone <notifications@github.com>\r\nMessage-ID: <{id}>\r\nSubject: Re: x\r\n\r\nbody").as_bytes()).unwrap();
        let task = crate::tasks::Task { uid: "mine".into(), projects: vec!["octo".into()], links: vec![crate::tasks::Link { uri: "https://github.com/octo--org/project/pull/7".into(), label: String::new(), rel: "related".into() }], ..crate::tasks::Task::default() };
        let (proven, forged, other) = (mail("octo--org/project/issues/7@github.com"), mail("octo--org/project/issues/7/c1@github.com"), mail("octo--org/project/issues/8@github.com"));
        let none = crate::links::LocalLinks::default();
        let made = ties_of([(&proven, Trust::Verified), (&forged, Trust::Forged), (&other, Trust::Verified)].into_iter(), &none, || vec![task.clone()]);
        assert_eq!(made.iter().map(|e| (e.to.as_str(), e.how.as_str())).collect::<Vec<_>>(), vec![("sioul:task/mine", "link"), ("sioul:project/octo", "project")]);
        let kept = crate::links::LocalLinks { links: made.clone() };
        assert!(ties_of([(&proven, Trust::Verified)].into_iter(), &kept, || vec![task.clone()]).is_empty(), "never twice");
        let read = std::cell::Cell::new(false);
        let other_mail = Card::from_bytes(b"From: x@example.org\r\nMessage-ID: <a@example.org>\r\n\r\n").unwrap();
        ties_of([(&other_mail, Trust::Verified)].into_iter(), &none, || {
            read.set(true);
            Vec::new()
        });
        assert!(!read.get(), "no GitHub mail: no task read");
    }

    /// The four switches become the sets given the list: the first two by default.
    #[test]
    fn the_switches_become_the_sets() {
        let settings: GithubSettings = toml::from_str("enabled = true").unwrap();
        assert_eq!(sets(&settings), vec!["assigned", "reviews"]);
        let all: GithubSettings = toml::from_str("enabled = true\ncreated = true\nmentioned = true\nreviews = false").unwrap();
        assert_eq!(sets(&all), vec!["assigned", "authored", "mentioned"]);
    }

    /// The connector's old tasks get work, once; a task that says its area, or another task, nothing.
    #[test]
    fn the_old_tasks_get_work_once() {
        let now = jiff::Timestamp::from_second(1_795_000_000).unwrap().to_zoned(jiff::tz::TimeZone::UTC);
        let task = |uid: &str, more: &str| format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:{uid}\r\nSUMMARY:Issue 12\r\n{more}END:VTODO\r\nEND:VCALENDAR\r\n");
        let old = task("github:octo--org/project#12", "");
        let worked = with_work(&old, &now).unwrap();
        assert_eq!(crate::tasks::task_of_text(&worked, &jiff::tz::TimeZone::UTC).unwrap().area, "work");
        assert_eq!(with_work(&worked, &now), None, "once");
        assert_eq!(with_work(&task("github:octo--org/project#13", "X-SIOUL-AREA:LEISURE\r\n"), &now), None, "an area of its own stays");
        assert_eq!(with_work(&task("mine-1", ""), &now), None);
    }
}
