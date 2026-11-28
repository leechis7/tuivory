package tuivory_test

import (
	"encoding/json"
	"os"
	"reflect"
	"strings"
	"testing"

	ui "github.com/leechis7/tuivory/go"
	tcell "github.com/leechis7/tuivory/go/terminal"
	tview "github.com/leechis7/tuivory/go/ui"
	"github.com/rivo/uniseg"
)

func optionGrid(t *testing.T) *ui.Grid {
	t.Helper()
	rows, err := ui.NewMemoryRows([]ui.GridRecord{
		{ID: "a", Cells: map[string]string{"name": "한글😀e\u0301 long", "value": "1\t2"}},
		{ID: "b", Cells: map[string]string{"name": "B\n\"C", "value": ""}},
		{ID: "c", Cells: map[string]string{"name": "C", "value": "003"}},
	})
	if err != nil {
		t.Fatal(err)
	}
	g, err := ui.NewGrid([]ui.GridColumn{{ID: "name", Label: "Name", Width: 12, Editable: true}, {ID: "value", Label: "Value", Width: 8, Editable: true}}, rows)
	if err != nil {
		t.Fatal(err)
	}
	return g
}
func TestGridOptionsPreserveStateAndRawValues(t *testing.T) {
	g := optionGrid(t)
	r := ui.GridRange{AnchorRow: "a", AnchorColumn: "name", EndRow: "b", EndColumn: "value"}
	if !g.SelectRange(r) || !g.Focus("b", "value") {
		t.Fatal("setup")
	}
	g.Top = 1
	g.Left = 1
	g.SetCellInfo(func(r ui.GridRecord, c ui.GridColumn) ui.GridCellInfo {
		return ui.GridCellInfo{Display: "formatted", HasDisplay: true, State: ui.ControlState{Edited: true}, Metadata: "TEXT"}
	})
	before := g.Handle("copy_range", 4).Text
	if before != "한글😀e\u0301 long\t\"1\t2\"\n\"B\n\"\"C\"\t" {
		t.Fatalf("raw TSV: %q", before)
	}
	widths := g.Columns()
	for _, preset := range []string{"data", "simple", "data"} {
		o, _ := ui.GridPreset(preset)
		if err := g.SetOptions(o); err != nil {
			t.Fatal(err)
		}
		g.Layout(40, 5)
		if g.RowID != "b" || g.ColumnID != "value" || g.SelectedRange() != r || g.Top != 1 || g.Left != 1 || !reflect.DeepEqual(g.Columns(), widths) {
			t.Fatal("style change lost state")
		}
		if got := g.Handle("copy_range", 4).Text; got != before {
			t.Fatalf("copy mutated %q", got)
		}
	}
	o := g.Options()
	o.Padding = 99
	if g.SetOptions(o) == nil || g.Options().Padding == 99 {
		t.Fatal("non-atomic validation")
	}
	o = g.Options()
	o.StatusFields = []string{}
	if err := g.SetOptions(o); err != nil || len(g.StatusItems()) != 0 {
		t.Fatal("empty status list should hide all fields")
	}
}
func TestGridVisibleAutoFitAndLargeCopy(t *testing.T) {
	source := &virtualRows{}
	g, _ := ui.NewGrid([]ui.GridColumn{{ID: "name", Width: 8}, {ID: "value", Width: 8}}, source)
	o, _ := ui.GridPreset("data")
	o.HorizontalLines = true
	o.Striped = true
	if err := g.SetOptions(o); err != nil {
		t.Fatal(err)
	}
	if err := g.SetColumnOptions("name", ui.GridColumnOptions{AutoFit: true, MinWidth: 4, MaxWidth: 20, Expand: 1}); err != nil {
		t.Fatal(err)
	}
	source.calls = 0
	g.Layout(80, 12)
	if source.calls > 12 {
		t.Fatalf("scanned outside viewport: %d", source.calls)
	}
	if !g.SelectRange(ui.GridRange{AnchorRow: "row-0", AnchorColumn: "name", EndRow: "row-99999", EndColumn: "value"}) {
		t.Fatal("range")
	}
	source.calls = 0
	if e := g.Handle("copy_range", 12); e.Kind != "copy_request" || e.Text != "" || source.calls > 3 {
		t.Fatal("large copy must delegate without reading all rows", e, source.calls)
	}
	if g.ResizeColumn("name", 21) || !g.AutoFitColumn("name", 6) {
		t.Fatal("width bounds")
	}
	if g.ColumnOptions("name").AutoFit || g.ColumnOptions("name").Expand != 0 {
		t.Fatal("manual fit must take precedence")
	}
	g.RequestFilter("old")
	old := g.Revision()
	g.RequestFilter("new")
	replacement, _ := ui.NewMemoryRows([]ui.GridRecord{{ID: "new"}})
	if g.ApplySource(old, replacement) || !g.ApplySource(g.Revision(), replacement) || g.ApplySource(g.Revision(), replacement) {
		t.Fatal("stale/duplicate response accepted")
	}
}
func TestGridOptionsNarrowUnicodeAndStates(t *testing.T) {
	g := optionGrid(t)
	g.SetCellInfo(func(r ui.GridRecord, c ui.GridColumn) ui.GridCellInfo {
		return ui.GridCellInfo{State: ui.ControlState{Edited: r.ID == "a", ReadOnly: c.ID == "value"}, Null: r.ID == "b" && c.ID == "value", Numeric: c.ID == "value", Metadata: "host type"}
	})
	for _, ascii := range []bool{false, true} {
		for _, density := range []string{"compact", "normal", "comfortable"} {
			o, _ := ui.GridPreset("data")
			o.ASCII = ascii
			o.HorizontalLines = true
			o.Striped = true
			o, _ = o.WithDensity(density)
			if err := g.SetOptions(o); err != nil {
				t.Fatal(err)
			}
			for _, overflow := range []string{"ellipsis", "clip", "scroll"} {
				if err := g.SetColumnOptions("name", ui.GridColumnOptions{Align: "center", Overflow: overflow}); err != nil {
					t.Fatal(err)
				}
				for w := 0; w < 80; w++ {
					for h := 0; h < 12; h++ {
						lines := g.Layout(w, h)
						if len(lines) > h {
							t.Fatalf("height overflow %dx%d", w, h)
						}
						for _, l := range lines {
							for _, s := range l.Spans {
								if s.Start < 0 || s.Start+s.Width > w || uniseg.StringWidth(s.Text) > s.Width {
									t.Fatalf("span overflow %dx%d %#v", w, h, s)
								}
							}
						}
					}
				}
			}
		}
	}
	if !g.Focus("a", "value") || g.Handle("activate", 6).Kind != "" {
		t.Fatal("readonly edit")
	}
	g.Focus("a", "name")
	if g.Handle("activate", 6).Kind != "edit" {
		t.Fatal("editable host cell")
	}
	found := false
	for _, s := range g.StatusItems() {
		if s.ID == "meta" && strings.Contains(s.Text, "host type") {
			found = true
		}
	}
	if !found {
		t.Fatal("active cell metadata not exposed")
	}
	for _, line := range g.Layout(60, 8) {
		for _, span := range line.Spans {
			if line.ID == "a" && span.Role == "grid.active" && strings.Contains(span.Text, "*") {
				return
			}
		}
	}
	t.Fatal("edited current cell must retain its marker")
}
func TestGridPointerRangeResizeAndHover(t *testing.T) {
	g := optionGrid(t)
	o, _ := ui.GridPreset("data")
	g.SetOptions(o)
	geo := g.Geometry(60, 8)
	x := geo.Columns[0].Start
	g.Pointer("", x, 2, 60, 8, false)
	g.Pointer("move", x, 2, 60, 8, false)
	if g.RowID != "a" {
		t.Fatal("hover changed focus")
	}
	g.Pointer("down", x, 1, 60, 8, false)
	g.Pointer("move", geo.Columns[1].Start, 3, 60, 8, false)
	g.Pointer("up", 0, 0, 60, 8, false)
	if g.SelectedRange().EndRow != "c" || g.SelectionMode() != "range" {
		t.Fatal("drag range", g.SelectedRange())
	}
	g.Pointer("down", x, 1, 60, 8, false)
	g.Pointer("up", x, 1, 60, 8, false)
	if g.SelectionMode() != "cell" {
		t.Fatal("new click must collapse range")
	}
	divider := geo.Columns[0].Start + geo.Columns[0].Width
	g.Pointer("down", divider, 0, 60, 8, false)
	g.Pointer("move", divider+3, 0, 60, 8, false)
	g.Pointer("up", 0, 0, 60, 8, false)
	if g.Columns()[0].Width != 15 {
		t.Fatal("drag resize")
	}
}

