use serde::Deserialize;
use tuivory::{
    layout::CellRect,
    menu::{Menu, MenuItem, menu_placement},
};
#[derive(Deserialize)]
struct Fixture {
    items: Vec<MenuItem>,
    scenarios: Vec<Scenario>,
}
#[derive(Deserialize)]
struct Scenario {
    root: String,
    caller: String,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
struct Step {
    action: String,
    #[serde(default)]
    value: String,
    event: String,
    id: String,
    #[serde(default)]
    focus: String,
    #[serde(default)]
    path: Vec<String>,
    #[serde(default)]
    closed: bool,
}
fn fixture() -> Fixture {
    serde_json::from_str(include_str!("data/menu-cases.json")).unwrap()
}
#[test]
fn shared_navigation() {
    let f = fixture();
    for s in f.scenarios {
        let mut m = Menu::new(f.items.clone()).unwrap();
        assert_eq!(m.open(&s.root, &s.caller).unwrap().kind, "open");
        for step in s.steps {
            let e = m.handle(&step.action, &step.value, 5).unwrap();
            assert_eq!(
                (e.kind.as_str(), e.id.as_str(), e.return_id.as_str()),
                (step.event.as_str(), step.id.as_str(), s.caller.as_str())
            );
            assert_ne!(m.opened(), step.closed);
            if !step.closed {
                assert_eq!(m.focused_id(), step.focus);
                assert_eq!(m.path(), &step.path);
            }
        }
    }
}
#[test]
fn validation_and_updates() {
    let items = fixture().items;
    let mut m = Menu::new(items.clone()).unwrap();
    m.open("file", "origin");
    m.handle("next", "", 4);
    m.handle("activate", "", 4);
    m.handle("next", "", 4);
    let before = m.path().to_vec();
    let mut bad = items.clone();
    bad.push(items[0].clone());
    assert!(m.set_items(bad).is_err());
    assert_eq!(m.path(), &before);
    m.set_items(items.clone()).unwrap();
    assert_eq!(m.focused_id(), "deep");
    let mut changed = items;
    changed[4].disabled = true;
    let e = m.set_items(changed).unwrap().unwrap();
    assert_eq!(e.kind, "close");
    assert_eq!(e.return_id, "origin");
    assert!(!m.opened());
    for items in [
        vec![MenuItem {
            id: "@back".into(),
            ..Default::default()
        }],
        vec![
            MenuItem {
                id: "a".into(),
                parent: "b".into(),
                ..Default::default()
            },
            MenuItem {
                id: "b".into(),
                parent: "a".into(),
                ..Default::default()
            },
        ],
        vec![MenuItem {
            id: "a".into(),
            parent: "missing".into(),
            ..Default::default()
        }],
        vec![
            MenuItem {
                id: "a".into(),
                mnemonic: "f".into(),
                ..Default::default()
            },
            MenuItem {
                id: "b".into(),
                mnemonic: "F".into(),
                ..Default::default()
            },
        ],
        vec![
            MenuItem {
                id: "a".into(),
                separator: true,
                ..Default::default()
            },
            MenuItem {
                id: "b".into(),
                parent: "a".into(),
                ..Default::default()
            },
        ],
    ] {
        assert!(Menu::new(items).is_err())
    }
    let mut m = Menu::new(vec![
        MenuItem {
            id: "g".into(),
            ..Default::default()
        },
        MenuItem {
            id: "a".into(),
            parent: "g".into(),
            disabled: true,
            ..Default::default()
        },
    ])
    .unwrap();
    m.open("g", "origin");
    assert!(m.handle("activate", "", 5).is_none());
    assert!(m.handle("right", "", 5).is_none());
}
#[test]
fn literal_layout_and_geometry() {
    let mut items = fixture().items;
    items[1].secondary = "[red] literal 界".into();
    items[1].icon = "◆".into();
    items[1].ascii_icon = "*".into();
    let mut m = Menu::new(items).unwrap();
    m.open("file", "origin");
    for ascii in [false, true] {
        for w in 0..90 {
            for h in 0..12 {
                let out = m.layout(w, h, ascii);
                assert!(out.len() <= h);
                for l in out {
                    assert!(tuivory::components::cells(&l.text) <= w);
                    for s in l.spans {
                        assert!(s.start + s.width <= w);
                        assert!(tuivory::components::cells(&s.text) <= s.width);
                    }
                }
                for c in m.bar_layout(w).cells {
                    assert!(c.start + c.width <= w);
                    assert!(tuivory::components::cells(&c.text) <= c.width);
                }
            }
        }
    }
    for w in 0..80 {
        for h in 0..20 {
            let r = menu_placement(
                CellRect {
                    x: 70,
                    y: 18,
                    width: 1,
                    height: 1,
                },
                CellRect {
                    x: 0,
                    y: 0,
                    width: w,
                    height: h,
                },
                40,
                20,
            );
            assert!(r.x + r.width <= w);
            assert!(r.y + r.height <= h);
        }
    }
    m.open("recent", "origin");
    m.focus("deep");
    assert!(m.click("off").is_none());
    assert!(m.click("line").is_none());
    assert_eq!(m.click("@back").unwrap().kind, "back");
    assert_eq!(m.focused_id(), "recent");
}
#[cfg(feature = "ratatui")]
#[test]
#[allow(deprecated)] // Compare legacy focus=true literals with the new constructor.
fn twelve_palettes_and_overlay_output() {
    use ratatui::{Terminal, backend::TestBackend, layout::Rect, widgets::Paragraph};
    use tuivory::{
        ColorProfile, Theme,
        ratatui::{MenuPopupWidget, Styles},
    };
    for theme in [Theme::Dark, Theme::Light, Theme::Blackwhite] {
        for profile in [
            ColorProfile::Ansi8,
            ColorProfile::Ansi16,
            ColorProfile::Indexed256,
            ColorProfile::Truecolor,
        ] {
            for ascii in [false, true] {
                let styles = Styles::new(theme, profile).unwrap();
                let mut m = Menu::new(fixture().items).unwrap();
                m.open("file", "origin");
                let mut terminal = Terminal::new(TestBackend::new(40, 12)).unwrap();
                terminal
                    .draw(|f| {
                        f.render_widget(Paragraph::new("界".repeat(20)), Rect::new(0, 2, 40, 1));
                        f.render_widget(
                            MenuPopupWidget {
                                model: &mut m,
                                styles: &styles,
                                title: "Menu",
                                padding: 1,
                                ascii,
                                focused: true,
                            },
                            Rect::new(3, 1, 32, 8),
                        );
                    })
                    .unwrap();
                assert_eq!(terminal.backend().buffer()[(0, 2)].symbol(), "界");
                assert_eq!(terminal.backend().buffer()[(2, 2)].symbol(), " ");
                assert_eq!(terminal.backend().buffer()[(35, 2)].symbol(), " ");
                assert_eq!(terminal.backend().buffer()[(38, 2)].symbol(), "界");
                let active = &terminal.backend().buffer()[(5, 3)];
                assert_eq!(active.symbol(), ">");
                let selection = styles.role("menu.selection").unwrap();
                assert_eq!(Some(active.fg), selection.fg);
                assert_eq!(Some(active.bg), selection.bg);
                assert!(
                    !active
                        .modifier
                        .contains(ratatui::style::Modifier::UNDERLINED)
                );
                assert_eq!(
                    terminal.backend().buffer()[(3, 1)].symbol(),
                    if ascii { "+" } else { "╔" }
                );
                let title = (3..35)
                    .map(|x| terminal.backend().buffer()[(x, 1)].symbol())
                    .collect::<String>();
                assert_eq!(title.matches("Menu").count(), 1, "{title}");
                assert!(
                    !title.contains('>'),
                    "menu title must not show focus: {title}"
                );
                let focused_buffer = terminal.backend().buffer().clone();
                terminal
                    .draw(|f| {
                        f.render_widget(Paragraph::new("界".repeat(20)), Rect::new(0, 2, 40, 1));
                        f.render_widget(
                            MenuPopupWidget::new(&mut m, &styles, "Menu")
                                .ascii(ascii)
                                .padding(1),
                            Rect::new(3, 1, 32, 8),
                        );
                    })
                    .unwrap();
                assert_eq!(
                    terminal.backend().buffer(),
                    &focused_buffer,
                    "menu visuals must not depend on input focus"
                );
                assert_eq!(m.return_id(), "origin");
                assert_eq!(m.focused_id(), "new");
            }
        }
    }
}
#[test]
fn empty_depth_and_count_limits() {
    let mut m = Menu::new(vec![]).unwrap();
    m.open("", "editor");
    m.empty_label = "비어 있는 메뉴 항목 안내".into();
    let (w, h) = m.content_size();
    assert_eq!(w, tuivory::components::cells(&m.empty_label));
    assert_eq!(h, 1);
    assert_eq!(m.layout(20, h, false).len(), 1);
    assert!(m.handle("activate", "", h).is_none());
    m.set_items(vec![MenuItem {
        id: "divider".into(),
        separator: true,
        ..Default::default()
    }])
    .unwrap();
    assert_eq!(m.content_size(), (12, 1));
    assert_eq!(m.layout(12, 1, false)[0].value, "@separator");
    let mut items = vec![];
    let mut parent = String::new();
    for n in 0..32 {
        let id = n.to_string();
        items.push(MenuItem {
            id: id.clone(),
            parent,
            ..Default::default()
        });
        parent = id;
    }
    assert!(Menu::new(items.clone()).is_ok());
    items.push(MenuItem {
        id: "too-deep".into(),
        parent,
        ..Default::default()
    });
    assert!(Menu::new(items).is_err());
    let mut many = (0..10000)
        .map(|n| MenuItem {
            id: format!("item-{n}"),
            ..Default::default()
        })
        .collect::<Vec<_>>();
    assert!(Menu::new(many.clone()).is_ok());
    many.push(MenuItem {
        id: "item-10000".into(),
        ..Default::default()
    });
    assert!(Menu::new(many).is_err());
}

#[test]
fn mnemonic_width_matches_bar_hits_popup_anchors_and_nested_context() {
    use tuivory::components::cells;
    let source = CellRect {
        x: 28,
        y: 11,
        width: 2,
        height: 1,
    };
    for (name, edit, open) in [("파일", "편집", "열기"), ("File", "Edit", "Open")] {
        let root = if name.is_ascii() {
            name.into()
        } else {
            format!("{name}(F)")
        };
        let mut items = fixture().items;
        items[0].label = name.into();
        items[1].label = open.into();
        items[8].label = format!("{edit} 한글界😀{edit}{edit}{edit}{edit}{edit}{edit}");
        let mut m = Menu::new(items).unwrap();
        for width in [80, 9, 80] {
            let bar = CellRect {
                x: 3,
                y: 2,
                width,
                height: 1,
            };
            m.open("file", "editor");
            let bar_cells = m.bar_layout(width).cells;
            let first = &bar_cells[0];
            assert_eq!(
                first.width,
                if width == 80 {
                    cells(&root) + 2
                } else {
                    cells(&root)
                }
            );
            if width == 80 {
                assert_eq!(first.text, format!(" {root} "));
                let next = &bar_cells[1];
                assert_eq!(next.start, first.start + first.width);
                assert_eq!(m.bar_click(next.start, width).unwrap().id, next.id);
                m.open("edit", "editor");
                assert_eq!(m.popup_anchor(bar, source).x, bar.x + next.start);
            }
            let hit = m.bar_click(first.start + first.width - 1, width).unwrap();
            assert_eq!(hit.id, "file");
            m.open(&hit.id, "editor");
            let anchor = m.popup_anchor(bar, source);
            assert_eq!((anchor.x, anchor.width), (bar.x + first.start, first.width));
            assert_eq!(
                menu_placement(
                    anchor,
                    CellRect {
                        width: 80,
                        height: 20,
                        ..Default::default()
                    },
                    20,
                    6
                )
                .y,
                bar.y + 1
            );
            assert!(m.focus("new"));
            let (w, h) = m.content_size();
            let rows = m.layout(w, h, false);
            let row = &rows[0];
            let row_label = if open.is_ascii() {
                format!("> {open}")
            } else {
                format!("> {open}(N)")
            };
            assert_eq!(row.spans[0].text, row_label);
            assert_eq!(row.spans[1].text, " Ctrl+N");
            assert_eq!(row.spans[1].start + cells(&row.spans[1].text), w);
            let nested = m.click("recent").unwrap();
            assert_eq!(nested.kind, "open");
            assert_eq!(m.popup_anchor(bar, source), anchor);
            assert_eq!(m.close().unwrap().return_id, "editor");

            m.open("", "source-cell");
            assert_eq!(m.popup_anchor(bar, source), source);
            m.click("file").unwrap();
            assert_eq!(m.popup_anchor(bar, source), source);
            assert!(m.click("off").is_none());
            assert_ne!(m.focused_id(), "off");
            m.click("recent").unwrap();
            assert_eq!(m.popup_anchor(bar, source), source);
            let e = m.click("a").unwrap();
            assert_eq!(
                (e.kind.as_str(), e.return_id.as_str()),
                ("activate", "source-cell")
            );
        }
    }
}

#[cfg(feature = "ratatui")]
#[test]
fn menu_uses_opaque_roles_and_its_own_border_on_the_terminal_buffer() {
    use ratatui::{
        Terminal,
        backend::TestBackend,
        layout::Rect,
        style::{Modifier, Style},
        widgets::Paragraph,
    };
    use tuivory::{
        ColorProfile, Theme,
        menu::MenuPopupBorder,
        ratatui::{MenuBarWidget, MenuPopupWidget, Styles},
    };
    for theme in [Theme::Dark, Theme::Light, Theme::Blackwhite] {
        for profile in [
            ColorProfile::Ansi8,
            ColorProfile::Ansi16,
            ColorProfile::Indexed256,
            ColorProfile::Truecolor,
        ] {
            let styles = Styles::new(theme, profile).unwrap();
            let surface = styles.role("menu.surface").unwrap();
            let selected = styles.role("menu.selection").unwrap();
            let disabled = styles.role("menu.disabled").unwrap();
            assert_ne!(surface.bg, styles.role("surface").unwrap().bg);
            assert_ne!(surface.bg, selected.bg);
            assert_ne!(surface, disabled);
            for (label, new, unavailable, recent, edit, title) in [
                (
                    "파일",
                    "신규",
                    "사용 불가",
                    "최근",
                    "편집",
                    "[목록] 아주 긴 제목 界😀".repeat(3),
                ),
                (
                    "File",
                    "New",
                    "Unavailable",
                    "Recent",
                    "Edit",
                    "[Menu] very long title".repeat(3),
                ),
            ] {
                let mut items = fixture().items;
                items[0].label = label.into();
                items[1].label = new.into();
                items[3].label = unavailable.into();
                items[4].label = recent.into();
                items[8].label = edit.into();
                items.push(MenuItem {
                    id: "off-root".into(),
                    label: unavailable.into(),
                    disabled: true,
                    ..Default::default()
                });
                let mut m = Menu::new(items).unwrap();
                m.open("file", "editor");
                let inactive = m.bar_layout(40).cells.last().unwrap().start;
                assert!(m.bar_click(inactive, 40).is_none());
                assert_eq!(m.bar_focused_id(), "file");
                for ascii in [false, true] {
                    for border in [MenuPopupBorder::Single, MenuPopupBorder::Double] {
                        m.popup_border = border;
                        let mut term = Terminal::new(TestBackend::new(40, 12)).unwrap();
                        for width in [26, 8, 26] {
                            let area = Rect::new(3, 1, width, 10);
                            term.draw(|f| {
                                let underlying = Style::default()
                                    .add_modifier(Modifier::UNDERLINED | Modifier::REVERSED);
                                for y in 0..12 {
                                    f.render_widget(
                                        Paragraph::new("界".repeat(20)).style(underlying),
                                        Rect::new(0, y, 40, 1),
                                    );
                                }
                                f.render_widget(
                                    MenuBarWidget::new(&mut m, &styles),
                                    Rect::new(0, 0, 40, 1),
                                );
                                f.render_widget(
                                    MenuPopupWidget::new(&mut m, &styles, &title).ascii(ascii),
                                    area,
                                );
                            })
                            .unwrap();
                            let buf = term.backend().buffer();
                            let corners = match (ascii, border) {
                                (true, _) => ["+", "+", "+", "+"],
                                (false, MenuPopupBorder::Double) => ["╔", "╗", "╚", "╝"],
                                (false, MenuPopupBorder::Single) => ["┌", "┐", "└", "┘"],
                            };
                            let right = area.right() - 1;
                            let bottom = area.bottom() - 1;
                            assert_eq!(
                                [
                                    buf[(3, 1)].symbol(),
                                    buf[(right, 1)].symbol(),
                                    buf[(3, bottom)].symbol(),
                                    buf[(right, bottom)].symbol()
                                ],
                                corners
                            );
                            assert_eq!(buf[(4, 1)].symbol(), "[");
                            assert!((4..right).any(|x| buf[(x, 1)].symbol() == "~"));
                            for x in [2, area.right()] {
                                assert_eq!(buf[(x, 2)].symbol(), " ");
                            }
                            for (p, style) in [
                                ((39, 0), surface),
                                ((inactive as u16, 0), disabled),
                                ((1, 0), selected),
                                ((3, 2), surface),
                                ((4, 2), surface),
                                ((5, 3), selected),
                                ((5, 4), surface),
                                ((5, 5), disabled),
                                ((5, 6), surface),
                                ((5, 8), surface),
                            ] {
                                let cell = &buf[p];
                                assert_eq!(
                                    (Some(cell.fg), Some(cell.bg), cell.modifier),
                                    (style.fg, style.bg, style.add_modifier),
                                    "{p:?} {theme:?}/{profile:?}"
                                );
                            }
                            // A terminal displays each wide grapheme from its leading cell.
                            // TestBackend can retain an earlier symbol in the hidden second cell.
                            let visible = |mut x: u16, end: u16, y: u16| {
                                let mut text = String::new();
                                while x < end {
                                    let symbol = buf[(x, y)].symbol();
                                    text.push_str(symbol);
                                    x += tuivory::components::cells(symbol).max(1) as u16;
                                }
                                text
                            };
                            let en = label.is_ascii();
                            let root = if en {
                                label.into()
                            } else {
                                format!("{label}(F)")
                            };
                            assert!(visible(1, 16, 0).starts_with(&format!(" {root} ")));
                            assert_eq!(buf[(2, 0)].modifier.contains(Modifier::UNDERLINED), en);
                            assert!(!buf[(3, 0)].modifier.contains(Modifier::UNDERLINED));
                            if width == 26 {
                                let row = visible(5, right - 1, 3);
                                let name = if en { new.into() } else { format!("{new}(N)") };
                                assert!(row.starts_with(&format!("> {name}")));
                                assert_eq!(buf[(7, 3)].modifier.contains(Modifier::UNDERLINED), en);
                                assert!(row.ends_with(" Ctrl+N"));
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn legacy_palette_supplies_menu_role_defaults() {
    use tuivory::{CANDIDATE_JSON, ColorProfile, Theme, TokenDocument};
    let mut json: serde_json::Value = serde_json::from_str(CANDIDATE_JSON).unwrap();
    json["roles"]
        .as_array_mut()
        .unwrap()
        .retain(|role| !role.as_str().unwrap().starts_with("menu."));
    for palette in json["palettes"].as_object_mut().unwrap().values_mut() {
        palette
            .as_object_mut()
            .unwrap()
            .retain(|role, _| !role.starts_with("menu."));
    }
    let palette = TokenDocument::from_json(&json.to_string())
        .unwrap()
        .palette(Theme::Dark, ColorProfile::Ansi8)
        .unwrap();
    assert_eq!(
        palette.style("menu.surface").unwrap(),
        palette.style("surface").unwrap()
    );
    assert_eq!(
        palette.style("menu.selection").unwrap(),
        palette.style("selection").unwrap()
    );
    let disabled = palette.style("menu.disabled").unwrap();
    assert_eq!(
        disabled.foreground,
        palette.style("disabled").unwrap().foreground
    );
    assert_eq!(
        disabled.background,
        palette.style("menu.surface").unwrap().background
    );
}

#[test]
fn compact_bar_and_overflow_offer_whole_labels() {
    let mut menu = Menu::new(vec![
        MenuItem {
            id: "file".into(),
            label: "File".into(),
            mnemonic: "f".into(),
            ..Default::default()
        },
        MenuItem {
            id: "edit".into(),
            label: "편집".into(),
            mnemonic: "e".into(),
            ..Default::default()
        },
        MenuItem {
            id: "off".into(),
            label: "Unavailable".into(),
            disabled: true,
            ..Default::default()
        },
    ])
    .unwrap();
    let full = menu.bar_layout(40);
    let compact = menu.bar_layout(24);
    assert_eq!(compact.cells.len(), full.cells.len());
    assert_eq!(compact.cells[1].text, "편집(E)");
    assert_eq!(compact.cells[1].start, compact.cells[0].width + 1);
    assert!(menu.bar_click(compact.cells[0].width, 24).is_none());
    let narrow = menu.bar_layout(9);
    assert_eq!(narrow.cells.len(), 1);
    assert!(narrow.next);
    assert_eq!(menu.bar_click(8, 9).unwrap().id, "@overflow");
    assert_eq!(menu.handle_bar("overflow", "").unwrap().id, "@overflow");
    menu.open("@overflow", "editor");
    assert!(menu.overflow_opened());
    assert!(!menu.focus("file") && !menu.focus("off"));
    assert_eq!(menu.focused_id(), "edit");
    assert_eq!(menu.handle("activate", "", 5).unwrap().return_id, "editor");
    assert!(menu.bar_layout(1).next);
    assert_eq!(menu.bar_click(0, 1).unwrap().id, "@overflow");
    assert!(!menu.bar_layout(40).next);
}
