// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A page's text and links, in Markdown, made from its DOM in Rust, the same
//! on every device (docs/bookmarks.md, "The text of a page"): what agents
//! and searches read.
//!
//! - **Left out**: scripts, styles, `noscript`, `template`, `svg`, forms'
//!   fields, what is `hidden` or `aria-hidden="true"`; when the page has a
//!   `main` (or `role="main"`), only it, else the body less `nav`, `header`,
//!   `footer` and `aside`.
//! - **Kept**: headings, paragraphs, lists, quotes; links as
//!   `[text](absolute address)` (`javascript:` dropped); pictures as their
//!   `alt` alone.
//! - **Tables kept as tables**: a data table (Mozilla Readability's rule:
//!   `summary`, `caption`, `col`, `colgroup`, `tfoot`, `thead` or `th`;
//!   layout when `role="presentation"`, `datatable="0"`, a table inside,
//!   one row or one column; else 10 rows or more, or more than 4 columns,
//!   else more than 10 cells) as a pipe table, a row per row, `|` escaped,
//!   a cell's line breaks as `<br>`; a layout table read as blocks.

use super::dom::{Data, Dom, Handle};
use ammonia::url::Url;

/// The page's text in Markdown, links made absolute against `address`.
pub fn markdown(dom: &Dom, address: &str) -> String {
    let base = Url::parse(address).ok();
    let mut writer = Writer { base, blocks: Vec::new(), line: String::new(), list: Vec::new() };
    let all = dom.elements();
    let main = all.iter().find(|e| e.tag() == "main" || e.attr("role").is_some_and(|r| r.eq_ignore_ascii_case("main"))).cloned();
    match main {
        Some(main) => writer.children(&main, false),
        None => {
            let body = all.iter().find(|e| e.tag() == "body").cloned().unwrap_or_else(|| dom.document.clone());
            writer.children(&body, true);
        }
    }
    writer.flush();
    writer.blocks.join("\n\n")
}

/// Whether a table holds data (Readability's `_markDataTables`, ported).
pub fn data_table(table: &Handle) -> bool {
    if table.attr("role").is_some_and(|r| r.eq_ignore_ascii_case("presentation")) || table.attr("datatable").as_deref() == Some("0") {
        return false;
    }
    if table.attr("summary").is_some_and(|s| !s.trim().is_empty()) {
        return true;
    }
    let inside = table.descendants();
    if inside.iter().any(|e| e.tag() == "caption" && !e.text().trim().is_empty()) {
        return true;
    }
    if inside.iter().any(|e| matches!(e.tag(), "col" | "colgroup" | "tfoot" | "thead" | "th")) {
        return true;
    }
    if inside.iter().any(|e| e.tag() == "table") {
        return false;
    }
    let rows = rows_of(table);
    let columns = rows.iter().map(|r| cells_of(r).iter().map(span).sum::<usize>()).max().unwrap_or(0);
    if rows.len() == 1 || columns == 1 {
        return false;
    }
    rows.len() >= 10 || columns > 4 || rows.len() * columns > 10
}

fn span(cell: &Handle) -> usize {
    cell.attr("colspan").and_then(|c| c.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, 50)
}

/// A table's own rows, not those of a table inside it.
fn rows_of(table: &Handle) -> Vec<Handle> {
    let mut out = Vec::new();
    let mut stack: Vec<Handle> = table.children.borrow().iter().rev().cloned().collect();
    while let Some(node) = stack.pop() {
        match node.tag() {
            "tr" => out.push(node),
            "table" => {}
            _ => stack.extend(node.children.borrow().iter().rev().cloned()),
        }
    }
    out
}

fn cells_of(row: &Handle) -> Vec<Handle> {
    row.children.borrow().iter().filter(|c| matches!(c.tag(), "td" | "th")).cloned().collect()
}

fn skipped(node: &Handle, outside_main: bool) -> bool {
    let tag = node.tag();
    matches!(tag, "script" | "style" | "noscript" | "template" | "svg" | "head" | "input" | "select" | "textarea" | "button" | "iframe" | "object" | "canvas" | "math")
        || (outside_main && matches!(tag, "nav" | "header" | "footer" | "aside"))
        || node.attr("hidden").is_some()
        || node.attr("aria-hidden").is_some_and(|v| v.eq_ignore_ascii_case("true"))
}

