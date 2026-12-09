//! Optional Ratatui 0.30 adapter. This module owns no terminal or widget state.
//! Enable the `ratatui` feature with Rust 1.88 or later.
//!
//! ```
//! # #[cfg(feature = "ratatui")]
//! # fn example() -> Result<(), tuivory::Error> {
//! use tuivory::{ColorProfile, Theme};
//! use tuivory::ratatui::Styles;
//! let styles = Styles::new(Theme::Dark, ColorProfile::Ansi16)?;
//! let focused_panel = styles.block("Panel", true)?;
//! let selection = styles.role("selection")?;
//! # Ok(())
//! # }
//! ```

use crate::{ColorProfile, Error, Palette, Theme, TokenDocument};
mod components;
mod container;
mod dialog;
pub use dialog::DialogWidget;
mod menu;
mod rows;
mod shadow;
mod surface;
mod text;
pub use container::{ContainerWidget, SurfaceWidget};
pub use menu::{MenuBarWidget, MenuPopupWidget, MenuWidget};
pub use rows::{
    BadgeWidget, ChipWidget, DataStateWidget, FormWidget, GridWidget, HelpWidget, ListWidget,
    NoticeWidget, ProgressWidget, RawRowsWidget, RowsWidget, SearchPickerWidget, StackRects,
    stack_rects,
};
pub use shadow::ShadowWidget;
pub use text::{ControlWidget, TextWidget};
mod tree;
use ::ratatui::{
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders},
};
pub use components::{
    LineWidget, SplitRects, TabsWidget, draw_split_divider, split_controlled_rects, split_rects,
};
pub use tree::TreeWidget;

const ASCII_BORDER: ::ratatui::symbols::border::Set = ::ratatui::symbols::border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

impl From<crate::Color> for Color {
    fn from(value: crate::Color) -> Self {
        match value {
            crate::Color::Indexed(n) => Self::Indexed(n),
            crate::Color::Rgb(r, g, b) => Self::Rgb(r, g, b),
        }
    }
}

impl From<crate::Style> for Style {
    fn from(value: crate::Style) -> Self {
        let style = Self::default()
            .fg(value.foreground.into())
            .bg(value.background.into());
        if value.bold {
            style.add_modifier(Modifier::BOLD)
        } else {
            style
        }
    }
}

/// An owned style palette for existing Ratatui widgets. The host retains
/// list/table/input state and chooses when to replace this value on theme change.
#[derive(Clone, Debug)]
pub struct Styles {
    palette: Palette,
}

impl Styles {
    pub(super) fn drag_feedback(&self, allowed: bool) -> Style {
        self.text_on_surface(if allowed { "info" } else { "error" }, "surface")
            .or_else(|_| self.role("surface"))
            .expect("validated drag palette")
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    }
    /// Resolve common control states; the host draws visual().markers separately.
    pub fn control(
        &self,
        state: crate::interaction::ControlState,
        focused: bool,
    ) -> Result<Style, Error> {
        let visual = state.visual();
        let style = self.role(visual.role)?;
        Ok(if focused && visual.focusable {
            style.add_modifier(Modifier::UNDERLINED)
        } else {
            style
        })
    }
    /// A padded panel using the same focus and ordinary-font fallback rules.
    pub fn panel<'a>(
        &self,
        title: &'a str,
        focused: bool,
        padding: u16,
        ascii: bool,
    ) -> Result<Block<'a>, Error> {
        let display = if focused {
            format!("> {title}")
        } else {
            title.to_owned()
        };
        let mut block = self
            .styled_block(display, focused)?
            .padding(::ratatui::widgets::Padding::uniform(padding));
        if ascii {
            block = block.border_set(ASCII_BORDER);
        }
        Ok(block)
    }
    /// Load the shared candidate palette, distinct from Go's extracted styles.
    pub fn new(theme: Theme, profile: ColorProfile) -> Result<Self, Error> {
        Ok(Self::from_palette(
            TokenDocument::candidate()?.palette(theme, profile)?,
        ))
    }

    pub fn from_palette(palette: Palette) -> Self {
        Self { palette }
    }

    /// Resolve a semantic role without replacing ANSI indices with RGB values.
    pub fn role(&self, name: &str) -> Result<Style, Error> {
        if name.starts_with("syntax.") {
            let style = self.text_on_surface(crate::syntax::palette_role(name), "surface")?;
            let dark_eight = self.palette.style("surface")?.background == crate::Color::Indexed(0)
                && self.palette.style("warning")?.foreground == crate::Color::Indexed(3)
                && self.palette.styles().values().all(|s| {
                    matches!(s.foreground, crate::Color::Indexed(0..=7))
                        && matches!(s.background, crate::Color::Indexed(0..=7))
                });
            if dark_eight {
                let role = name.trim_start_matches("syntax.");
                let accent = matches!(role, "keyword" | "function" | "string" | "parameter");
                let mut style = style
                    .fg(Color::Indexed(if accent { 3 } else { 7 }))
                    .remove_modifier(Modifier::BOLD | Modifier::UNDERLINED | Modifier::ITALIC);
                if matches!(role, "keyword" | "number") {
                    style = style.add_modifier(Modifier::BOLD);
                }
                if matches!(role, "keyword" | "type" | "parameter") {
                    style = style.add_modifier(Modifier::UNDERLINED);
                }
                if matches!(role, "string" | "comment") {
                    style = style.add_modifier(Modifier::ITALIC);
                }
                return Ok(style);
            }
            return Ok(style);
        }
        let alias = match name {
            "grid.range" if !self.palette.styles().contains_key(name) => "selection",
            "grid.edited" => "edited",
            "grid.match" => "warning",
            "grid.header-active" => "grid.header",
            "grid.status" => "header",
            "grid.gutter" | "grid.divider" | "grid.null" | "grid.readonly" | "grid.loading" => {
                "hint"
            }
            "grid.base" | "grid.stripe" | "grid.current-row" => "body",
            _ => name,
        };
        let mut style = self.palette.style(alias)?;
        let bg = match name {
            "grid.stripe" => Some("editor"),
            "grid.current-row" => Some("body"),
            "grid.base" | "grid.gutter" | "grid.divider" | "grid.null" | "grid.readonly"
            | "grid.loading" => Some("surface"),
            _ => None,
        };
        if let Some(role) = bg {
            style.background = self.palette.style(role)?.background;
        }
        if name == "grid.current-row" {
            style.bold = true;
        }
        if matches!(name, "menu.surface" | "menu.selection" | "menu.disabled") {
            // Opaque menu cells replace the underlying panel's text attributes too.
            let opaque = Style::reset().patch(Style::from(style));
            return Ok(
                if name == "menu.disabled"
                    && self.palette.style("menu.surface")?.foreground == style.foreground
                {
                    opaque
                        .remove_modifier(Modifier::BOLD)
                        .add_modifier(Modifier::DIM)
                } else {
                    opaque
                },
            );
        }
        Ok(self.disabled_cue(name, Style::from(style)))
    }

    /// Create a panel border without modifying the host's focus callbacks.
    /// Double borders preserve the focus cue even without color.
    pub fn block<'a>(&self, title: &'a str, focused: bool) -> Result<Block<'a>, Error> {
        self.styled_block(title, focused)
    }
    fn styled_block<'a>(
        &self,
        title: impl Into<::ratatui::text::Line<'a>>,
        focused: bool,
    ) -> Result<Block<'a>, Error> {
        Ok(Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(if focused {
                BorderType::Double
            } else {
                BorderType::Plain
            })
            .style(self.role("surface")?)
            .border_style(self.role(if focused { "focus.border" } else { "hint" })?))
    }
}