func TestGridPhysicalOutputAndOverlayRestore(t *testing.T) {
	for _, theme := range []string{"dark", "light", "blackwhite"} {
		for _, profile := range []string{"8", "16", "256", "truecolor"} {
			for _, ascii := range []bool{false, true} {
				g := optionGrid(t)
				o, _ := ui.GridPreset("data")
				o.ASCII = ascii
				g.SetOptions(o)
				doc, _ := ui.CandidateTokens()
				raw, _ := doc.Palette(theme, profile)
				p, _ := ui.Resolve(raw)
				v, err := ui.NewGridView(g, p, nil)
				if err != nil {
					t.Fatal(err)
				}
				s := drawingScreen(t)
				s.SetSize(64, 14)
				v.SetRect(3, 2, 54, 9)
				v.Focus(func(_ tview.Primitive) {})
				for y := 0; y < 14; y++ {
					s.PutStr(0, y, strings.Repeat("界", 32))
				}
				s.Show()
				v.Draw(s)
				s.Show()
				divider := "│"
				if ascii {
					divider = "|"
				}
				geo := g.Geometry(54, 9)
				for y := 2; y < 4; y++ {
					outputCell(t, s, 3+geo.Gutter-1, y, divider)
				}
				before, _, _ := s.GetContents()
				for x := 3; x < 57; x++ {
					fg, bg, _ := before[2*64+x].Style.Decompose()
					if fg != p["grid.header"].FG || bg != p["grid.header"].BG {
						t.Fatalf("%s/%s header cell %d: %v/%v", theme, profile, x, fg, bg)
					}
				}
				active := geo.Columns[0]
				_, activeBG, activeAttrs := before[3*64+3+active.Start].Style.Decompose()
				if activeBG != p["grid.active"].BG || activeAttrs&tcell.AttrUnderline != 0 {
					t.Fatalf("%s/%s incorrect current cell style", theme, profile)
				}
				for x := 3; x < 57; x++ {
					for _, y := range []int{2, 3} {
						_, _, attrs := before[y*64+x].Style.Decompose()
						if attrs&tcell.AttrUnderline != 0 {
							t.Fatalf("%s/%s unexpected grid underline at %d,%d", theme, profile, x, y)
						}
					}
				}
				_, bodyBackground, _ := before[3*64+3].Style.Decompose()
				if bodyBackground == p["grid.header"].BG {
					t.Fatalf("%s/%s header and body use the same background", theme, profile)
				}
				before = append([]tcell.SimCell(nil), before...)
				ui.DimRegion(s, ui.CellRect{X: 4, Y: 3, Width: 12, Height: 4})
				s.Show()
				v.Draw(s)
				s.Show()
				after, _, _ := s.GetContents()
				for y := 2; y < 11; y++ {
					for x := 3; x < 57; x++ {
						a, b := before[y*64+x], after[y*64+x]
						if string(a.Bytes) != string(b.Bytes) || a.Style != b.Style {
							t.Fatalf("overlay restore %s/%s at %d,%d", theme, profile, x, y)
						}
					}
				}
				if g.Handle("copy_cell", 9).Text != "한글😀e\u0301 long" {
					t.Fatal("output damaged raw value")
				}
				if profile == "8" && theme != "blackwhite" {
					if !g.SelectRange(ui.GridRange{AnchorRow: "a", AnchorColumn: "name", EndRow: "b", EndColumn: "value"}) || !g.Focus("b", "value") {
						t.Fatal("cannot set grid range")
					}
					v.Draw(s)
					s.Show()
					cells, _, _ := s.GetContents()
					for _, point := range []struct {
						x, y int
						want tcell.Color
					}{
						{3 + geo.Columns[0].Start, 3, tcell.PaletteColor(6)},
						{3 + geo.Columns[1].Start, 4, tcell.PaletteColor(4)},
					} {
						_, bg, _ := cells[point.y*64+point.x].Style.Decompose()
						if bg != point.want {
							t.Fatalf("%s/%s incorrect range/current background: %v want %v", theme, profile, bg, point.want)
						}
					}
				}
			}
		}
	}
}

