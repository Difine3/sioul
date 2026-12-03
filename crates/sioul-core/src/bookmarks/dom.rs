// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

//! A page's DOM as html5ever builds it, in a small tree of its own
//! (docs/bookmarks.md, "The text of a page"): what the extract, the pager
//! and the challenge's signs read. Shaped on ammonia's `rcdom` (MIT or
//! Apache-2.0), which ammonia keeps private: elements, their attributes and
//! children, and text; comments, doctypes and processing instructions are
//! kept as nothing.

use html5ever::interface::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::{Attribute, QualName};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// What a node is.
pub enum Data {
    Document,
    Element { name: QualName, attrs: RefCell<Vec<Attribute>>, template: Option<Handle> },
    Text(RefCell<StrTendril>),
    /// A comment, a doctype, a processing instruction: read as nothing.
    Other,
}

/// One node of the tree.
pub struct Node {
    parent: Cell<Option<Weak<Node>>>,
    pub children: RefCell<Vec<Handle>>,
    pub data: Data,
}

pub type Handle = Rc<Node>;

impl Node {
    fn new(data: Data) -> Handle {
        Rc::new(Node { parent: Cell::new(None), children: RefCell::new(Vec::new()), data })
    }

    /// Its element's local name ("table", "a"), lower case; "" for anything else.
    pub fn tag(&self) -> &str {
        match &self.data {
            Data::Element { name, .. } => &name.local,
            _ => "",
        }
    }

    /// An attribute's value, when it has it.
    pub fn attr(&self, name: &str) -> Option<String> {
        match &self.data {
            Data::Element { attrs, .. } => attrs.borrow().iter().find(|a| &*a.name.local == name).map(|a| a.value.to_string()),
            _ => None,
        }
    }

    /// Whether its `class` holds one of `words`, compared folded.
    pub fn has_class(&self, word: &str) -> bool {
        self.attr("class").is_some_and(|c| c.split_whitespace().any(|w| w.eq_ignore_ascii_case(word)))
    }

    /// Its parent, while it has one.
    pub fn parent(&self) -> Option<Handle> {
        let weak = self.parent.take();
        let parent = weak.as_ref().and_then(Weak::upgrade);
        self.parent.set(weak);
        parent
    }

    /// Its text and its descendants', as written (scripts and styles left out).
    pub fn text(&self) -> String {
        let mut out = String::new();
        collect_text(self, &mut out);
        out
    }

    /// Every element below, in the document's order, itself excluded.
    pub fn descendants(self: &Rc<Self>) -> Vec<Handle> {
        let mut out = Vec::new();
        let mut stack: Vec<Handle> = self.children.borrow().iter().rev().cloned().collect();
        while let Some(node) = stack.pop() {
            if matches!(node.data, Data::Element { .. }) {
                out.push(node.clone());
            }
            stack.extend(node.children.borrow().iter().rev().cloned());
        }
        out
    }
}

fn collect_text(node: &Node, out: &mut String) {
    match &node.data {
        Data::Text(text) => out.push_str(&text.borrow()),
        Data::Element { .. } if matches!(node.tag(), "script" | "style" | "noscript" | "template") => {}
        _ => {
            for child in node.children.borrow().iter() {
                collect_text(child, out);
            }
        }
    }
}

/// A parsed page.
pub struct Dom {
    pub document: Handle,
}

impl Dom {
    /// A page's HTML read as a browser reads it (never fails: html5ever mends what it must).
    pub fn parse(html: &str) -> Dom {
        let sink = Sink { document: Node::new(Data::Document) };
        html5ever::parse_document(sink, Default::default()).one(html)
    }

    /// Every element, in the document's order.
    pub fn elements(&self) -> Vec<Handle> {
        self.document.descendants()
    }

    /// The first element of this tag.
    pub fn first(&self, tag: &str) -> Option<Handle> {
        self.elements().into_iter().find(|e| e.tag() == tag)
    }

    /// The page's title, spaces folded.
    pub fn title(&self) -> String {
        self.first("title").map(|t| t.text().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default()
    }
}

struct Sink {
    document: Handle,
}

fn append(parent: &Handle, child: Handle) {
    remove_from_parent(&child);
    child.parent.set(Some(Rc::downgrade(parent)));
    parent.children.borrow_mut().push(child);
}

fn remove_from_parent(target: &Handle) {
    if let Some(parent) = target.parent() {
        parent.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, target));
    }
    target.parent.set(None);
}

