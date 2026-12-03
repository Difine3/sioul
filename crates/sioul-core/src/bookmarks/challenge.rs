// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! Whether a page captured is a site's check that a person is there (a
//! captcha, a challenge, a bot wall) rather than the page asked
//! (docs/bookmarks.md, "Challenges"). A heuristic, said as one: read from
//! the captured DOM in Rust, nothing run in the page. The signs are data,
//! easy to extend when a new wall is met. Sioul never solves one: the
//! capture waits for the person, who does what the page asks.
//!
//! Two kinds of signs (review of the bookmarks, S3): a **wall's** (its
//! title, Imperva's resource, DataDome's captcha page, Cloudflare's
//! challenge form) counts on any page; a **widget's** (reCAPTCHA, hCaptcha,
//! Turnstile), which ordinary pages carry in a contact or comment form,
//! counts only on a near-empty page, as a wall's page is. A frame is seen by
//! its part's address in the archive (`mhtml::Archive::locations`): Blink
//! writes a frame's `src` as a `cid:` there.

use super::dom::Dom;

/// Words of a challenge page's title, compared folded (lower case).
pub const TITLES: [&str; 8] = ["just a moment", "un instant", "attention required", "checking your browser", "vérification de votre navigateur", "verify you are human", "vérifiez que vous êtes humain", "are you a robot"];

/// Parts of a frame's, a form's or a part's address that only walls load.
pub const ADDRESSES: [&str; 2] = ["_incapsula_resource", "captcha-delivery.com"];

/// Classes and ids only a wall's page carries.
pub const MARKS: [&str; 2] = ["challenge-form", "cf-challenge"];

/// Parts of the address of a widget's frame, which ordinary pages carry too.
pub const WIDGET_ADDRESSES: [&str; 4] = ["challenges.cloudflare.com", "hcaptcha.com", "google.com/recaptcha", "recaptcha.net"];

/// Classes of a widget, which ordinary pages carry too.
pub const WIDGET_MARKS: [&str; 3] = ["cf-turnstile", "g-recaptcha", "h-captcha"];

/// Below this many characters of text, a page that follows one holding a list is taken for a wall.
pub const EMPTY: usize = 200;

/// Below this many characters of text and with no table, a page that carries a widget is taken for a wall.
pub const NEARLY_EMPTY: usize = 600;

/// Whether the page is a challenge; `locations`, the addresses of the
/// archive's other parts (its frames among them); `after_a_list`: the page
/// before it held a table.
pub fn is_challenge(dom: &Dom, locations: &[String], after_a_list: bool) -> bool {
    let title = dom.title().to_lowercase();
    if TITLES.iter().any(|t| title.contains(t)) {
        return true;
    }
    let elements = dom.elements();
    let mut addresses: Vec<String> = locations.iter().map(|l| l.to_lowercase()).collect();
    let mut widget = false;
    for element in &elements {
        for attribute in ["src", "action"] {
            if let Some(value) = element.attr(attribute) {
                addresses.push(value.to_lowercase());
            }
        }
        let marked = |value: Option<String>, marks: &[&str]| value.is_some_and(|v| v.split_whitespace().any(|w| marks.iter().any(|m| w.eq_ignore_ascii_case(m))));
        if marked(element.attr("class"), &MARKS) || marked(element.attr("id"), &MARKS) {
            return true;
        }
        widget |= marked(element.attr("class"), &WIDGET_MARKS) || marked(element.attr("id"), &WIDGET_MARKS);
    }
    if addresses.iter().any(|a| ADDRESSES.iter().any(|w| a.contains(w))) {
        return true;
    }
    widget |= addresses.iter().any(|a| WIDGET_ADDRESSES.iter().any(|w| a.contains(w)));
    let body = elements.iter().find(|e| e.tag() == "body").map(|b| b.text()).unwrap_or_default();
    let length = body.split_whitespace().map(|w| w.chars().count() + 1).sum::<usize>();
    let has_table = elements.iter().any(|e| e.tag() == "table");
    (widget && length < NEARLY_EMPTY && !has_table) || (after_a_list && length < EMPTY && !has_table)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_told_apart() {
        let none: [String; 0] = [];
        let cloudflare = Dom::parse("<title>Just a moment...</title><body><iframe src=\"https://challenges.cloudflare.com/cdn-cgi/x\"></iframe></body>");
        assert!(is_challenge(&cloudflare, &none, false));
        let turnstile = Dom::parse("<title>Shop</title><body><div class=\"cf-turnstile\" data-sitekey=x></div></body>");
        assert!(is_challenge(&turnstile, &none, false), "a widget alone on a near-empty page");
        let french = Dom::parse("<title>Un instant…</title><body>…</body>");
        assert!(is_challenge(&french, &none, false));
        // Imperva's stub: its frame seen by its part's address, the page's `src` a cid: as Blink writes it.
        let stub = Dom::parse("<html><head><meta name=robots content=noindex></head><body><iframe src=\"cid:frame-1@mhtml.blink\"></iframe></body></html>");
        assert!(is_challenge(&stub, &["https://list.example/_Incapsula_Resource?x=1".to_string()], false));
        assert!(!is_challenge(&stub, &none, false));
        let bare = Dom::parse("<html><body><p>Wait.</p></body></html>");
        assert!(is_challenge(&bare, &none, true) && !is_challenge(&bare, &none, false));
        let list = Dom::parse("<title>Liste</title><body><table><tr><th>Nom</th></tr><tr><td>Un</td></tr></table></body>");
        assert!(!is_challenge(&list, &none, true));
    }

    /// An ordinary page with a captcha in its contact form, or reCAPTCHA's badge frame: not a wall (S3).
    #[test]
    fn a_widget_on_an_ordinary_page_is_no_wall() {
        let words = "Hébergeurs certifiés, leurs activités et leurs garanties. ".repeat(20);
        let page = Dom::parse(&format!("<title>Contact</title><body><main><p>{words}</p><form action=\"/contact\"><div class=\"g-recaptcha\" data-sitekey=x></div><div class=\"cf-turnstile\"></div></form></main></body>"));
        let frames = ["https://www.google.com/recaptcha/api2/anchor?k=x".to_string(), "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/b/turnstile/if/ov2/av0".to_string()];
        assert!(!is_challenge(&page, &frames, false));
        assert!(!is_challenge(&page, &frames, true));
    }
}