func TestGridViewportDoesNotJumpWhenMovingUp(t *testing.T) {
	g, _ := ui.NewGrid([]ui.GridColumn{{ID: "name", Width: 12}}, &virtualRows{})
	o, _ := ui.GridPreset("data")
	o, _ = o.WithDensity("comfortable")
	g.SetOptions(o)
	g.Layout(40, 12)
	g.Handle("page_down", 12)
	if g.Row != 5 {
		t.Fatalf("density page: %d", g.Row)
	}
	g.Handle("last", 12)
	before := g.Geometry(40, 12).Top
	g.Handle("up", 12)
	if after := g.Geometry(40, 12).Top; after != before {
		t.Fatalf("up moved viewport %d -> %d", before, after)
	}
}

func TestGridRowDraftOutput(t *testing.T) {
	g := optionGrid(t)
	options, _ := ui.GridPreset("data")
	if err := g.SetOptions(options); err != nil {
		t.Fatal(err)
	}
	g.SetRowEdited(func(r ui.GridRecord) bool { return r.ID == "a" })
	doc, _ := ui.CandidateTokens()
	raw, _ := doc.Palette("blackwhite", "8")
	p, _ := ui.Resolve(raw)
	v, err := ui.NewGridView(g, p, nil)
	if err != nil {
		t.Fatal(err)
	}
	s := drawingScreen(t)
	s.SetSize(40, 8)
	v.SetRect(0, 0, 40, 8)
	g.Focus("a", "name")
	drafts := map[string]ui.GridRowDraft{"a": ui.GridRowAdded, "b": ui.GridRowDeleted, "c": ui.GridRowModified}
	g.SetRowDraft(func(id string) ui.GridRowDraft { return drafts[id] }, true)
	draw := func() { v.Draw(s); s.Show() }
	mark := func(y int, want rune) {
		t.Helper()
		for x := 0; x < g.Geometry(40, 8).Gutter; x++ {
			r, _, _, _ := s.GetContent(x, y)
			if r == want {
				return
			}
		}
		t.Fatalf("row %d missing %q", y, want)
	}
	draw()
	mark(1, '+')
	mark(2, '−')
	mark(3, '*')
	x := g.Geometry(40, 8).Columns[0].Start
	_, _, style, _ := s.GetContent(x, 2)
	_, _, attrs := style.Decompose()
	if attrs&tcell.AttrDim == 0 {
		t.Fatal("deleted row is not dimmed")
	}
	if !g.Focus("b", "name") {
		t.Fatal("deletion draft must remain focusable")
	}
	draw()
	_, _, style, _ = s.GetContent(x, 2)
	_, _, attrs = style.Decompose()
	if attrs&tcell.AttrDim != 0 || g.Handle("copy_cell", 8).Text != "B\n\"C" {
		t.Fatal("draft changed current-cell style or raw copy")
	}
	// Filtering/reordering replaces the source; the provider still sees stable IDs.
	rows, _ := ui.NewMemoryRows([]ui.GridRecord{{ID: "b", Cells: map[string]string{"name": "B"}}, {ID: "a", Cells: map[string]string{"name": "A"}}})
	g.SetSource(rows)
	draw()
	mark(1, '−')
	mark(2, '+')
	options.ASCII = true
	if err := g.SetOptions(options); err != nil {
		t.Fatal(err)
	}
	v.SetRect(0, 0, 1, 8)
	draw()
	if r, _, _, _ := s.GetContent(0, 1); r != '-' {
		t.Fatalf("narrow ASCII mark = %q", r)
	}
	v.SetRect(0, 0, 40, 8)
	clear(drafts)
	draw()
	mark(2, '*') // Existing row marker resumes once the draft is cleared.
	for i := 0; i < g.Geometry(40, 8).Gutter; i++ {
		if r, _, _, _ := s.GetContent(i, 1); r == '-' || r == '−' {
			t.Fatal("cleared deletion still visible")
		}
	}
}

