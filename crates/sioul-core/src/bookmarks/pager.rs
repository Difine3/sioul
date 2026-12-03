// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A paginated list's next page, found by Sioul alone in the DOM it
//! captured (docs/bookmarks.md, "Following a list"; the decision of
//! 3 December 2026: detected, never pointed at by hand):
//!
//! 1. **`rel="next"`**: a link (`<a>`, or `<link>` in the head) marked as the
//!    next page, on the page's own host, not disabled (a list is never
//!    followed onto another site: review of the bookmarks, S1);
//! 2. **a page number in the address that grows by a step**: among the
//!    page's links to the same host and path whose query differs only by one
//!    of `page`, `p`, `offset` or `start`, the one whose value is the
//!    current value plus the step (the current value is 0 when the address
//!    has none). The first time, the step is the smallest growth offered
//!    (`?page=1` from page 0: 1; `?start=20` from 0: 20); it is then kept for
//!    the whole list, so that a link to the last page is never taken for the next.
//!    A first page whose address has no number (`/list`, then `?page=2`) says
//!    nothing of the step: it is learned on the next page, where the number
//!    is in the address (`Rule::Param` with `step` 0 until then), so that a
//!    list numbered from 1 is not followed two pages at a time (S2).
//!
//! No next link: the end. Nothing here runs in the page.

use super::dom::{Dom, Handle};
use super::extract::absolute;
use ammonia::url::Url;
use serde::{Deserialize, Serialize};

/// The page parameters a list's address may carry, in the order they are tried.
pub const PARAMETERS: [&str; 4] = ["page", "p", "offset", "start"];

/// How the next page was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "lowercase")]
pub enum Rule {
    /// A link marked `rel="next"`.
    Rel,
    /// A parameter of the address that grows by `step`; 0: not learned yet
    /// (the page it was found on had no number in its address).
    Param { name: String, step: i64 },
}

/// The next page: its address, how it was found, the link's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Next {
    pub address: String,
    pub rule: Rule,
    pub text: String,
}

/// The next page of `dom`, shown at `address`; `learned` is the rule found
/// on the pages before (a parameter's step is kept for the whole list).
/// `None`: the end of the list.
pub fn next(dom: &Dom, address: &str, learned: Option<&Rule>) -> Option<Next> {
    let base = Url::parse(address).ok()?;
    let links: Vec<Handle> = dom.elements().into_iter().filter(|e| matches!(e.tag(), "a" | "link") && e.attr("href").is_some()).collect();
    // A step learned keeps its parameter: the same list is followed the same way.
    if !matches!(learned, Some(Rule::Param { .. })) {
        if let Some(found) = by_rel(&links, &base) {
            return Some(found);
        }
    }
    by_param(&links, &base, learned)
}

fn disabled(link: &Handle) -> bool {
    let marked = |e: &Handle| e.attr("aria-disabled").is_some_and(|v| v.eq_ignore_ascii_case("true")) || e.attr("disabled").is_some() || e.has_class("disabled");
    marked(link) || link.parent().is_some_and(|p| marked(&p))
}

fn same_page(a: &Url, b: &Url) -> bool {
    let (mut a, mut b) = (a.clone(), b.clone());
    a.set_fragment(None);
    b.set_fragment(None);
    a == b
}

fn by_rel(links: &[Handle], base: &Url) -> Option<Next> {
    for link in links {
        let rel = link.attr("rel").unwrap_or_default();
        if !rel.split_whitespace().any(|r| r.eq_ignore_ascii_case("next")) || disabled(link) {
            continue;
        }
        let Some(address) = link.attr("href").and_then(|h| absolute(&h, Some(base))) else { continue };
        let Ok(url) = Url::parse(&address) else { continue };
        if !matches!(url.scheme(), "http" | "https") || same_page(&url, base) || url.host_str() != base.host_str() || url.port_or_known_default() != base.port_or_known_default() {
            continue;
        }
        return Some(Next { address, rule: Rule::Rel, text: link.text().split_whitespace().collect::<Vec<_>>().join(" ") });
    }
    None
}

