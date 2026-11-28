use super::Styles;
use crate::forms::{ComponentLine, Form};
use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, widgets::Widget};
/// Literal semantic rows; all semantic roles must exist in the supplied palette.
pub struct RowsWidget<'a> {
    pub rows: &'a [ComponentLine],
    pub styles: &'a Styles,
    pub focused: bool,
}
/// Explicit background preservation for grids or custom row composition.
pub struct RawRowsWidget<'a>(RowsWidget<'a>);
impl<'a> RowsWidget<'a> {
    pub fn preserve_backgrounds(self) -> RawRowsWidget<'a> {
        RawRowsWidget(self)
    }
    fn render_rows(self, area: Rect, buf: &mut Buffer, preserve: bool) {
        let base = self.styles.role("surface").expect("surface role");
        // Repair pre-existing wide glyphs intersecting either horizontal edge.
        let bounds = buf.area;
        let area = area.intersection(bounds);
        if area.is_empty() {
            return;
        }
        for y in area.y..area.bottom() {
            if area.x > bounds.x && crate::components::cells(buf[(area.x - 1, y)].symbol()) > 1 {
                buf[(area.x - 1, y)].set_symbol(" ");
            }
            if area.right() > area.x
                && area.right() < bounds.right()
                && crate::components::cells(buf[(area.right() - 1, y)].symbol()) > 1
            {
                buf[(area.right(), y)].set_symbol(" ");
            }

            for x in area.x..area.right() {
                buf[(x, y)].set_symbol(" ").set_style(base);
            }
        }
        for (i, row) in self.rows.iter().take(usize::from(area.height)).enumerate() {
            let mut style = if preserve {
                self.styles.role(&row.role)
            } else {
                self.styles.component_role(&row.role)
            }
            .expect("validated semantic row role");
            if row.focused && self.focused {
                style = style.add_modifier(Modifier::UNDERLINED)
            }
            if row.role.starts_with("grid.") {
                for x in area.x..area.right() {
                    buf[(x, area.y + i as u16)].set_symbol(" ").set_style(style);
                }
            }
            buf.set_stringn(
                area.x,
                area.y + i as u16,
                crate::components::cell_text(&row.text, usize::from(area.width)),
                usize::from(area.width),
                style,
            );
            for span in &row.spans {
                let start = span.start.min(usize::from(area.width));
                let width = span.width.min(usize::from(area.width) - start);
                let (role, dim) = span
                    .role
                    .strip_prefix("grid.dim:")
                    .map_or((span.role.as_str(), false), |role| (role, true));
                let mut style = if preserve {
                    self.styles.role(role)
                } else {
                    self.styles.component_role(role)
                }
                .expect("span role");
                if dim {
                    style = style.add_modifier(Modifier::DIM);
                }
                if span.focused && self.focused {
                    style = style.add_modifier(Modifier::UNDERLINED)
                }
                let x = area.x + start as u16;
                let y = area.y + i as u16;
                for offset in 0..width {
                    buf[(x + offset as u16, y)].set_symbol(" ").set_style(style);
                }
                buf.set_stringn(
                    x,
                    y,
                    crate::components::cell_text(&span.text, width),
                    width,
                    style,
                );
            }
        }
    }
}
impl Widget for RowsWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.render_rows(area, buf, false)
    }
}
impl Widget for RawRowsWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.0.render_rows(area, buf, true)
    }
}
pub struct FormWidget<'a> {
    pub form: &'a Form,
    pub styles: &'a Styles,
    pub focused: bool,
}
impl Widget for FormWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self
            .form
            .layout(usize::from(area.width), usize::from(area.height));
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .render(area, buf);
    }
}

pub struct ListWidget<'a> {
    pub model: &'a crate::collections::ListModel,
    pub styles: &'a Styles,
    pub focused: bool,
    pub ascii: bool,
}
impl Widget for ListWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self
            .model
            .layout(area.width.into(), area.height.into(), self.ascii);
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .render(area, buf);
    }
}
pub struct SearchPickerWidget<'a> {
    pub model: &'a crate::collections::SearchPicker,
    pub styles: &'a Styles,
    pub focused: bool,
    pub ascii: bool,
}
impl Widget for SearchPickerWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self
            .model
            .layout(area.width.into(), area.height.into(), self.ascii);
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .render(area, buf);
    }
}

