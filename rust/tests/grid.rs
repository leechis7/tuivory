use std::{cell::Cell, rc::Rc};
use tuivory::{
    grid::{Grid, GridColumn, GridRecord, GridSource, MemoryRows},
    interaction::ControlState,
};
struct Virtual {
    calls: Rc<Cell<usize>>,
}
impl GridSource for Virtual {
    fn len(&self) -> usize {
        100000
    }
    fn index_of(&self, id: &str) -> Option<usize> {
        id.strip_prefix("row-")?
            .parse::<usize>()
            .ok()
            .filter(|n| *n < self.len())
    }
    fn row(&self, n: usize) -> GridRecord {
        assert!(n < self.len());
        self.calls.set(self.calls.get() + 1);
        GridRecord {
            id: format!("row-{n}"),
            cells: [
                ("name".into(), format!("한글{n}")),
                ("value".into(), n.to_string()),
            ]
            .into(),
            state: ControlState {
                disabled: n == 1,
                ..Default::default()
            },
        }
    }
}
#[test]
fn virtual_grid_and_requests() {
    let calls = Rc::new(Cell::new(0));
    let mut g = Grid::new(
        vec![
            GridColumn {
                id: "name".into(),
                label: "Name".into(),
                width: 8,
                editable: true,
            },
            GridColumn {
                id: "value".into(),
                label: "Value".into(),
                width: 8,
                editable: false,
            },
        ],
        Box::new(Virtual {
            calls: calls.clone(),
        }),
    )
    .unwrap();
    calls.set(0);
    let lines = g.layout(18, 7);
    assert_eq!(lines.len(), 7);
    assert!(calls.get() <= 10);
    g.handle("down", 7);
    assert_eq!(g.row_id, "row-2");
    g.handle("select", 7);
    assert_eq!(g.handle("copy", 7).text, "한글2");
    assert_eq!(g.handle("activate", 7).kind, "edit");
    g.handle("right", 7);
    assert!(g.handle("activate", 7).kind.is_empty());
    g.handle("last", 7);
    assert_eq!(g.row_id, "row-99999");
    assert!(
        g.layout(8, 4)
            .iter()
            .flat_map(|r| &r.spans)
            .all(|s| s.start + s.width <= 8)
    );
    assert_eq!(g.request_filter("query").text, "query");
    assert_eq!(g.handle("sort", 4).direction, "asc");
    assert!(!g.resize_column("name", 0));
    assert!(g.resize_column("name", 20));
}
#[test]
fn stable_ids_and_empty() {
    let cols = vec![GridColumn {
        id: "n".into(),
        width: 8,
        editable: true,
        ..Default::default()
    }];
    let a = GridRecord {
        id: "a".into(),
        cells: [("n".into(), "A".into())].into(),
        ..Default::default()
    };
    let b = GridRecord {
        id: "b".into(),
        cells: [("n".into(), "B".into())].into(),
        state: ControlState {
            read_only: true,
            ..Default::default()
        },
    };
    let mut g = Grid::new(
        cols,
        Box::new(MemoryRows::new(vec![a.clone(), b.clone()]).unwrap()),
    )
    .unwrap();
    g.focus("b", "n");
    assert!(g.handle("activate", 3).kind.is_empty());
    g.set_source(Box::new(MemoryRows::new(vec![b, a]).unwrap()));
    assert_eq!(g.row_id, "b");
    g.set_source(Box::new(MemoryRows::new(vec![]).unwrap()));
    assert_eq!(g.layout(20, 3).len(), 2);
    assert_eq!(g.handle("sort", 3).kind, "sort");
    assert!(
        MemoryRows::new(vec![
            GridRecord {
                id: "a".into(),
                ..Default::default()
            };
            2
        ])
        .is_err()
    );
}