/// The address's query, its pairs in order.
fn pairs(url: &Url) -> Vec<(String, String)> {
    url.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect()
}

/// The value of `name` in the query, 0 when absent; `None` when it is not a number.
fn value_of(pairs: &[(String, String)], name: &str) -> Option<i64> {
    match pairs.iter().find(|(k, _)| k == name) {
        None => Some(0),
        Some((_, v)) => v.trim().parse::<i64>().ok(),
    }
}

/// The query without `name`, sorted: two addresses of one list compare equal.
fn others(pairs: &[(String, String)], name: &str) -> Vec<(String, String)> {
    let mut rest: Vec<(String, String)> = pairs.iter().filter(|(k, _)| k != name).cloned().collect();
    rest.sort();
    rest
}

fn by_param(links: &[Handle], base: &Url, learned: Option<&Rule>) -> Option<Next> {
    let here = pairs(base);
    let names: Vec<&str> = match learned {
        Some(Rule::Param { name, .. }) => vec![name.as_str()],
        _ => PARAMETERS.to_vec(),
    };
    // A step learned, never 0 (0: the page it was found on said nothing of it).
    let step_learned = match learned {
        Some(Rule::Param { step, .. }) if *step > 0 => Some(*step),
        _ => None,
    };
    for name in names {
        let Some(current) = value_of(&here, name) else { continue };
        let implicit = !here.iter().any(|(k, _)| k == name);
        let mut offered: Vec<(i64, String, String)> = Vec::new();
        for link in links {
            if disabled(link) {
                continue;
            }
            let Some(address) = link.attr("href").and_then(|h| absolute(&h, Some(base))) else { continue };
            let Ok(url) = Url::parse(&address) else { continue };
            if url.scheme() != base.scheme() || url.host_str() != base.host_str() || url.port() != base.port() || url.path() != base.path() {
                continue;
            }
            let theirs = pairs(&url);
            if !theirs.iter().any(|(k, _)| k == name) || others(&theirs, name) != others(&here, name) {
                continue;
            }
            if let Some(value) = value_of(&theirs, name).filter(|v| *v > current) {
                offered.push((value, address, link.text().split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
        let wanted = match step_learned {
            Some(step) => offered.iter().find(|(v, _, _)| *v == current + step),
            None => offered.iter().min_by_key(|(v, _, _)| *v),
        };
        if let Some((value, address, text)) = wanted {
            let step = match step_learned {
                Some(step) => step,
                None if implicit => 0,
                None => value - current,
            };
            return Some(Next { address: address.clone(), rule: Rule::Param { name: name.to_string(), step }, text: text.clone() });
        }
        if matches!(learned, Some(Rule::Param { .. })) {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pager as a Drupal site writes it: `rel="next"` in `page-item page-next`.
    #[test]
    fn a_drupal_pager_by_rel() {
        let dom = Dom::parse("<ul class=pager><li class=\"page-item\"><a href=\"?page=7\">Last</a></li><li class=\"page-item page-next\"><a class=\"page-link\" rel=\"next\" href=\"?page=1\">Page suivante</a></li></ul>");
        let next = next(&dom, "https://example.org/list/hosts", None).unwrap();
        assert_eq!(next.address, "https://example.org/list/hosts?page=1");
        assert_eq!((next.rule, next.text.as_str()), (Rule::Rel, "Page suivante"));
    }

    /// No `rel`: the page number that grows by a step; the last page's link is never taken for the next.
    #[test]
    fn a_page_number_that_grows() {
        let pager = |n: i64| format!("<a href=\"?q=x&page={}\">«</a><a href=\"?q=x&page={}\">Suivant</a><a href=\"?q=x&page=34\">Dernière</a><a href=\"/other?page=99\">elsewhere</a>", n - 1, n + 1);
        let first = next(&Dom::parse(&pager(0)), "https://example.org/l?q=x", None).unwrap();
        assert_eq!(first.address, "https://example.org/l?q=x&page=1");
        // The first page has no number: its step is learned on the next.
        assert_eq!(first.rule, Rule::Param { name: "page".into(), step: 0 });
        let seventh = next(&Dom::parse(&pager(7)), "https://example.org/l?q=x&page=7", Some(&first.rule)).unwrap();
        assert_eq!(seventh.address, "https://example.org/l?q=x&page=8");
        // The last page offers no page 35: the end.
        let last = "<a href=\"?q=x&page=33\">«</a><a href=\"?q=x&page=0\">First</a>";
        assert!(next(&Dom::parse(last), "https://example.org/l?q=x&page=34", Some(&first.rule)).is_none());
        // Another query is another list.
        assert!(next(&Dom::parse("<a href=\"?q=y&page=1\">next</a>"), "https://example.org/l?q=x", None).is_none());
    }

    /// A list numbered from 1 whose first page has no number (`/l`, then
    /// `?page=2`, the current page not a link): every page, none skipped (S2).
    #[test]
    fn a_list_numbered_from_one_is_followed_page_by_page() {
        let pager = |n: i64| (1..=6).filter(|p| *p != n).map(|p| format!("<a href=\"?page={p}\">{p}</a>")).collect::<String>();
        let first = next(&Dom::parse(&pager(1)), "https://example.org/l", None).unwrap();
        assert_eq!(first.address, "https://example.org/l?page=2");
        assert_eq!(first.rule, Rule::Param { name: "page".into(), step: 0 }, "the step is not known yet");
        let second = next(&Dom::parse(&pager(2)), "https://example.org/l?page=2", Some(&first.rule)).unwrap();
        assert_eq!((second.address.as_str(), &second.rule), ("https://example.org/l?page=3", &Rule::Param { name: "page".into(), step: 1 }));
        let third = next(&Dom::parse(&pager(3)), "https://example.org/l?page=3", Some(&second.rule)).unwrap();
        assert_eq!(third.address, "https://example.org/l?page=4");
    }

    /// A `rel="next"` to another host is never followed (S1).
    #[test]
    fn rel_next_stays_on_the_host() {
        let away = Dom::parse("<a rel=next href=\"https://account.insurer.example/claims?page=2\">Next</a>");
        assert!(next(&away, "https://list.example/hosts", None).is_none());
        let head = Dom::parse("<head><link rel=next href=\"https://elsewhere.example/p2\"></head><body><a href=\"?page=1\">2</a></body>");
        assert_eq!(next(&head, "https://list.example/hosts", None).unwrap().address, "https://list.example/hosts?page=1");
    }

    #[test]
    fn offsets_grow_by_their_own_step() {
        let dom = Dom::parse("<a href=\"?start=20\">2</a><a href=\"?start=40\">3</a><a href=\"?start=60\">4</a>");
        let first = next(&dom, "https://example.org/s", None).unwrap();
        assert_eq!(first.address, "https://example.org/s?start=20");
        // Learned on the second page, where the offset is in the address.
        assert_eq!(first.rule, Rule::Param { name: "start".into(), step: 0 });
        let dom = Dom::parse("<a href=\"?start=0\">1</a><a href=\"?start=40\">3</a><a href=\"?start=60\">4</a>");
        let second = next(&dom, "https://example.org/s?start=20", Some(&first.rule)).unwrap();
        assert_eq!((second.address.as_str(), second.rule), ("https://example.org/s?start=40", Rule::Param { name: "start".into(), step: 20 }));
    }

    /// A last page whose next is disabled, a button pager, a "Suivant" with no address: the end.
    #[test]
    fn ends_of_lists() {
        let disabled = Dom::parse("<li class=\"page-item disabled\"><a rel=next href=\"?page=9\">Next</a></li>");
        assert!(next(&disabled, "https://example.org/l?page=8", None).is_none());
        let aria = Dom::parse("<a rel=next aria-disabled=true href=\"?page=9\">Next</a>");
        assert!(next(&aria, "https://example.org/l?page=8", None).is_none());
        let buttons = Dom::parse("<button class=next>Suivant</button><a href=\"#\">Suivant</a>");
        assert!(next(&buttons, "https://example.org/l", None).is_none());
        let looping = Dom::parse("<a rel=next href=\"#top\">Next</a>");
        assert!(next(&looping, "https://example.org/l", None).is_none(), "a link to the page itself");
    }
}