pub struct GridWidget<'a> {
    pub model: &'a crate::grid::Grid,
    pub styles: &'a Styles,
    pub focused: bool,
}
impl GridWidget<'_> {
    /// Draw the grid and register its real cursor on this frame. No shape/blink commands.
    /// Buffer-only Widget rendering intentionally cannot update terminal cursor state.
    pub fn render_frame(self, frame: &mut ratatui::Frame<'_>, area: Rect) {
        let cursor = if self.focused {
            self.model
                .edit_cursor(area.width.into(), area.height.into())
        } else {
            None
        };
        frame.render_widget(self, area);
        if let Some(c) = cursor {
            let x = usize::from(area.x) + c.x;
            let y = usize::from(area.y) + c.y;
            let bounds = frame.area();
            if x + c.width <= usize::from(bounds.right())
                && y < usize::from(bounds.bottom())
                && x >= usize::from(bounds.x)
                && y >= usize::from(bounds.y)
            {
                frame.set_cursor_position((x as u16, y as u16));
            }
        }
    }
}
impl Widget for GridWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let active = self.styles.role("grid.active").expect("grid active role");
        let range = self.styles.role("grid.range").expect("grid range role");
        let rows = self.model.layout_with_cue(
            area.width.into(),
            area.height.into(),
            active.bg == range.bg,
        );
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .preserve_backgrounds()
        .render(area, buf);
    }
}

pub struct NoticeWidget<'a> {
    pub model: &'a crate::feedback::NoticeQueue,
    pub styles: &'a Styles,
    pub focused: bool,
    pub now: u64,
}
impl Widget for NoticeWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self
            .model
            .layout(area.width.into(), area.height.into(), self.now);
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .render(area, buf);
    }
}
pub struct ProgressWidget<'a> {
    pub model: &'a crate::feedback::Progress,
    pub styles: &'a Styles,
    pub frame: u64,
}
impl Widget for ProgressWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self.model.layout(area.width.into(), self.frame);
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: false,
        }
        .render(area, buf);
    }
}
pub struct DataStateWidget<'a> {
    pub model: &'a crate::feedback::DataState,
    pub styles: &'a Styles,
}
impl Widget for DataStateWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self.model.layout(area.width.into());
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: false,
        }
        .render(area, buf);
    }
}

pub struct BadgeWidget<'a> {
    pub model: &'a crate::layout::Badge,
    pub styles: &'a Styles,
}
impl Widget for BadgeWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = [self.model.line(area.width.into())];
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: false,
        }
        .render(area, buf);
    }
}
pub struct ChipWidget<'a> {
    pub model: &'a crate::layout::Chip,
    pub styles: &'a Styles,
    pub focused: bool,
}
impl Widget for ChipWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = [self.model.line(area.width.into())];
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: self.focused,
        }
        .render(area, buf);
    }
}
pub struct HelpWidget<'a> {
    pub model: &'a crate::layout::Help,
    pub styles: &'a Styles,
}
impl Widget for HelpWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let rows = self.model.layout(area.width.into(), area.height.into());
        RowsWidget {
            rows: &rows,
            styles: self.styles,
            focused: false,
        }
        .render(area, buf);
    }
}
pub type StackRects = (Vec<(String, Rect)>, Vec<String>);

/// Convert shared terminal-cell geometry into Ratatui rectangles.
pub fn stack_rects(
    area: Rect,
    items: &[crate::layout::StackItem],
    tokens: crate::layout::SpacingTokens,
    vertical: bool,
) -> Result<StackRects, crate::Error> {
    let (rects, hidden) = crate::layout::stack_rects(
        crate::layout::CellRect {
            x: area.x.into(),
            y: area.y.into(),
            width: area.width.into(),
            height: area.height.into(),
        },
        items,
        tokens,
        vertical,
    )?;
    Ok((
        rects
            .into_iter()
            .map(|r| {
                (
                    r.id,
                    Rect::new(
                        r.rect.x as u16,
                        r.rect.y as u16,
                        r.rect.width as u16,
                        r.rect.height as u16,
                    ),
                )
            })
            .collect(),
        hidden,
    ))
}
