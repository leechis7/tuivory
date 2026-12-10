//! Hierarchical menu state and requests; hosts supply content, global keys and actions.
use crate::{
    Error,
    components::{cell_text, cells, clean},
    forms::{ComponentLine, ComponentSpan},
    layout::CellRect,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MenuItem {
    pub id: String,
    pub parent: String,
    pub label: String,
    pub secondary: String,
    pub shortcut: String,
    pub mnemonic: String,
    pub icon: String,
    pub ascii_icon: String,
    pub disabled: bool,
    pub separator: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuEvent {
    pub kind: String,
    pub id: String,
    pub return_id: String,
}
#[derive(Clone, Debug)]
pub struct MenuBarCell {
    pub id: String,
    pub text: String,
    pub role: String,
    pub start: usize,
    pub width: usize,
    pub focused: bool,
}
#[derive(Clone, Debug, Default)]
pub struct MenuBarLayout {
    pub cells: Vec<MenuBarCell>,
    pub previous: bool,
    pub next: bool,
}
/// Menu popup border, independent of selection and host focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPopupBorder {
    Single,
    #[default]
    Double,
}

pub struct Menu {
    items: Vec<MenuItem>,
    index: BTreeMap<String, usize>,
    children: BTreeMap<String, Vec<String>>,
    opened: bool,
    context: bool,
    bar_overflow: Vec<String>,
    overflow: Vec<String>,
    path: Vec<String>,
    focus: BTreeMap<String, String>,
    top: BTreeMap<String, usize>,
    caller: String,
    bar: String,
    pub popup_border: MenuPopupBorder,
    pub back_label: String,
    pub empty_label: String,
}
type MenuData = (BTreeMap<String, usize>, BTreeMap<String, Vec<String>>);
fn validate(items: &[MenuItem]) -> Result<MenuData, Error> {
    if items.len() > 10000 {
        return Err(Error::Invalid("too many menu items".into()));
    }
    let mut index = BTreeMap::new();
    let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for (n, i) in items.iter().enumerate() {
        if i.id.is_empty() || i.id.starts_with('@') || index.insert(i.id.clone(), n).is_some() {
            return Err(Error::Invalid("invalid/duplicate menu ID".into()));
        }
        if !i.mnemonic.is_empty() {
            let k = i.mnemonic.to_ascii_lowercase();
            if k.len() != 1
                || !k.as_bytes()[0].is_ascii_alphanumeric()
                || i.separator
                || !keys.insert((i.parent.clone(), k))
            {
                return Err(Error::Invalid("invalid/duplicate sibling mnemonic".into()));
            }
        }
        children
            .entry(i.parent.clone())
            .or_default()
            .push(i.id.clone());
    }
    for i in items {
        if i.separator && children.contains_key(&i.id) {
            return Err(Error::Invalid("separator cannot have children".into()));
        }
        let mut at = i.parent.as_str();
        let mut seen = BTreeSet::from([i.id.as_str()]);
        let mut depth = 1;
        while !at.is_empty() {
            let Some(n) = index.get(at) else {
                return Err(Error::Invalid("missing parent".into()));
            };
            if !seen.insert(at) || items[*n].separator {
                return Err(Error::Invalid("invalid parent/cycle".into()));
            }
            depth += 1;
            if depth > 32 {
                return Err(Error::Invalid("menu depth exceeds 32".into()));
            }
            at = &items[*n].parent;
        }
    }
    Ok((index, children))
}
fn mnemonic_index(item: &MenuItem) -> Option<usize> {
    if item.label.is_ascii() && !item.mnemonic.is_empty() {
        item.label
            .to_ascii_lowercase()
            .find(&item.mnemonic.to_ascii_lowercase())
    } else {
        None
    }
}
fn label(i: &MenuItem) -> String {
    if i.mnemonic.is_empty() || mnemonic_index(i).is_some() {
        i.label.clone()
    } else {
        format!("{}({})", i.label, i.mnemonic.to_ascii_uppercase())
    }
}
fn row_prefix(item: &MenuItem, focused: bool, ascii: bool) -> String {
    let mut text = if focused { "> " } else { "  " }.to_string();
    let icon = if ascii && item.ascii_icon.is_empty() && !item.icon.is_empty() {
        "*"
    } else if ascii {
        &item.ascii_icon
    } else {
        &item.icon
    };
    if !icon.is_empty() {
        text.push_str(icon);
        text.push(' ');
    }
    if item.id == "@back" {
        text.push_str("< ");
    }
    text
}
fn row_text(item: &MenuItem, focused: bool, ascii: bool) -> String {
    let mut text = row_prefix(item, focused, ascii);
    text.push_str(&label(item));
    if !item.secondary.is_empty() {
        text.push_str("  ");
        text.push_str(&item.secondary);
    }
    clean(&text)
}
impl Menu {
    #[cfg(feature = "ratatui")]
    pub(crate) fn mnemonic_span(
        &self,
        id: &str,
        span: &ComponentSpan,
        prefix: usize,
    ) -> Option<ComponentSpan> {
        let item = &self.items[*self.index.get(id)?];
        if item.disabled {
            return None;
        }
        let index = mnemonic_index(item)?;
        let at = prefix + index;
        let glyph = &item.label[index..index + 1];
        (at < span.width && cells(&span.text) > at && clip(&span.text, at + 1).ends_with(glyph))
            .then(|| ComponentSpan {
                start: span.start + at,
                width: 1,
                text: glyph.into(),
                role: format!("menu.mnemonic:{}", span.role),
                focused: false,
            })
    }
    #[cfg(feature = "ratatui")]
    pub(crate) fn row_mnemonic_span(
        &self,
        row: &ComponentLine,
        ascii: bool,
    ) -> Option<ComponentSpan> {
        let item = &self.items[*self.index.get(&row.id)?];
        self.mnemonic_span(
            &row.id,
            row.spans.first()?,
            cells(&row_prefix(item, row.focused, ascii)),
        )
    }
    pub fn new(items: Vec<MenuItem>) -> Result<Self, Error> {
        let mut m = Self {
            items: vec![],
            index: BTreeMap::new(),
            children: BTreeMap::new(),
            opened: false,
            context: false,
            bar_overflow: Vec::new(),
            overflow: Vec::new(),
            path: vec![],
            focus: BTreeMap::new(),
            top: BTreeMap::new(),
            caller: String::new(),
            bar: String::new(),
            popup_border: MenuPopupBorder::default(),
            back_label: "Back".into(),
            empty_label: "(empty)".into(),
        };
        m.set_items(items)?;
        Ok(m)
    }
    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }
    pub fn set_items(&mut self, items: Vec<MenuItem>) -> Result<Option<MenuEvent>, Error> {
        let (index, children) = validate(&items)?;
        self.items = items;
        self.index = index;
        self.children = children;
        self.bar_overflow.clear();
        self.focus
            .retain(|p, _| p.is_empty() || self.index.contains_key(p));
        self.top
            .retain(|p, _| p.is_empty() || self.index.contains_key(p));
        if !self.usable(&self.bar, "") {
            self.bar = self.first("")
        }
        if !self.overflow.is_empty() {
            return Ok(self.close());
        }
        for (n, id) in self.path.iter().enumerate() {
            let parent = if n > 0 { &self.path[n - 1] } else { "" };
            if !self.usable(id, parent) || self.child_ids(id).is_empty() {
                return Ok(self.close());
            }
        }
        if self.opened {
            self.reconcile()
        }
        Ok(None)
    }
    fn child_ids(&self, p: &str) -> Vec<String> {
        self.children.get(p).cloned().unwrap_or_default()
    }
    fn popup_ids(&self, parent: &str) -> Vec<String> {
        if parent.is_empty() && !self.overflow.is_empty() {
            self.overflow.clone()
        } else {
            self.child_ids(parent)
        }
    }
    fn popup_usable(&self, id: &str, parent: &str) -> bool {
        self.usable(id, parent)
            && (!parent.is_empty()
                || self.overflow.is_empty()
                || self.overflow.iter().any(|root| root == id))
    }
    fn usable(&self, id: &str, p: &str) -> bool {
        self.index.get(id).is_some_and(|n| {
            let i = &self.items[*n];
            i.parent == p && !i.disabled && !i.separator
        })
    }
    fn first(&self, p: &str) -> String {
        self.child_ids(p)
            .into_iter()
            .find(|id| self.usable(id, p))
            .unwrap_or_default()
    }
    fn parent(&self) -> &str {
        self.path.last().map(String::as_str).unwrap_or("")
    }
    fn back_allowed(&self) -> bool {
        self.path.len() > 1 || (self.context && !self.path.is_empty())
    }
    fn reconcile(&mut self) {
        let p = self.parent().to_string();
        let id = self.focus.get(&p).map(String::as_str).unwrap_or("");
        if id == "@back" && self.back_allowed() {
            return;
        }
        if !self.popup_usable(id, &p) {
            let mut first = self
                .popup_ids(&p)
                .into_iter()
                .find(|id| self.usable(id, &p))
                .unwrap_or_default();
            if first.is_empty() && self.back_allowed() {
                first = "@back".into()
            }
            self.focus.insert(p, first);
        }
    }
    /// Whether the bar’s overflow menu or one of its submenus is open.
    pub fn overflow_opened(&self) -> bool {
        !self.overflow.is_empty()
    }
    pub fn opened(&self) -> bool {
        self.opened
    }
    pub fn path(&self) -> &[String] {
        &self.path
    }
    pub fn focused_id(&self) -> &str {
        self.focus
            .get(self.parent())
            .map(String::as_str)
            .unwrap_or("")
    }
    pub fn return_id(&self) -> &str {
        &self.caller
    }
    pub fn bar_focused_id(&self) -> &str {
        &self.bar
    }
    pub fn title(&self) -> String {
        self.path
            .iter()
            .map(|id| clean(&self.items[self.index[id]].label))
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn open(&mut self, id: &str, return_id: &str) -> Option<MenuEvent> {
        let mut path = vec![];
        let overflow = id == "@overflow";
        if overflow && self.bar_overflow.is_empty() {
            return None;
        }
        let mut at = if overflow {
            String::new()
        } else {
            id.to_string()
        };
        while !at.is_empty() {
            let n = *self.index.get(&at)?;
            let i = &self.items[n];
            if i.disabled || i.separator {
                return None;
            }
            path.insert(0, at);
            at = i.parent.clone();
        }
        self.overflow = if overflow {
            self.bar_overflow.clone()
        } else {
            Vec::new()
        };
        self.caller = return_id.into();
        self.path = path;
        for (n, child) in self.path.iter().enumerate() {
            let parent = if n > 0 {
                self.path[n - 1].clone()
            } else {
                String::new()
            };
            self.focus.insert(parent, child.clone());
        }
        self.context = id.is_empty() || overflow;
        self.opened = true;
        if let Some(root) = self.path.first() {
            self.bar = root.clone()
        }
        if !id.is_empty() && !overflow && self.child_ids(id).is_empty() {
            return self.finish("activate", id);
        }
        self.reconcile();
        Some(self.event("open", id))
    }
    fn event(&self, kind: &str, id: &str) -> MenuEvent {
        MenuEvent {
            kind: kind.into(),
            id: id.into(),
            return_id: self.caller.clone(),
        }
    }
    fn finish(&mut self, kind: &str, id: &str) -> Option<MenuEvent> {
        self.opened = false;
        self.overflow.clear();
        self.path.clear();
        Some(self.event(kind, id))
    }
    pub fn close(&mut self) -> Option<MenuEvent> {
        if !self.opened {
            return None;
        }
        self.finish("close", "")
    }
    pub fn back(&mut self) -> Option<MenuEvent> {
        if !self.opened {
            return None;
        }
        if !self.back_allowed() {
            return self.close();
        }
        self.path.pop();
        self.reconcile();
        Some(self.event("back", self.parent()))
    }
    pub fn focus(&mut self, id: &str) -> bool {
        if !self.opened {
            return false;
        }
        if (id == "@back" && self.back_allowed()) || self.popup_usable(id, self.parent()) {
            self.focus.insert(self.parent().into(), id.into());
            return true;
        }
        false
    }
    pub fn click(&mut self, id: &str) -> Option<MenuEvent> {
        if !self.focus(id) {
            return None;
        }
        self.handle("activate", "", 1)
    }
    fn choices(&self) -> Vec<String> {
        let mut ids = vec![];
        if self.back_allowed() {
            ids.push("@back".into())
        }
        ids.extend(
            self.popup_ids(self.parent())
                .into_iter()
                .filter(|id| self.usable(id, self.parent())),
        );
        ids
    }
    fn enter(&mut self, id: &str) -> Option<MenuEvent> {
        self.path.push(id.into());
        self.reconcile();
        Some(self.event("open", id))
    }
    pub fn handle(&mut self, action: &str, value: &str, height: usize) -> Option<MenuEvent> {
        if !self.opened {
            return None;
        }
        self.reconcile();
        let p = self.parent().to_string();
        let id = self.focused_id().to_string();
        match action {
            "cancel" | "back" => return self.back(),
            "left" => {
                return if self.back_allowed() {
                    self.back()
                } else if self.context {
                    None
                } else {
                    self.switch_root(false)
                };
            }
            "right" => {
                return if self.popup_usable(&id, &p) && !self.child_ids(&id).is_empty() {
                    self.enter(&id)
                } else if !self.back_allowed() && !self.context {
                    self.switch_root(true)
                } else {
                    None
                };
            }
            "activate" => {
                if id == "@back" {
                    return self.back();
                }
                if !self.popup_usable(&id, &p) {
                    return None;
                }
                return if !self.child_ids(&id).is_empty() {
                    self.enter(&id)
                } else {
                    self.finish("activate", &id)
                };
            }
            "mnemonic" => {
                for candidate in self.popup_ids(&p) {
                    let i = &self.items[self.index[&candidate]];
                    if self.usable(&candidate, &p)
                        && !i.mnemonic.is_empty()
                        && i.mnemonic.eq_ignore_ascii_case(value)
                    {
                        self.focus.insert(p, candidate);
                        return self.handle("activate", "", height);
                    }
                }
                return None;
            }
            _ => (),
        }
        let ids = self.choices();
        if ids.is_empty() {
            return None;
        }
        let mut at = ids.iter().position(|c| c == &id).unwrap_or(0);
        match action {
            "previous" | "up" => at = (at + ids.len() - 1) % ids.len(),
            "next" | "down" => at = (at + 1) % ids.len(),
            "first" => at = 0,
            "last" => at = ids.len() - 1,
            "page_up" => at = at.saturating_sub(height.saturating_sub(1).max(1)),
            "page_down" => at = (at + height.saturating_sub(1).max(1)).min(ids.len() - 1),
            _ => return None,
        };
        self.focus.insert(p, ids[at].clone());
        Some(self.event("focus", &ids[at]))
    }
    fn switch_root(&mut self, next: bool) -> Option<MenuEvent> {
        let ids = self
            .child_ids("")
            .into_iter()
            .filter(|id| self.usable(id, ""))
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return None;
        }
        let mut at = ids.iter().position(|id| id == &self.bar).unwrap_or(0);
        let step = if next { 1 } else { ids.len() - 1 };
        at = (at + step) % ids.len();
        for _ in 0..ids.len() {
            if ids[at] != self.bar && !self.child_ids(&ids[at]).is_empty() {
                return self.open(&ids[at], &self.caller.clone());
            }
            at = (at + step) % ids.len();
        }
        None
    }
    pub fn handle_bar(&mut self, action: &str, value: &str) -> Option<MenuEvent> {
        if action == "overflow" {
            return (!self.bar_overflow.is_empty()).then(|| MenuEvent {
                kind: "open_request".into(),
                id: "@overflow".into(),
                return_id: String::new(),
            });
        }
        let ids = self
            .child_ids("")
            .into_iter()
            .filter(|id| self.usable(id, ""))
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return None;
        }
        let mut at = ids.iter().position(|id| id == &self.bar).unwrap_or(0);
        match action {
            "previous" | "left" => at = (at + ids.len() - 1) % ids.len(),
            "next" | "right" => at = (at + 1) % ids.len(),
            "first" => at = 0,
            "last" => at = ids.len() - 1,
            "activate" | "down" => {
                return Some(MenuEvent {
                    kind: "open_request".into(),
                    id: ids[at].clone(),
                    return_id: String::new(),
                });
            }
            "mnemonic" => {
                for id in ids {
                    let i = &self.items[self.index[&id]];
                    if !i.mnemonic.is_empty() && i.mnemonic.eq_ignore_ascii_case(value) {
                        self.bar = id.clone();
                        return Some(MenuEvent {
                            kind: "open_request".into(),
                            id,
                            return_id: String::new(),
                        });
                    }
                }
                return None;
            }
            _ => return None,
        };
        self.bar = ids[at].clone();
        Some(MenuEvent {
            kind: "focus".into(),
            id: self.bar.clone(),
            return_id: String::new(),
        })
    }
    fn rows(&self) -> Vec<MenuItem> {
        let mut rows = vec![];
        if self.back_allowed() {
            rows.push(MenuItem {
                id: "@back".into(),
                label: self.back_label.clone(),
                ..Default::default()
            });
            rows.push(MenuItem {
                separator: true,
                ..Default::default()
            });
        }
        rows.extend(
            self.popup_ids(self.parent())
                .iter()
                .map(|id| self.items[self.index[id]].clone()),
        );
        rows
    }
    pub fn content_size(&self) -> (usize, usize) {
        let rows = self.rows();
        if rows.is_empty() {
            return (cells(&clean(&self.empty_label)).clamp(12, 4096), 1);
        }
        let width = rows
            .iter()
            .filter(|i| !i.separator)
            .map(|i| {
                let body = cells(&row_text(i, false, false)).max(cells(&row_text(i, false, true)));
                let shortcut = cells(&clean(&i.shortcut));
                body + usize::from(shortcut > 0)
                    + shortcut
                    + if self.children.contains_key(&i.id) {
                        2
                    } else {
                        0
                    }
            })
            .max()
            .unwrap_or(0);
        (width.clamp(12, 4096), rows.len())
    }
    pub fn layout(&mut self, width: usize, height: usize, ascii: bool) -> Vec<ComponentLine> {
        if !self.opened || width == 0 || height == 0 {
            return vec![];
        }
        let width = width.min(65535);
        let height = height.min(4096);
        self.reconcile();
        let rows = self.rows();
        if rows.is_empty() {
            return vec![ComponentLine {
                text: cell_text(&self.empty_label, width),
                role: "menu.surface".into(),
                ..Default::default()
            }];
        }
        let at = rows
            .iter()
            .position(|i| i.id == self.focused_id())
            .unwrap_or(0);
        let mut top = (*self.top.get(self.parent()).unwrap_or(&0)).min(at);
        if at >= top + height {
            top = at - height + 1
        }
        top = top.min(rows.len().saturating_sub(height));
        self.top.insert(self.parent().into(), top);
        rows.iter()
            .skip(top)
            .take(height)
            .map(|i| {
                if i.separator {
                    return ComponentLine {
                        text: if ascii { "-" } else { "─" }.repeat(width),
                        role: "menu.surface".into(),
                        value: "@separator".into(),
                        ..Default::default()
                    };
                }
                let focused = i.id == self.focused_id();
                let role = if i.disabled {
                    "menu.disabled"
                } else if focused {
                    "menu.selection"
                } else {
                    "menu.surface"
                };
                let text = row_text(i, focused, ascii);
                let suffix = if self.children.contains_key(&i.id) {
                    if ascii { " >" } else { " ›" }
                } else {
                    ""
                };
                let shortcut = clean(&i.shortcut);
                let available = width.saturating_sub(cells(&text) + cells(suffix) + 1);
                let reserve = available.max(width / 3).min(cells(&shortcut));
                let tail = if reserve > 0 {
                    format!(" {}{suffix}", clip(&shortcut, reserve))
                } else {
                    suffix.into()
                };
                let tw = width.min(cells(&tail));
                let mut spans = vec![ComponentSpan {
                    start: 0,
                    width,
                    text: cell_text(&text, width - tw),
                    role: role.into(),
                    focused,
                }];
                if tw > 0 {
                    spans.push(ComponentSpan {
                        start: width - tw,
                        width: tw,
                        text: clip(&tail, tw),
                        role: role.into(),
                        focused,
                    });
                }
                ComponentLine {
                    id: i.id.clone(),
                    role: role.into(),
                    focused,
                    spans,
                    ..Default::default()
                }
            })
            .collect()
    }
    pub fn bar_layout(&mut self, width: usize) -> MenuBarLayout {
        let mut out = MenuBarLayout::default();
        self.bar_overflow.clear();
        let width = width.min(65535);
        if width == 0 {
            return out;
        }
        let items: Vec<_> = self
            .child_ids("")
            .into_iter()
            .filter_map(|id| {
                let item = &self.items[self.index[&id]];
                if item.separator {
                    return None;
                }
                let text = clean(&label(item));
                let width = cells(&text).max(1);
                let focused = id == self.bar;
                let role = if item.disabled {
                    "menu.disabled"
                } else if focused {
                    "menu.selection"
                } else {
                    "menu.surface"
                };
                Some(MenuBarCell {
                    id,
                    text,
                    role: role.into(),
                    start: 0,
                    width,
                    focused,
                })
            })
            .collect();
        if items.is_empty() {
            return out;
        }
        let compact = items.iter().map(|item| item.width + 1).sum::<usize>() - 1;
        let padded = compact + items.len() + 3 <= width;
        let mut x = usize::from(padded);
        let limit = if compact > width {
            width.saturating_sub(2)
        } else {
            width
        };
        let mut items = items.into_iter();
        while let Some(mut item) = items.next() {
            if padded {
                item.text = format!(" {} ", item.text);
                item.width += 2;
            }
            if item.width > limit.saturating_sub(x) {
                self.bar_overflow.push(item.id);
                self.bar_overflow.extend(items.map(|hidden| hidden.id));
                break;
            }
            item.start = x;
            x += item.width + usize::from(!padded);
            out.cells.push(item);
        }
        out.next = !self.bar_overflow.is_empty();
        out
    }
    #[cfg(feature = "ratatui")]
    pub(crate) fn bar_overflow_role(&self) -> &'static str {
        if self.overflow_opened() || self.bar_overflow.contains(&self.bar) {
            "menu.selection"
        } else {
            "menu.surface"
        }
    }
    #[cfg(feature = "ratatui")]
    pub(crate) fn bar_mnemonic_span(
        &self,
        id: &str,
        span: &ComponentSpan,
    ) -> Option<ComponentSpan> {
        let item = &self.items[*self.index.get(id)?];
        let padding = (span.width - cells(&clean(&label(item))).max(1)) / 2;
        self.mnemonic_span(id, span, padding)
    }
    /// Anchor a bar-opened popup to its visible root cell. Context and nested
    /// context menus keep the source rectangle supplied by the host.
    pub fn popup_anchor(&mut self, bar: CellRect, source: CellRect) -> CellRect {
        if !self.opened || bar.height == 0 {
            return source;
        }
        let layout = self.bar_layout(bar.width);
        if bar.width > 0
            && (self.overflow_opened()
                || (layout.next
                    && !self.context
                    && self
                        .path
                        .first()
                        .is_some_and(|id| self.bar_overflow.contains(id))))
        {
            return CellRect {
                x: bar.x.saturating_add(bar.width - 1),
                y: bar.y,
                width: 1,
                height: 1,
            };
        }
        if self.context {
            return source;
        }
        let Some(cell) = layout
            .cells
            .iter()
            .find(|cell| self.path.first() == Some(&cell.id))
        else {
            return source;
        };
        CellRect {
            x: bar.x.saturating_add(cell.start),
            y: bar.y,
            width: cell.width,
            height: 1,
        }
    }
    pub fn bar_click(&mut self, x: usize, width: usize) -> Option<MenuEvent> {
        if x >= width {
            return None;
        }
        let l = self.bar_layout(width);
        if x == 0 && l.previous {
            return self.handle_bar("previous", "");
        }
        if x + 1 == width && l.next {
            return self.handle_bar("overflow", "");
        }
        for c in l.cells {
            if x >= c.start && x < c.start + c.width && self.usable(&c.id, "") {
                self.bar = c.id.clone();
                return Some(MenuEvent {
                    kind: "open_request".into(),
                    id: c.id,
                    return_id: String::new(),
                });
            }
        }
        None
    }
}
fn clip(s: &str, width: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let mut out = String::new();
    let mut used = 0;
    for g in s.graphemes(true) {
        let w = cells(g);
        if used + w > width {
            break;
        }
        out.push_str(g);
        used += w;
    }
    out
}
/// Pure popup geometry; the host owns its anchor, visibility and panel padding.
pub fn menu_placement(
    anchor: CellRect,
    viewport: CellRect,
    width: usize,
    height: usize,
) -> CellRect {
    let w = width.min(viewport.width);
    let h = height.min(viewport.height);
    let x = anchor.x.clamp(
        viewport.x,
        viewport.x.saturating_add(viewport.width).saturating_sub(w),
    );
    let mut y = anchor.y.saturating_add(anchor.height);
    if y.saturating_add(h) > viewport.y.saturating_add(viewport.height) {
        y = anchor.y.saturating_sub(h)
    }
    y = y.clamp(
        viewport.y,
        viewport.y.saturating_add(viewport.height).saturating_sub(h),
    );
    CellRect {
        x,
        y,
        width: w,
        height: h,
    }
}
