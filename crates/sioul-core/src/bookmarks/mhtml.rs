// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A page's archive as the web engine writes it (MHTML: Qt WebEngine's
//! `save` with `MimeHtmlSaveFormat`, Android's `saveWebArchive`), read in
//! Rust (docs/bookmarks.md, "Saving one page"). Its first `text/html` part
//! is the main frame as Blink serializes it after the page's scripts ran,
//! with no `<script>` left: that is the page's final DOM, taken without any
//! value coming back from the page.

use mail_parser::{MessageParser, MimeHeaders, PartType};

/// What an archive holds that a capture keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    /// The page's address, as the archive names it (`Snapshot-Content-Location`, else its HTML part's `Content-Location`).
    pub address: String,
    /// The main frame's HTML, decoded to UTF-8.
    pub html: String,
    /// How many parts it holds (the page, its styles, its pictures, its frames).
    pub parts: usize,
    /// Every other part's address (`Content-Location`): where a frame came
    /// from, since Blink writes a frame's `src` as `cid:frame-…@mhtml.blink`
    /// in the page (checked on Qt WebEngine 6.11): what a challenge's frame is seen by.
    pub locations: Vec<String>,
}

/// The archive read; `None` when it holds no HTML part (not an archive, or an empty one).
pub fn read(bytes: &[u8]) -> Option<Archive> {
    let message = MessageParser::default().parse(bytes)?;
    let snapshot = message.header_raw("Snapshot-Content-Location").map(|v| v.trim().to_string());
    let parts = message.parts.len();
    let locations: Vec<String> = message.parts.iter().filter_map(|p| p.content_location()).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for part in &message.parts {
        let html = part.content_type().is_some_and(|t| t.ctype().eq_ignore_ascii_case("text") && t.subtype().is_some_and(|s| s.eq_ignore_ascii_case("html")));
        if !html {
            continue;
        }
        let text = match &part.body {
            PartType::Html(text) | PartType::Text(text) => text.to_string(),
            PartType::Binary(bytes) | PartType::InlineBinary(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            _ => continue,
        };
        let located = part.content_location().map(|l| l.trim().to_string());
        let address = snapshot.clone().or(located.clone()).unwrap_or_default();
        let locations = locations.into_iter().filter(|l| Some(l) != located.as_ref()).collect();
        return Some(Archive { address, html: text, parts: parts.saturating_sub(1), locations });
    }
    None
}

/// An archive made the way Blink makes one, of one page and its parts
/// (`(content type, address, bytes)`): for tests, and for a stand-in browser.
pub fn make(address: &str, html: &str, parts: &[(&str, &str, &[u8])]) -> Vec<u8> {
    use base64::Engine;
    let boundary = "----MultipartBoundary--sioul-stand-in----";
    let mut out = format!("From: <Saved by Blink>\r\nSnapshot-Content-Location: {address}\r\nSubject: page\r\nMIME-Version: 1.0\r\nContent-Type: multipart/related;\r\n\ttype=\"text/html\";\r\n\tboundary=\"{boundary}\"\r\n\r\n\r\n");
    out.push_str(&format!("--{boundary}\r\nContent-Type: text/html\r\nContent-ID: <frame-main@sioul>\r\nContent-Transfer-Encoding: quoted-printable\r\nContent-Location: {address}\r\n\r\n{}\r\n\r\n", quoted_printable(html)));
    for (kind, location, bytes) in parts {
        let body = base64::engine::general_purpose::STANDARD.encode(bytes);
        let lines: Vec<&str> = body.as_bytes().chunks(76).map(|c| std::str::from_utf8(c).unwrap_or_default()).collect();
        out.push_str(&format!("--{boundary}\r\nContent-Type: {kind}\r\nContent-Transfer-Encoding: base64\r\nContent-Location: {location}\r\n\r\n{}\r\n\r\n", lines.join("\r\n")));
    }
    out.push_str(&format!("--{boundary}--\r\n"));
    out.into_bytes()
}

/// Text as quoted-printable, as Blink writes the page (soft breaks at 76).
fn quoted_printable(text: &str) -> String {
    let mut out = String::new();
    for line in text.split('\n') {
        let mut width = 0;
        for byte in line.trim_end_matches('\r').bytes() {
            let piece = if (byte == b' ' || (33..=126).contains(&byte)) && byte != b'=' { (byte as char).to_string() } else { format!("={byte:02X}") };
            if width + piece.len() > 75 {
                out.push_str("=\r\n");
                width = 0;
            }
            width += piece.len();
            out.push_str(&piece);
        }
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page with a quoted-printable HTML part, a style and a picture: its HTML and address back.
    #[test]
    fn the_main_frame_is_read_back() {
        let html = "<html><head><title>Liste = été</title></head><body><table><tr><th>Nom</th></tr><tr><td>Hébergeur « un »</td></tr></table>".to_string() + &"x".repeat(200) + "</body></html>";
        let bytes = make("https://example.org/list?page=2", &html, &[("text/css", "https://example.org/a.css", b"td { color: red }"), ("image/png", "https://example.org/p.png", &[0x89, b'P', b'N', b'G', 0, 1, 2])]);
        let archive = read(&bytes).expect("an archive");
        assert_eq!(archive.address, "https://example.org/list?page=2");
        assert_eq!(archive.html.trim_end(), html);
        assert_eq!(archive.parts, 3);
        assert_eq!(archive.locations, ["https://example.org/a.css", "https://example.org/p.png"]);
        assert!(read(b"not an archive at all").is_none());
    }
}
