// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Whether a page captured is a site's check that a person is there (a
//! captcha, a challenge, a bot wall) rather than the page asked
//! (docs/bookmarks.md, "Challenges"). A heuristic, said as one: read from
//! the captured DOM in Rust, nothing run in the page. The signs are data,
//! easy to extend when a new wall is met. Sioul never solves one: the
//! capture waits for the person, who does what the page asks.

use super::dom::Dom;

/// Words of a challenge page's title, compared folded (lower case).
pub const TITLES: [&str; 8] = ["just a moment", "un instant", "attention required", "checking your browser", "vérification de votre navigateur", "verify you are human", "vérifiez que vous êtes humain", "are you a robot"];

/// Parts of a frame's or a script's address that only walls load.
pub const ADDRESSES: [&str; 5] = ["challenges.cloudflare.com", "_incapsula_resource", "hcaptcha.com", "google.com/recaptcha", "captcha-delivery.com"];

/// Classes and ids only a challenge's form carries.
pub const MARKS: [&str; 5] = ["cf-turnstile", "challenge-form", "cf-challenge", "g-recaptcha", "h-captcha"];

/// Below this many characters of text, a page that follows one holding a list is taken for a wall.
pub const EMPTY: usize = 200;

/// Whether the page is a challenge; `after_a_list`: the page before it held a table.
pub fn is_challenge(dom: &Dom, after_a_list: bool) -> bool {
    let title = dom.title().to_lowercase();
    if TITLES.iter().any(|t| title.contains(t)) {
        return true;
    }
    let elements = dom.elements();
    for element in &elements {
        for attribute in ["src", "action"] {
            if let Some(value) = element.attr(attribute).map(|v| v.to_lowercase())
                && ADDRESSES.iter().any(|a| value.contains(a))
            {
                return true;
            }
        }
        let marked = |value: Option<String>| value.is_some_and(|v| v.split_whitespace().any(|w| MARKS.iter().any(|m| w.eq_ignore_ascii_case(m))));
        if marked(element.attr("class")) || marked(element.attr("id")) {
            return true;
        }
    }
    if after_a_list {
        let body = elements.iter().find(|e| e.tag() == "body").map(|b| b.text()).unwrap_or_default();
        let length = body.split_whitespace().map(|w| w.chars().count() + 1).sum::<usize>();
        let has_table = elements.iter().any(|e| e.tag() == "table");
        if length < EMPTY && !has_table {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_told_apart() {
        let cloudflare = Dom::parse("<title>Just a moment...</title><body><iframe src=\"https://challenges.cloudflare.com/cdn-cgi/x\"></iframe></body>");
        assert!(is_challenge(&cloudflare, false));
        let turnstile = Dom::parse("<title>Shop</title><body><div class=\"cf-turnstile\" data-sitekey=x></div></body>");
        assert!(is_challenge(&turnstile, false));
        let french = Dom::parse("<title>Un instant…</title><body>…</body>");
        assert!(is_challenge(&french, false));
        // Imperva's stub: almost nothing, after a page with a list.
        let stub = Dom::parse("<html><head><meta name=robots content=noindex></head><body><iframe src=\"/_Incapsula_Resource?x=1\"></iframe></body></html>");
        assert!(is_challenge(&stub, true));
        let bare = Dom::parse("<html><body><p>Wait.</p></body></html>");
        assert!(is_challenge(&bare, true) && !is_challenge(&bare, false));
        let list = Dom::parse("<title>Liste</title><body><table><tr><th>Nom</th></tr><tr><td>Un</td></tr></table></body>");
        assert!(!is_challenge(&list, true));
    }
}