fn block(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div" | "section" | "article" | "main" | "header" | "footer" | "nav" | "aside" | "form" | "fieldset" | "figure" | "figcaption" | "address" | "details" | "summary" | "dl" | "dt" | "dd" | "hr" | "center" | "body" | "html"
    )
}

struct Writer {
    base: Option<Url>,
    blocks: Vec<String>,
    line: String,
    /// The lists open: whether ordered, and the next number.
    list: Vec<(bool, usize)>,
}

impl Writer {
    fn flush(&mut self) {
        let text = self.line.split('\n').map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n").trim().to_string();
        if !text.is_empty() {
            self.blocks.push(text);
        }
        self.line.clear();
    }

    fn children(&mut self, node: &Handle, outside_main: bool) {
        for child in node.children.borrow().iter() {
            self.node(child, outside_main);
        }
    }

    fn node(&mut self, node: &Handle, outside_main: bool) {
        match &node.data {
            Data::Text(text) => self.line.push_str(&text.borrow()),
            Data::Element { .. } => {
                if skipped(node, outside_main) {
                    return;
                }
                let tag = node.tag().to_string();
                match tag.as_str() {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        self.flush();
                        let level = tag[1..].parse::<usize>().unwrap_or(2);
                        let text = inline(node, self.base.as_ref());
                        if !text.is_empty() {
                            self.blocks.push(format!("{} {text}", "#".repeat(level)));
                        }
                    }
                    "br" => self.line.push('\n'),
                    "a" => {
                        let text = inline(node, self.base.as_ref());
                        self.line.push_str(&text);
                    }
                    "img" => {
                        if let Some(alt) = node.attr("alt").filter(|a| !a.trim().is_empty()) {
                            self.line.push_str(&format!(" {} ", alt.trim()));
                        }
                    }
                    "ul" | "ol" => {
                        self.flush();
                        self.list.push((tag == "ol", 1));
                        self.children(node, outside_main);
                        self.flush();
                        self.list.pop();
                    }
                    "li" => {
                        self.flush();
                        let depth = self.list.len().saturating_sub(1);
                        let marker = match self.list.last_mut() {
                            Some((true, n)) => {
                                *n += 1;
                                format!("{}.", *n - 1)
                            }
                            _ => "-".to_string(),
                        };
                        let before = self.blocks.len();
                        self.children(node, outside_main);
                        self.flush();
                        // The item's first block carries its marker; nested lists keep theirs.
                        if self.blocks.len() > before {
                            let first = self.blocks[before].clone();
                            self.blocks[before] = format!("{}{marker} {first}", "  ".repeat(depth));
                            let joined = self.blocks.split_off(before).join("\n");
                            self.blocks.push(joined);
                        }
                    }
                    "blockquote" => {
                        self.flush();
                        let before = self.blocks.len();
                        self.children(node, outside_main);
                        self.flush();
                        let quoted: Vec<String> = self.blocks.split_off(before);
                        if !quoted.is_empty() {
                            self.blocks.push(quoted.join("\n\n").lines().map(|l| format!("> {l}")).collect::<Vec<_>>().join("\n"));
                        }
                    }
                    "pre" => {
                        self.flush();
                        let text = node.text();
                        if !text.trim().is_empty() {
                            self.blocks.push(format!("```\n{}\n```", text.trim_matches('\n')));
                        }
                    }
                    "table" => {
                        self.flush();
                        if data_table(node) {
                            if let Some(table) = self.table(node) {
                                self.blocks.push(table);
                            }
                        } else {
                            for row in rows_of(node) {
                                for cell in cells_of(&row) {
                                    self.children(&cell, outside_main);
                                    self.flush();
                                }
                            }
                        }
                    }
                    "td" | "th" | "tr" | "tbody" | "thead" | "tfoot" => {
                        self.children(node, outside_main);
                        self.flush();
                    }
                    other if block(other) => {
                        self.flush();
                        self.children(node, outside_main);
                        self.flush();
                    }
                    _ => self.children(node, outside_main),
                }
            }
            _ => {}
        }
    }

    /// A data table as a pipe table: its first row as the header (a row of
    /// `th` when there is one first), the others below; every row as wide as the widest.
    fn table(&self, table: &Handle) -> Option<String> {
        let rows: Vec<Vec<String>> = rows_of(table)
            .iter()
            .map(|row| {
                let mut cells = Vec::new();
                for cell in cells_of(row) {
                    let text = cell_text(&cell, self.base.as_ref());
                    cells.push(text);
                    for _ in 1..span(&cell) {
                        cells.push(String::new());
                    }
                }
                cells
            })
            .filter(|cells| !cells.is_empty())
            .collect();
        let width = rows.iter().map(Vec::len).max()?;
        let mut lines = Vec::new();
        let caption = table.descendants().into_iter().find(|e| e.tag() == "caption").map(|c| inline(&c, self.base.as_ref())).filter(|c| !c.is_empty());
        if let Some(caption) = caption {
            lines.push(format!("**{caption}**"));
            lines.push(String::new());
        }
        let row = |cells: &[String]| {
            let mut padded: Vec<String> = cells.to_vec();
            padded.resize(width, String::new());
            format!("| {} |", padded.join(" | "))
        };
        lines.push(row(&rows[0]));
        lines.push(format!("|{}|", vec![" --- "; width].join("|")));
        for cells in &rows[1..] {
            lines.push(row(cells));
        }
        Some(lines.join("\n"))
    }
}