func TestGridSharedDisplayStates(t *testing.T) {
	var fixture struct {
		Values map[string]string              `json:"display_values"`
		Narrow []struct{ Focus, Mark string } `json:"one_cell_steps"`
		Steps  []struct {
			Focus   string
			RangeAB bool `json:"range_ab"`
			Roles   []string
		} `json:"display_steps"`
	}
	raw, err := os.ReadFile("testdata/grid-work-cases.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(raw, &fixture); err != nil {
		t.Fatal(err)
	}
	row := ui.GridRecord{ID: "r", Cells: fixture.Values, State: ui.ControlState{Edited: true}}
	var columns []ui.GridColumn
	for _, id := range []string{"a", "b", "c", "d"} {
		columns = append(columns, ui.GridColumn{ID: id, Label: id, Width: 7})
	}
	for _, theme := range []string{"dark", "light", "blackwhite"} {
		for _, depth := range []string{"8", "16", "256", "truecolor"} {
			source, _ := ui.NewMemoryRows([]ui.GridRecord{row})
			g, err := ui.NewGrid(columns, source)
			if err != nil {
				t.Fatal(err)
			}
			opts, _ := ui.GridPreset("data")
			opts.ShowCellMarkers = false
			g.SetOptions(opts)
			g.SetCellInfo(func(_ ui.GridRecord, c ui.GridColumn) ui.GridCellInfo {
				return ui.GridCellInfo{State: ui.ControlState{Edited: c.ID == "d"}}
			})
			doc, _ := ui.CandidateTokens()
			tokens, _ := doc.Palette(theme, depth)
			palette, _ := ui.Resolve(tokens)
			v, err := ui.NewGridView(g, palette, nil)
			if err != nil {
				t.Fatal(err)
			}
			screen := drawingScreen(t)
			screen.SetSize(64, 4)
			v.SetRect(0, 0, 64, 4)
			for _, step := range fixture.Steps {
				if step.Focus == "b" && palette["grid.active"].BG == palette["grid.range"].BG {
					opts.ShowCellMarkers = true // The default data preset also reserves '>' for the current cell.
					if err := g.SetOptions(opts); err != nil {
						t.Fatal(err)
					}
				}
				if step.RangeAB {
					g.SelectRange(ui.GridRange{AnchorRow: "r", AnchorColumn: "a", EndRow: "r", EndColumn: "b"})
				}
				if !g.Focus("r", step.Focus) {
					t.Fatal(step.Focus)
				}
				v.Draw(screen)
				screen.Show()
				buf, _, _ := screen.GetContents()
				geo := g.Geometry(64, 4)
				read := func(x, width int) string {
					var b strings.Builder
					for _, cell := range buf[64+x : 64+x+width] {
						b.WriteString(string(cell.Runes))
					}
					return strings.TrimSpace(b.String())
				}
				if !strings.Contains(read(0, geo.Gutter), "*") {
					t.Fatal("missing row marker")
				}
				for i, span := range geo.Columns {
					role := step.Roles[i]
					_, bg, _ := buf[64+span.Start].Style.Decompose()
					want := fixture.Values[span.ID]
					if span.ID == "d" {
						want = "* " + want
					}
					if role == "grid.active" && palette[role].BG == palette["grid.range"].BG {
						want = ">" + want
					}
					if got := read(span.Start, span.Width); got != want || bg != palette[role].BG {
						t.Fatalf("%s/%s focus=%s column=%s: %q %v, want %q %v", theme, depth, step.Focus, span.ID, got, bg, want, palette[role].BG)
					}
				}
			}
			if theme == "blackwhite" && depth == "8" {
				w := g.Geometry(64, 4).Gutter + 1
				screen.SetSize(w, 4)
				v.SetRect(0, 0, w, 4)
				for _, step := range fixture.Narrow {
					if !g.Focus("r", step.Focus) {
						t.Fatal(step.Focus)
					}
					v.Draw(screen)
					screen.Show()
					buf, _, _ := screen.GetContents()
					if got := string(buf[w*2-1].Runes); got != step.Mark {
						t.Fatalf("one-cell column %s: got %q, want %q", step.Focus, got, step.Mark)
					}
				}
			}
			if got := g.Handle("copy_range", 4).Text; got != "A\tB" {
				t.Fatal(got)
			}
		}
	}
}