#[test]
fn options_preserve_raw_ids_range_and_lazy_requests() {
    use tuivory::grid::{GridCellInfo, GridColumnOptions, GridRange, grid_preset};
    let calls = Rc::new(Cell::new(0));
    let mut g = Grid::new(
        vec![
            GridColumn {
                id: "name".into(),
                width: 12,
                editable: true,
                ..Default::default()
            },
            GridColumn {
                id: "value".into(),
                width: 8,
                ..Default::default()
            },
        ],
        Box::new(Virtual {
            calls: calls.clone(),
        }),
    )
    .unwrap();
    g.set_cell_info(|_, _| GridCellInfo {
        display: "formatted".into(),
        has_display: true,
        metadata: "TEXT".into(),
        state: ControlState {
            edited: true,
            ..Default::default()
        },
        ..Default::default()
    });
    let range = GridRange {
        anchor_row: "row-0".into(),
        anchor_column: "name".into(),
        end_row: "row-2".into(),
        end_column: "value".into(),
    };
    assert!(g.select_range(range.clone()));
    g.focus("row-2", "value");
    let before = g.handle("copy_range", 8).text;
    assert_eq!(before, "한글0\t0\n한글1\t1\n한글2\t2");
    for preset in ["data", "simple", "data"] {
        g.set_options(grid_preset(preset).unwrap()).unwrap();
        g.layout(60, 9);
        assert_eq!(g.selected_range(), &range);
        assert_eq!(g.row_id, "row-2");
        assert_eq!(g.column_id, "value");
        assert_eq!(g.handle("copy_range", 8).text, before);
        assert_eq!(g.columns()[0].width, 12);
    }
    let mut o = g.options().clone();
    o.padding = 99;
    assert!(g.set_options(o).is_err());
    assert_eq!(g.options().padding, 1);
    g.set_column_options(
        "name",
        GridColumnOptions {
            auto_fit: true,
            min_width: 4,
            max_width: 20,
            ..Default::default()
        },
    )
    .unwrap();
    calls.set(0);
    g.layout(80, 12);
    assert!(calls.get() <= 13, "viewport reads: {}", calls.get());
    assert!(g.select_range(GridRange {
        end_row: "row-99999".into(),
        ..range
    }));
    calls.set(0);
    assert_eq!(g.handle("copy_range", 12).kind, "copy_request");
    assert!(calls.get() <= 3);
    g.request_filter("old");
    let old = g.revision();
    g.request_filter("new");
    assert!(!g.apply_source(old, Box::new(MemoryRows::new(vec![]).unwrap())));
    assert!(g.apply_source(g.revision(), Box::new(MemoryRows::new(vec![]).unwrap())));
    assert!(!g.apply_source(g.revision(), Box::new(MemoryRows::new(vec![]).unwrap())));
}
#[test]
fn configured_unicode_layouts_and_pointer() {
    use tuivory::grid::{GridCellInfo, GridColumnOptions, grid_preset};
    let mut g = Grid::new(
        vec![
            GridColumn {
                id: "name".into(),
                label: "Name".into(),
                width: 12,
                editable: true,
            },
            GridColumn {
                id: "value".into(),
                label: "Value".into(),
                width: 8,
                editable: true,
            },
        ],
        Box::new(
            MemoryRows::new(
                (0..3)
                    .map(|n| GridRecord {
                        id: format!("r{n}"),
                        cells: [
                            ("name".into(), "한글😀e\u{301} long".into()),
                            ("value".into(), "003".into()),
                        ]
                        .into(),
                        ..Default::default()
                    })
                    .collect(),
            )
            .unwrap(),
        ),
    )
    .unwrap();
    g.set_cell_info(|r, c| GridCellInfo {
        state: ControlState {
            edited: r.id == "r0",
            read_only: c.id == "value",
            ..Default::default()
        },
        numeric: c.id == "value",
        metadata: "TEXT".into(),
        ..Default::default()
    });
    for ascii in [false, true] {
        for density in ["compact", "normal", "comfortable"] {
            let mut o = grid_preset("data").unwrap().with_density(density).unwrap();
            o.ascii = ascii;
            o.horizontal_lines = true;
            o.striped = true;
            g.set_options(o).unwrap();
            for overflow in ["ellipsis", "clip", "scroll"] {
                g.set_column_options(
                    "name",
                    GridColumnOptions {
                        align: "center".into(),
                        overflow: overflow.into(),
                        ..Default::default()
                    },
                )
                .unwrap();
                for w in 0..80 {
                    for h in 0..12 {
                        let lines = g.layout(w, h);
                        assert!(lines.len() <= h);
                        for s in lines.iter().flat_map(|r| &r.spans) {
                            assert!(s.start + s.width <= w);
                            assert!(
                                tuivory::components::cells(&s.text) <= s.width,
                                "{w} {h} {s:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    g.set_options(grid_preset("data").unwrap()).unwrap();
    let geo = g.geometry(60, 8);
    let x = geo.columns[0].start as isize;
    g.pointer("move", x, 2, 60, 8, false);
    assert_eq!(g.row_id, "r0");
    g.pointer("down", x, 1, 60, 8, false);
    g.pointer("move", geo.columns[1].start as isize, 3, 60, 8, false);
    g.pointer("up", 0, 0, 60, 8, false);
    assert_eq!(g.selected_range().end_row, "r2");
    g.pointer("down", x, 1, 60, 8, false);
    g.pointer("up", x, 1, 60, 8, false);
    assert_eq!(g.selection_mode(), "cell");
    g.focus("r0", "value");
    assert!(g.handle("activate", 8).kind.is_empty());
    g.focus("r0", "name");
    assert_eq!(g.handle("activate", 8).kind, "edit");
    assert!(
        g.status_items()
            .iter()
            .any(|s| s.id == "meta" && s.text == "TEXT")
    );
}

#[cfg(feature = "ratatui")]
#[test]
fn rich_grid_backend_output_and_overlay_restoration() {
    use ratatui::{Terminal, backend::TestBackend, layout::Rect, widgets::Paragraph};
    use tuivory::{
        ColorProfile, Theme,
        grid::{GridRange, grid_preset},
        ratatui::{GridWidget, Styles},
    };
    let mut g = Grid::new(
        vec![GridColumn {
            id: "name".into(),
            label: "Name".into(),
            width: 12,
            editable: true,
        }],
        Box::new(
            MemoryRows::new(vec![
                GridRecord {
                    id: "a".into(),
                    cells: [("name".into(), "한글😀e\u{301}".into())].into(),
                    ..Default::default()
                },
                GridRecord {
                    id: "b".into(),
                    cells: [("name".into(), "B".into())].into(),
                    ..Default::default()
                },
            ])
            .unwrap(),
        ),
    )
    .unwrap();
    assert!(g.select_range(GridRange {
        anchor_row: "a".into(),
        anchor_column: "name".into(),
        end_row: "b".into(),
        end_column: "name".into(),
    }));
    assert!(g.focus("a", "name"));
    for theme in [Theme::Dark, Theme::Light, Theme::Blackwhite] {
        for profile in [
            ColorProfile::Ansi8,
            ColorProfile::Ansi16,
            ColorProfile::Indexed256,
            ColorProfile::Truecolor,
        ] {
            for ascii in [false, true] {
                let styles = Styles::new(theme, profile).unwrap();
                let mut o = grid_preset("data").unwrap();
                o.ascii = ascii;
                g.set_options(o).unwrap();
                let area = Rect::new(3, 2, 24, 7);
                let mut terminal = Terminal::new(TestBackend::new(32, 12)).unwrap();
                let draw = |f: &mut ratatui::Frame<'_>, overlay: bool| {
                    for y in 0..12 {
                        f.render_widget(Paragraph::new("界".repeat(16)), Rect::new(0, y, 32, 1));
                    }
                    f.render_widget(
                        GridWidget {
                            model: &g,
                            styles: &styles,
                            focused: true,
                        },
                        area,
                    );
                    if overlay {
                        f.render_widget(Paragraph::new("overlay"), Rect::new(4, 3, 10, 2));
                    }
                };
                terminal.draw(|f| draw(f, false)).unwrap();
                let before = terminal.backend().buffer().clone();
                let header = styles.role("grid.header").unwrap();
                for x in area.x..area.right() {
                    assert_eq!(Some(before[(x, area.y)].fg), header.fg);
                    assert_eq!(Some(before[(x, area.y)].bg), header.bg);
                }
                assert_ne!(Some(before[(area.x, area.y + 1)].bg), header.bg);
                let geo = g.geometry(24, 7);
                let active = styles.role("grid.active").unwrap();
                assert_eq!(
                    Some(before[(area.x + geo.columns[0].start as u16, 3)].bg),
                    active.bg
                );
                if profile == ColorProfile::Ansi8 && theme != Theme::Blackwhite {
                    let x = area.x + geo.columns[0].start as u16;
                    assert_eq!(before[(x, 3)].bg, ratatui::style::Color::Indexed(4));
                    assert_eq!(before[(x, 4)].bg, ratatui::style::Color::Indexed(6));
                }
                for y in [2, 3] {
                    for x in area.x..area.right() {
                        assert!(
                            !before[(x, y)]
                                .modifier
                                .contains(ratatui::style::Modifier::UNDERLINED)
                        );
                    }
                }
                let x = area.x + g.geometry(24, 7).gutter as u16 - 1;
                assert_eq!(before[(x, 2)].symbol(), if ascii { "|" } else { "│" });
                assert_eq!(before[(2, 2)].symbol(), " ");
                terminal.draw(|f| draw(f, true)).unwrap();
                terminal.draw(|f| draw(f, false)).unwrap();
                // TestBackend may retain hidden continuation cells after wide glyphs.
                // Compare terminal-visible leaders/styles, including repaired outside edges.
                let after = terminal.backend().buffer();
                for y in 0..12 {
                    let mut x = 0;
                    while x < 32 {
                        assert_eq!(
                            after[(x, y)],
                            before[(x, y)],
                            "{theme:?}/{profile:?} ({x},{y})"
                        );
                        x += (tuivory::components::cells(before[(x, y)].symbol()) as u16).max(1);
                    }
                }
            }
        }
    }
}
#[test]
fn viewport_does_not_jump_when_moving_up() {
    let mut g = Grid::new(
        vec![GridColumn {
            id: "name".into(),
            width: 12,
            ..Default::default()
        }],
        Box::new(Virtual {
            calls: Rc::new(Cell::new(0)),
        }),
    )
    .unwrap();
    g.set_options(
        tuivory::grid::grid_preset("data")
            .unwrap()
            .with_density("comfortable")
            .unwrap(),
    )
    .unwrap();
    g.layout(40, 12);
    g.handle("page_down", 12);
    assert_eq!(g.row_id, "row-5");
    g.handle("last", 12);
    let before = g.geometry(40, 12).top;
    g.handle("up", 12);
    assert_eq!(g.geometry(40, 12).top, before);
}

#[cfg(feature = "ratatui")]
#[test]
fn row_draft_survives_source_reorder_without_changing_copy_or_focus() {
    use ratatui::{Terminal, backend::TestBackend, style::Modifier};
    use tuivory::{
        ColorProfile, Theme,
        grid::{GridRowDraft, grid_preset},
        ratatui::{GridWidget, Styles},
    };
    let record = |id: &str| GridRecord {
        id: id.into(),
        cells: [("name".into(), format!("raw {id}"))].into(),
        ..Default::default()
    };
    let source = |ids: &[&str]| {
        Box::new(MemoryRows::new(ids.iter().map(|id| record(id)).collect()).unwrap())
    };
    let mut grid = Grid::new(
        vec![GridColumn {
            id: "name".into(),
            label: "Name".into(),
            width: 12,
            editable: true,
        }],
        source(&["a", "b", "c"]),
    )
    .unwrap();
    let mut options = grid_preset("data").unwrap();
    grid.set_options(options.clone()).unwrap();
    grid.set_row_edited(|r| r.id == "a");
    grid.set_row_draft(
        |id| match id {
            "a" => GridRowDraft::Added,
            "b" => GridRowDraft::Deleted,
            "c" => GridRowDraft::Modified,
            _ => GridRowDraft::Normal,
        },
        true,
    );
    let styles = Styles::new(Theme::Blackwhite, ColorProfile::Ansi8).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    let mut draw = |grid: &Grid| {
        terminal
            .draw(|f| {
                let area = f.area();
                f.render_widget(
                    GridWidget {
                        model: grid,
                        styles: &styles,
                        focused: true,
                    },
                    area,
                );
            })
            .unwrap();
        terminal.backend().buffer().clone()
    };
    let gutter = grid.geometry(40, 8).gutter as u16;
    let first = grid.geometry(40, 8).columns[0].start as u16;
    let mark = |buffer: &ratatui::buffer::Buffer, y, want| {
        assert!((0..gutter).any(|x| buffer[(x, y)].symbol() == want))
    };
    let frame = draw(&grid);
    mark(&frame, 1, "+");
    mark(&frame, 2, "−");
    mark(&frame, 3, "*");
    assert!(frame[(first, 2)].modifier.contains(Modifier::DIM));
    assert!(grid.focus("b", "name"));
    assert!(!draw(&grid)[(first, 2)].modifier.contains(Modifier::DIM));
    assert_eq!(grid.handle("copy_cell", 8).text, "raw b");
    grid.set_source(source(&["b", "a"]));
    mark(&draw(&grid), 1, "−");
    options.ascii = true;
    grid.set_options(options).unwrap();
    let mut tiny = Terminal::new(TestBackend::new(1, 5)).unwrap();
    tiny.draw(|f| {
        let area = f.area();
        f.render_widget(
            GridWidget {
                model: &grid,
                styles: &styles,
                focused: true,
            },
            area,
        );
    })
    .unwrap();
    assert_eq!(tiny.backend().buffer()[(0, 1)].symbol(), "-");
    grid.clear_row_draft();
    let frame = draw(&grid);
    mark(&frame, 2, "*");
    assert!((0..gutter).all(|x| frame[(x, 1)].symbol() != "-"));
}

#[cfg(feature = "ratatui")]
#[test]
fn shared_grid_display_states() {
    use ratatui::{Terminal, backend::TestBackend};
    use tuivory::{
        ColorProfile, Theme,
        grid::{GridCellInfo, GridRange, grid_preset},
        ratatui::{GridWidget, Styles},
    };
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("data/grid-work-cases.json")).unwrap();
    let ids = ["a", "b", "c", "d"];
    for theme in [Theme::Dark, Theme::Light, Theme::Blackwhite] {
        for profile in [
            ColorProfile::Ansi8,
            ColorProfile::Ansi16,
            ColorProfile::Indexed256,
            ColorProfile::Truecolor,
        ] {
            let cols = ids
                .iter()
                .map(|id| GridColumn {
                    id: id.to_string(),
                    label: id.to_string(),
                    width: 7,
                    ..Default::default()
                })
                .collect();
            let row = GridRecord {
                id: "r".into(),
                cells: ids
                    .iter()
                    .map(|id| {
                        (
                            id.to_string(),
                            fixture["display_values"][id].as_str().unwrap().into(),
                        )
                    })
                    .collect(),
                state: ControlState {
                    edited: true,
                    ..Default::default()
                },
            };
            let mut grid = Grid::new(cols, Box::new(MemoryRows::new(vec![row]).unwrap())).unwrap();
            let mut opts = grid_preset("data").unwrap();
            opts.show_cell_markers = false;
            grid.set_options(opts).unwrap();
            grid.set_cell_info(|_, c| GridCellInfo {
                state: ControlState {
                    edited: c.id == "d",
                    ..Default::default()
                },
                ..Default::default()
            });
            let styles = Styles::new(theme, profile).unwrap();
            let mut term = Terminal::new(TestBackend::new(64, 4)).unwrap();
            for step in fixture["display_steps"].as_array().unwrap() {
                if step["focus"] == "b"
                    && styles.role("grid.active").unwrap().bg
                        == styles.role("grid.range").unwrap().bg
                {
                    // The data preset also reserves '>' for the current cell.
                    let mut opts = grid.options().clone();
                    opts.show_cell_markers = true;
                    grid.set_options(opts).unwrap();
                }
                if step["range_ab"].as_bool().unwrap() {
                    grid.select_range(GridRange {
                        anchor_row: "r".into(),
                        anchor_column: "a".into(),
                        end_row: "r".into(),
                        end_column: "b".into(),
                    });
                }
                assert!(grid.focus("r", step["focus"].as_str().unwrap()));
                term.draw(|f| {
                    f.render_widget(
                        GridWidget {
                            model: &grid,
                            styles: &styles,
                            focused: true,
                        },
                        f.area(),
                    )
                })
                .unwrap();
                let buf = term.backend().buffer();
                let geo = grid.geometry(64, 4);
                let read = |x: usize, w: usize| {
                    (x..x + w)
                        .map(|i| buf[(i as u16, 1)].symbol())
                        .collect::<String>()
                        .trim()
                        .to_owned()
                };
                assert!(read(0, geo.gutter).contains('*'));
                for (i, span) in geo.columns.iter().enumerate() {
                    let role = step["roles"][i].as_str().unwrap();
                    let background = styles.role(role).unwrap().bg;
                    let mut want = String::new();
                    if role == "grid.active" && background == styles.role("grid.range").unwrap().bg
                    {
                        want.push('>');
                    }
                    if span.id == "d" {
                        want.push_str("* ");
                    }
                    want.push_str(fixture["display_values"][&span.id].as_str().unwrap());
                    assert_eq!(
                        read(span.start, span.width),
                        want,
                        "{theme:?}/{profile:?} {step}"
                    );
                    assert_eq!(Some(buf[(span.start as u16, 1)].bg), background);
                }
            }
            if theme == Theme::Blackwhite && profile == ColorProfile::Ansi8 {
                let width = grid.geometry(64, 4).gutter as u16 + 1;
                let mut tiny = Terminal::new(TestBackend::new(width, 4)).unwrap();
                for step in fixture["one_cell_steps"].as_array().unwrap() {
                    assert!(grid.focus("r", step["focus"].as_str().unwrap()));
                    tiny.draw(|f| {
                        f.render_widget(
                            GridWidget {
                                model: &grid,
                                styles: &styles,
                                focused: true,
                            },
                            f.area(),
                        )
                    })
                    .unwrap();
                    assert_eq!(
                        tiny.backend().buffer()[(width - 1, 1)].symbol(),
                        step["mark"].as_str().unwrap()
                    );
                }
            }
            assert_eq!(grid.handle("copy_range", 4).text, "A\tB");
        }
    }
}