/// A cell's text on one line: its links written after their text, `|` escaped, its line breaks as `<br>`.
fn cell_text(cell: &Handle, base: Option<&Url>) -> String {
    let mut line = String::new();
    cell_walk(cell, base, &mut line);
    let joined = line.split('\n').map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("<br>");
    joined.replace('|', "\\|")
}

fn cell_walk(node: &Handle, base: Option<&Url>, out: &mut String) {
    for child in node.children.borrow().iter() {
        match &child.data {
            Data::Text(text) => out.push_str(&text.borrow()),
            Data::Element { .. } if skipped(child, false) => {}
            Data::Element { .. } => match child.tag() {
                "br" => out.push('\n'),
                "a" => out.push_str(&inline(child, base)),
                "img" => {
                    if let Some(alt) = child.attr("alt").filter(|a| !a.trim().is_empty()) {
                        out.push_str(&format!(" {} ", alt.trim()));
                    }
                }
                tag if block(tag) || matches!(tag, "li" | "ul" | "ol" | "table" | "tr") => {
                    out.push('\n');
                    cell_walk(child, base, out);
                    out.push('\n');
                }
                _ => cell_walk(child, base, out),
            },
            _ => {}
        }
    }
}

/// An element's text on one line, its links as `[text](address)`.
fn inline(node: &Handle, base: Option<&Url>) -> String {
    let mut out = String::new();
    inline_walk(node, base, &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn inline_walk(node: &Handle, base: Option<&Url>, out: &mut String) {
    if node.tag() == "a" {
        let mut text = String::new();
        for child in node.children.borrow().iter() {
            match &child.data {
                Data::Text(t) => text.push_str(&t.borrow()),
                Data::Element { .. } if skipped(child, false) => {}
                Data::Element { .. } if child.tag() == "img" => text.push_str(child.attr("alt").as_deref().unwrap_or("")),
                Data::Element { .. } => text.push_str(&inline(child, base)),
                _ => {}
            }
        }
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        match node.attr("href").and_then(|h| absolute(&h, base)) {
            Some(address) if !text.is_empty() && text != address => out.push_str(&format!(" [{}]({address}) ", text.replace(['[', ']'], ""))),
            Some(address) if text.is_empty() || text == address => out.push_str(&format!(" <{address}> ")),
            _ => out.push_str(&format!(" {text} ")),
        }
        return;
    }
    for child in node.children.borrow().iter() {
        match &child.data {
            Data::Text(text) => out.push_str(&text.borrow()),
            Data::Element { .. } if skipped(child, false) => {}
            Data::Element { .. } if child.tag() == "img" => {
                if let Some(alt) = child.attr("alt").filter(|a| !a.trim().is_empty()) {
                    out.push_str(&format!(" {} ", alt.trim()));
                }
            }
            Data::Element { .. } if child.tag() == "br" => out.push(' '),
            Data::Element { .. } => inline_walk(child, base, out),
            _ => {}
        }
    }
}

/// An address made absolute against the page's; `javascript:`, `#…` alone and what does not read: none.
pub fn absolute(href: &str, base: Option<&Url>) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') || href.to_ascii_lowercase().starts_with("javascript:") {
        return None;
    }
    let url = match base {
        Some(base) => base.join(href).ok()?,
        None => Url::parse(href).ok()?,
    };
    matches!(url.scheme(), "http" | "https" | "mailto" | "tel").then(|| url.to_string())
}