fn joined_text(previous: &Handle, text: &StrTendril) -> bool {
    if let Data::Text(existing) = &previous.data {
        existing.borrow_mut().push_slice(text);
        return true;
    }
    false
}

impl TreeSink for Sink {
    type Handle = Handle;
    type Output = Dom;
    type ElemName<'a> = &'a QualName;

    fn finish(self) -> Dom {
        Dom { document: self.document }
    }

    fn parse_error(&self, _msg: Cow<'static, str>) {}

    fn get_document(&self) -> Handle {
        self.document.clone()
    }

    fn elem_name<'a>(&'a self, target: &'a Handle) -> &'a QualName {
        match &target.data {
            Data::Element { name, .. } => name,
            _ => panic!("not an element"),
        }
    }

    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, flags: ElementFlags) -> Handle {
        let template = flags.template.then(|| Node::new(Data::Document));
        Node::new(Data::Element { name, attrs: RefCell::new(attrs), template })
    }

    fn create_comment(&self, _text: StrTendril) -> Handle {
        Node::new(Data::Other)
    }

    fn create_pi(&self, _target: StrTendril, _data: StrTendril) -> Handle {
        Node::new(Data::Other)
    }

    fn append(&self, parent: &Handle, child: NodeOrText<Handle>) {
        match child {
            NodeOrText::AppendText(text) => {
                let last = parent.children.borrow().last().cloned();
                if !last.is_some_and(|l| joined_text(&l, &text)) {
                    append(parent, Node::new(Data::Text(RefCell::new(text))));
                }
            }
            NodeOrText::AppendNode(node) => append(parent, node),
        }
    }

    fn append_based_on_parent_node(&self, element: &Handle, prev_element: &Handle, child: NodeOrText<Handle>) {
        if element.parent().is_some() {
            self.append_before_sibling(element, child);
        } else {
            self.append(prev_element, child);
        }
    }

    fn append_doctype_to_document(&self, _name: StrTendril, _public_id: StrTendril, _system_id: StrTendril) {}

    fn get_template_contents(&self, target: &Handle) -> Handle {
        match &target.data {
            Data::Element { template: Some(contents), .. } => contents.clone(),
            _ => panic!("not a template"),
        }
    }

    fn same_node(&self, x: &Handle, y: &Handle) -> bool {
        Rc::ptr_eq(x, y)
    }

    fn set_quirks_mode(&self, _mode: QuirksMode) {}

    fn append_before_sibling(&self, sibling: &Handle, child: NodeOrText<Handle>) {
        let Some(parent) = sibling.parent() else { return };
        let index = parent.children.borrow().iter().position(|c| Rc::ptr_eq(c, sibling)).unwrap_or(0);
        let node = match child {
            NodeOrText::AppendText(text) => {
                let previous = if index > 0 { parent.children.borrow().get(index - 1).cloned() } else { None };
                if previous.is_some_and(|p| joined_text(&p, &text)) {
                    return;
                }
                Node::new(Data::Text(RefCell::new(text)))
            }
            NodeOrText::AppendNode(node) => node,
        };
        remove_from_parent(&node);
        let index = parent.children.borrow().iter().position(|c| Rc::ptr_eq(c, sibling)).unwrap_or(0);
        node.parent.set(Some(Rc::downgrade(&parent)));
        parent.children.borrow_mut().insert(index, node);
    }

    fn add_attrs_if_missing(&self, target: &Handle, attrs: Vec<Attribute>) {
        if let Data::Element { attrs: existing, .. } = &target.data {
            let mut existing = existing.borrow_mut();
            for attr in attrs {
                if !existing.iter().any(|e| e.name == attr.name) {
                    existing.push(attr);
                }
            }
        }
    }

    fn remove_from_parent(&self, target: &Handle) {
        remove_from_parent(target);
    }

    fn reparent_children(&self, node: &Handle, new_parent: &Handle) {
        let children = std::mem::take(&mut *node.children.borrow_mut());
        for child in children {
            child.parent.set(Some(Rc::downgrade(new_parent)));
            new_parent.children.borrow_mut().push(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_read_as_a_browser_reads_it() {
        let dom = Dom::parse("<title> A  list </title><table><tr><td>one<td>two</table><p>Text<script>x()</script> end");
        assert_eq!(dom.title(), "A list");
        let cells: Vec<String> = dom.elements().iter().filter(|e| e.tag() == "td").map(|e| e.text()).collect();
        assert_eq!(cells, ["one", "two"]);
        assert!(dom.first("tbody").is_some(), "mended as a browser mends it");
        assert_eq!(dom.first("p").unwrap().text(), "Text end");
    }
}
