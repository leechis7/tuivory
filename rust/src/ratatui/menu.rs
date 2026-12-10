use super::{RowsWidget, Styles};
use crate::{
    forms::{ComponentLine, ComponentSpan},
    menu::{Menu, MenuPopupBorder},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, BorderType, Padding, Widget},
};
/// Render a single menu level inside a host-owned panel; terminal/focus is host-owned.
pub struct MenuWidget<'a> {
    pub model: &'a mut Menu,
    pub styles: &'a Styles,
    pub ascii: bool,
    /// Ignored since 0.4.0; input focus remains owned by the host.
    /// Deprecated since 0.5.0.
    /// Construct with [`MenuWidget::new`] instead.
    #[deprecated(
        since = "0.5.0",
        note = "Ignored: menus use selection/open state. Use MenuWidget::new instead."
    )]
    pub focused: bool,
}
impl<'a> MenuWidget<'a> {
    /// Create a menu renderer without an ineffective focus flag.
    #[allow(deprecated)] // Initialize the source-compatible, ignored legacy field only here.
    pub fn new(model: &'a mut Menu, styles: &'a Styles) -> Self {
        Self {
            model,
            styles,
            ascii: false,
            focused: false,
        }
    }
    /// Select ASCII presentation without changing menu state.
    pub fn ascii(mut self, ascii: bool) -> Self {
        self.ascii = ascii;
        self
    }
}
impl Widget for MenuWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut rows = self
            .model
            .layout(area.width.into(), area.height.into(), self.ascii);
        for row in &mut rows {
            let mnemonic = self.model.row_mnemonic_span(row, self.ascii);
            row.spans.extend(mnemonic);
        }
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: false,
        }
        .render_menu(area, buf);
    }
}
pub struct MenuBarWidget<'a> {
    pub model: &'a mut Menu,
    pub styles: &'a Styles,
    /// Ignored since 0.4.0; input focus remains owned by the host.
    /// Deprecated since 0.5.0.
    /// Construct with [`MenuBarWidget::new`] instead.
    #[deprecated(
        since = "0.5.0",
        note = "Ignored: menus use selection/open state. Use MenuBarWidget::new instead."
    )]
    pub focused: bool,
}
impl<'a> MenuBarWidget<'a> {
    /// Create a menu bar; the menu model determines open/selection state.
    #[allow(deprecated)] // Initialize the source-compatible, ignored legacy field only here.
    pub fn new(model: &'a mut Menu, styles: &'a Styles) -> Self {
        Self {
            model,
            styles,
            focused: false,
        }
    }
}
impl Widget for MenuBarWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height == 0 {
            return;
        }
        let l = self.model.bar_layout(area.width.into());
        let mut line = ComponentLine {
            role: "menu.surface".into(),
            ..Default::default()
        };
        if l.previous {
            line.text = "<".into()
        }
        for c in l.cells {
            let span = ComponentSpan {
                start: c.start,
                width: c.width,
                text: c.text,
                role: c.role,
                focused: c.focused,
            };
            let mnemonic = self.model.bar_mnemonic_span(&c.id, &span);
            line.spans.push(span);
            line.spans.extend(mnemonic);
        }
        if l.next && area.width > 0 {
            line.spans.push(ComponentSpan {
                start: usize::from(area.width - 1),
                width: 1,
                text: ">".into(),
                role: self.model.bar_overflow_role().into(),
                focused: false,
            });
        }
        RowsWidget {
            rows: &[line],
            styles: self.styles,
            focused: false,
        }
        .render_menu(Rect { height: 1, ..area }, buf);
    }
}
/// A reusable menu popup surface/border, clipped to the host-assigned area.
/// Pre-clearing through RowsWidget repairs background glyphs at both edges.
pub struct MenuPopupWidget<'a> {
    pub model: &'a mut Menu,
    pub styles: &'a Styles,
    pub title: &'a str,
    pub ascii: bool,
    /// Ignored since 0.4.0; input focus remains owned by the host.
    /// Deprecated since 0.5.0.
    /// Construct with [`MenuPopupWidget::new`] instead.
    #[deprecated(
        since = "0.5.0",
        note = "Ignored: menus use selection/open state. Use MenuPopupWidget::new instead."
    )]
    pub focused: bool,
    pub padding: u16,
}
impl<'a> MenuPopupWidget<'a> {
    /// Create a menu popup with one cell of padding and Unicode drawing.
    /// The model defaults to a double border.
    #[allow(deprecated)] // Initialize the source-compatible, ignored legacy field only here.
    pub fn new(model: &'a mut Menu, styles: &'a Styles, title: &'a str) -> Self {
        Self {
            model,
            styles,
            title,
            ascii: false,
            focused: false,
            padding: 1,
        }
    }
    /// Wrap this popup with an optional shadow; the allocation includes the shadow.
    pub fn shadow(self, options: crate::popup::ShadowOptions) -> super::ShadowWidget<'a, Self> {
        let styles = self.styles;
        let ascii = self.ascii;
        super::ShadowWidget::new(self, styles, options).ascii(ascii)
    }
    /// Select ASCII presentation without changing menu state.
    pub fn ascii(mut self, ascii: bool) -> Self {
        self.ascii = ascii;
        self
    }
    /// Set padding inside the host-assigned popup rectangle.
    pub fn padding(mut self, padding: u16) -> Self {
        self.padding = padding;
        self
    }
}
impl Widget for MenuPopupWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        RowsWidget {
            rows: &[],
            styles: self.styles,
            focused: false,
        }
        .render_menu(area, buf);
        let title =
            crate::components::cell_text(self.title, usize::from(area.width.saturating_sub(2)));
        let style = self.styles.role("menu.surface").expect("menu surface role");
        let mut block = Block::bordered()
            .style(style)
            .padding(Padding::uniform(self.padding))
            .title(title);
        if self.ascii {
            block = block.border_set(super::ASCII_BORDER);
        } else if self.model.popup_border == MenuPopupBorder::Double {
            block = block.border_type(BorderType::Double);
        }
        let inner = block.inner(area);
        block.render(area, buf);
        MenuWidget::new(self.model, self.styles)
            .ascii(self.ascii)
            .render(inner, buf);
    }
}