/// How many rows a Markdown text's tables hold, header rows aside: what a test counts.
pub fn table_rows(markdown: &str) -> usize {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut rows = 0;
    for (i, line) in lines.iter().enumerate() {
        let is_row = line.starts_with('|') && line.ends_with('|');
        let header = lines.get(i + 1).is_some_and(|next| next.starts_with("| --- |") || next.starts_with("| ---"));
        let rule = line.starts_with("| --- |") || line.starts_with("| ---");
        if is_row && !header && !rule {
            rows += 1;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md(html: &str) -> String {
        markdown(&Dom::parse(html), "https://example.org/list/?page=2")
    }

    #[test]
    fn a_data_table_stays_a_table() {
        let text = md("<main><h1>Hosts</h1><p>The   list.</p><table><thead><tr><th>Name</th><th>Version</th><th>Proof</th></tr></thead><tbody>\
            <tr><td>Alpha | Co</td><td>V2</td><td><a href=\"/proof/1.pdf\">Proof</a></td></tr>\
            <tr><td>Beta<br>Group</td><td>V1</td><td><a href=\"https://other.example/p\">https://other.example/p</a></td></tr></tbody></table></main>");
        assert!(text.starts_with("# Hosts\n\nThe list."), "{text}");
        assert!(text.contains("| Name | Version | Proof |\n| --- | --- | --- |"), "{text}");
        assert!(text.contains("| Alpha \\| Co | V2 | [Proof](https://example.org/proof/1.pdf) |"), "{text}");
        assert!(text.contains("| Beta<br>Group | V1 | <https://other.example/p> |"), "{text}");
        assert_eq!(table_rows(&text), 2);
    }

    #[test]
    fn a_layout_table_is_read_as_blocks() {
        let text = md("<body><table><tr><td>Left column</td><td>Right column</td></tr></table></body>");
        assert!(!text.contains('|'), "{text}");
        assert!(text.contains("Left column") && text.contains("Right column"), "{text}");
        assert!(!data_table(&Dom::parse("<table role=presentation><tr><th>a</th></tr></table>").first("table").unwrap()));
        // Big enough to be data by its size alone.
        let rows: String = (0..10).map(|i| format!("<tr><td>{i}</td><td>x</td></tr>")).collect();
        assert!(data_table(&Dom::parse(&format!("<table>{rows}</table>")).first("table").unwrap()));
    }

    #[test]
    fn what_is_left_out() {
        let text = md("<body><nav>Menu</nav><header>Top</header><script>evil()</script><style>p{}</style><p hidden>Gone</p><div aria-hidden=\"true\">Gone too</div>\
            <form><input value=secret><label>Field</label></form><p>Kept <a href=\"javascript:run()\">here</a> <img alt=\"a map\" src=x.png></p><footer>Bottom</footer></body>");
        assert!(text.contains("Kept here a map"), "{text}");
        for gone in ["Menu", "Top", "evil", "Gone", "secret", "Bottom"] {
            assert!(!text.contains(gone), "{gone}: {text}");
        }
        // With a main, only it.
        let main = md("<body><p>Outside</p><div role=main><p>Inside</p></div></body>");
        assert_eq!(main, "Inside");
    }

    #[test]
    fn lists_and_quotes() {
        let text = md("<body><ul><li>One</li><li>Two<ol><li>a</li><li>b</li></ol></li></ul><blockquote><p>Said</p></blockquote></body>");
        assert!(text.contains("- One"), "{text}");
        assert!(text.contains("- Two\n  1. a\n  2. b") || text.contains("- Two\n\n  1. a"), "{text}");
        assert!(text.contains("> Said"), "{text}");
    }
}
