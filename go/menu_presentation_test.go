package tuivory_test

import (
	"strings"
	"testing"

	ui "github.com/leechis7/tuivory/go"
	"github.com/rivo/uniseg"
)

func TestMenuPaletteCompatibility(t *testing.T) {
	doc, _ := ui.CandidateTokens()
	oldTokens, _ := doc.Palette("dark", "8")
	for _, role := range []string{"menu.surface", "menu.selection", "menu.disabled"} {
		delete(oldTokens, role)
	}
	old, _ := ui.Resolve(oldTokens)
	model, _ := ui.NewMenu([]ui.MenuItem{{ID: "source", Label: "Source"}})
	model.Open("", "editor")
	view, err := ui.NewMenuView(model, old, false, nil)
	if err != nil {
		t.Fatal(err)
	}
	screen := drawingScreen(t)
	view.SetRect(0, 0, 20, 3)
	view.Draw(screen)
	screen.Show()
	if got := outputCell(t, screen, 0, 0, ">"); got != old["selection"].Style() {
		t.Fatal("old selection style lost")
	}
	if got := outputCell(t, screen, 0, 1, " "); got != old["header"].Style() {
		t.Fatal("old bar surface lost")
	}

	palette, err := ui.MenuPalette(old, "dark", "8")
	if err != nil || len(palette) != len(old)+3 {
		t.Fatal("could not supplement host roles", err)
	}
	if err := view.SetPalette(palette); err != nil {
		t.Fatal(err)
	}
	view.Draw(screen)
	screen.Show()
	if got := outputCell(t, screen, 19, 2, " "); got != palette["menu.surface"].Style() {
		t.Fatal("theme change did not update blank cells")
	}
	override := ui.Pair{FG: ui.ColorLime, BG: ui.ColorNavy}
	palette["menu.surface"] = override
	custom, err := ui.MenuPalette(palette, "light", "8")
	if err != nil || custom["menu.surface"] != override {
		t.Fatal("explicit override lost")
	}
	fresh, err := ui.MenuPalette(nil, "dark", "8")
	if err != nil || len(fresh) != 3 || fresh["menu.surface"] == override {
		t.Fatal("caller mutated cached roles")
	}
	if _, err := ui.MenuPalette(old, "dark", "unknown"); err == nil {
		t.Fatal("accepted unknown theme/profile")
	}
}

func TestMenuPresentationOutput(t *testing.T) {
	doc, err := ui.CandidateTokens()
	if err != nil {
		t.Fatal(err)
	}
	for name, raw := range doc.Palettes {
		p, err := ui.Resolve(raw)
		if err != nil {
			t.Fatal(err)
		}
		for _, locale := range []string{"en", "ko"} {
			for _, mode := range []string{"unicode", "ascii"} {
				t.Run(name+"/"+locale+"/"+mode, func(t *testing.T) {
					testMenuPresentation(t, p, locale, mode == "ascii")
				})
			}
		}
	}
}

func testMenuPresentation(t *testing.T, p ui.Palette, locale string, ascii bool) {
	file, edit, open, off := "File", "Edit", "Open", "Disabled"
	if locale == "ko" {
		file, edit, open, off = "파일", "편집", "열기", "비활성"
	}
	items := []ui.MenuItem{
		{ID: "file", Label: file, Mnemonic: "f"},
		{ID: "edit", Label: edit, Mnemonic: "e"},
		{ID: "off", Label: off, Mnemonic: "x", Disabled: true},
		{ID: "open", Parent: "file", Label: open, Shortcut: "Ctrl+O", Mnemonic: "n"},
		{ID: "disabled", Parent: "file", Label: off, Disabled: true, Mnemonic: "x"},
		{ID: "recent", Parent: "file", Label: "[red] " + strings.Repeat(file+"界", 4)},
		{ID: "history", Parent: "recent", Label: "e\u0301"},
		{ID: "source", Parent: "edit", Label: edit},
	}
	model, err := ui.NewMenu(items)
	if err != nil {
		t.Fatal(err)
	}
	model.Open("file", "source")
	var event ui.MenuEvent
	record := func(e ui.MenuEvent) { event = e }
	view, _ := ui.NewMenuView(model, p, ascii, record)
	bar, _ := ui.NewMenuBarView(model, p, record)
	panel, _ := ui.NewPanelView(view, p)
	title := "[red]" + strings.Repeat(file+"한", 6)
	panel.SetTitle(title)
	if view.PopupBorder != ui.MenuBorderDouble {
		t.Fatal("menu view did not default to double border")
	}
	panel.SetRect(2, 3, 26, 8)
	screen := drawingScreen(t)
	screen.SetSize(46, 13)
	screen.Fill('.', p["surface"].Style())
	screen.Put(1, 4, "한", p["surface"].Style())
	screen.Put(27, 4, "界", p["surface"].Style())
	screen.Show()
	bar.SetRect(2, 0, 42, 2)
	bar.Draw(screen)
	panel.Draw(screen)
	screen.Show()

	surface, selection := p["menu.surface"].Style(), p["menu.selection"].Style()
	disabled := p["menu.disabled"].Style()
	if p["menu.disabled"].FG == p["menu.surface"].FG {
		disabled = disabled.Bold(false).Dim(true)
	}
	if disabled == surface || selection == surface || p["menu.surface"].BG == p["surface"].BG {
		t.Fatal("menu state or surrounding panel is indistinguishable")
	}
	check := func(x, y int, rune string, want ui.Style) {
		t.Helper()
		if got := outputCell(t, screen, x, y, rune); got != want {
			t.Fatalf("style at (%d,%d) = %v, want %v", x, y, got, want)
		}
	}
	check(0, 4, ".", p["surface"].Style())
	outputCell(t, screen, 1, 4, " ")  // Old wide glyph crossing the left border.
	outputCell(t, screen, 28, 4, " ") // Old wide glyph crossing the right border.
	check(3, 4, " ", surface)         // Frame padding.
	check(25, 8, " ", surface)        // Blank row under menu items.
	check(4, 5, ">", selection)
	check(4, 6, " ", disabled)
	check(4, 7, " ", surface)
	check(25, 5, "O", selection) // Last cell of the Ctrl+O column.
	check(43, 0, " ", surface)
	check(20, 1, " ", surface)
	corners := [6]string{"╔", "╗", "╚", "╝", "═", "║"}
	if ascii {
		corners = [6]string{"+", "+", "+", "+", "-", "|"}
	}
	for _, focused := range []bool{true, false} {
		if focused {
			view.Focus(func(ui.Primitive) {})
		} else {
			view.Blur()
		}
		panel.Draw(screen)
		screen.Show()
		check(2, 3, corners[0], surface)
		check(27, 3, corners[1], surface)
		check(2, 10, corners[2], surface)
		check(27, 10, corners[3], surface)
		check(3, 10, corners[4], surface)
		check(27, 7, corners[5], surface)
		check(3, 3, "[", surface)
		clipped := ui.CellText(title, 24)
		check(2+uniseg.StringWidth(clipped), 3, "~", surface)
	}

	view.PopupBorder = ui.MenuBorderSingle
	panel.Draw(screen)
	screen.Show()
	singleCorner := "┌"
	if ascii {
		singleCorner = "+"
	}
	check(2, 3, singleCorner, surface)
	view.PopupBorder = ui.MenuBorderDouble
	panel.Draw(screen)
	screen.Show()

	cells := model.BarLayout(42).Cells
	label := " " + file + " "
	if locale == "ko" {
		label = " " + file + "(F) "
	}
	if cells[0].Text != label || cells[0].Width != uniseg.StringWidth(label) || cells[1].Start != cells[0].Start+cells[0].Width {
		t.Fatalf("mnemonic layout: %+v", cells)
	}
	if locale == "ko" {
		check(2+cells[0].Start+1+uniseg.StringWidth(file), 0, "(", selection)
		check(2+cells[1].Start+1+uniseg.StringWidth(edit), 0, "(", surface)
		check(6+uniseg.StringWidth(open), 5, "(", selection)
	} else {
		check(2+cells[0].Start+1, 0, "F", selection.Underline(true))
		check(2+cells[0].Start+2, 0, "i", selection)
		check(2+cells[1].Start+1, 0, "E", surface.Underline(true))
		check(6, 5, "O", selection)
		check(9, 5, "n", selection.Underline(true))
	}
	check(2+cells[2].Start, 0, " ", disabled)
	focusCalls := 0
	focus := func(ui.Primitive) { focusCalls++ }
	click := func(v ui.Primitive, x, y int) {
		t.Helper()
		v.MouseHandler()(ui.MouseLeftClick, ui.NewEventMouse(x, y, ui.ButtonNone, 0), focus)
	}
	click(view, 6, 6)
	click(bar, 2+cells[2].Start, 0)
	click(bar, 2+cells[0].Start, 1)
	view.InputHandler()(ui.NewEventKey(ui.KeyRune, 'x', 0), focus)
	if event.Kind != "" || focusCalls != 0 || model.FocusedID() != "open" {
		t.Fatal("disabled or blank cells accepted input", event, focusCalls)
	}
	for i, x := range []int{cells[1].Start - 1, cells[1].Start} {
		click(bar, 2+x, 0)
		if event.Kind != "open_request" || event.ID != cells[i].ID {
			t.Fatal("adjacent item boundary", event)
		}
	}
	model.Open("edit", "source")
	source := ui.CellRect{X: 40, Y: 10, Width: 1, Height: 1}
	for _, width := range []int{9, 42} {
		bar.SetRect(2, 0, width, 1)
		bar.Draw(screen)
		screen.Show()
		layout := model.BarLayout(width)
		want := ui.CellRect{X: 2 + width - 1, Y: 0, Width: 1, Height: 1}
		wantID := "@overflow"
		for _, cell := range layout.Cells {
			if cell.ID == "edit" {
				want = ui.CellRect{X: 2 + cell.Start, Y: 0, Width: cell.Width, Height: 1}
				wantID = cell.ID
			}
		}
		anchor := model.PopupAnchor(ui.CellRect{X: 2, Width: width, Height: 1}, source)
		click(bar, anchor.X, 0)
		if anchor != want || event.ID != wantID {
			t.Fatal("resized anchor and hit region diverged", anchor, want, event)
		}
	}
	// Open a nested group from a context menu and return focus to its source.
	model.Open("", "source")
	model.Handle("mnemonic", "f", 8)
	view.SetRect(0, 0, 28, 7)
	view.Draw(screen)
	screen.Show()
	click(view, 8, 4) // Back row, separator, open, disabled, then recent.
	if model.PopupAnchor(ui.CellRect{X: 2, Width: 42, Height: 1}, source) != source {
		t.Fatal("context submenu moved from its source to the bar")
	}
	if event.Kind != "open" || event.ID != "recent" {
		t.Fatal("nested activation", event)
	}
	view.Draw(screen)
	screen.Show()
	click(view, 2, 2) // History follows Back and its separator.
	if event.Kind != "activate" || event.ID != "history" || event.ReturnID != "source" || model.Opened() {
		t.Fatal("nested action lost caller", event)
	}
}

func TestMenuContentSizeMatchesPaintedWidth(t *testing.T) {
	model, _ := ui.NewMenu([]ui.MenuItem{{ID: "group"}, {ID: "open", Parent: "group", Label: "열기", Mnemonic: "o", Icon: "界", ASCIIIcon: "[open]", Secondary: "한글", Shortcut: "Ctrl+Alt+Shift+O"}})
	model.Open("group", "source")
	w, h := model.ContentSize()
	want := uniseg.StringWidth("> [open] 열기(O)  한글 Ctrl+Alt+Shift+O")
	if w != want || h != 1 {
		t.Fatalf("preferred menusize %dx%d, want %dx1", w, h, want)
	}
	for _, ascii := range []bool{false, true} {
		spans := model.Layout(w, h, ascii)[0].Spans
		if len(spans) != 2 || spans[1].Text != " Ctrl+Alt+Shift+O" || strings.Contains(spans[0].Text, "~") || spans[1].Start+spans[1].Width != w {
			t.Fatal("preferred width clipped a label or its shortcut", spans)
		}
	}
}

func TestMenuBarOverflowIgnoresSeparators(t *testing.T) {
	model, err := ui.NewMenu([]ui.MenuItem{
		{ID: "leading", Separator: true},
		{ID: "file", Label: "File"},
		{ID: "between", Separator: true},
		{ID: "edit", Label: "편집"},
		{ID: "trailing", Separator: true},
	})
	if err != nil {
		t.Fatal(err)
	}
	doc, _ := ui.CandidateTokens()
	raw, _ := doc.Palette("dark", "8")
	p, _ := ui.Resolve(raw)
	bar, _ := ui.NewMenuBarView(model, p, nil)
	screen := drawingScreen(t)
	check := func(width int, left, right string) {
		t.Helper()
		layout := model.BarLayout(width)
		if layout.Previous != (left == "<") || layout.Next != (right == ">") {
			t.Fatalf("overflow arrows at width %d: %+v", width, layout)
		}
		bar.SetRect(1, 0, width, 1)
		bar.Draw(screen)
		screen.Show()
		outputCell(t, screen, 1, 0, left)
		outputCell(t, screen, width, 0, right)
	}
	check(14, " ", " ")
	compact := model.BarLayout(9)
	if compact.Next || len(compact.Cells) != 2 || compact.Cells[1].Text != "편집" ||
		compact.Cells[1].Start != compact.Cells[0].Width+1 {
		t.Fatal("compact menu changed its labels or gap", compact)
	}
	check(8, "F", ">")
	if event := model.BarClick(7, 8); event.Kind != "open_request" || event.ID != "@overflow" {
		t.Fatalf("wrong overflow hit: %+v", event)
	}
	if event := model.HandleBar("overflow", ""); event.ID != "@overflow" {
		t.Fatalf("wrong keyboard overflow request: %+v", event)
	}
	model.Open("@overflow", "source")
	if !model.OverflowOpened() || model.Focus("file") || model.FocusedID() != "edit" {
		t.Fatal("overflow includes a visible item or skipped the hidden item")
	}
	if e := model.Click("edit"); e.Kind != "activate" || e.ReturnID != "source" {
		t.Fatal("overflow did not restore its caller", e)
	}
	check(1, ">", ">")
	check(14, " ", " ")
}

func TestMenuBarLazyOraResizeRoundTrip(t *testing.T) {
	type group struct {
		id, en, ko, key string
	}
	groups := []group{
		{"file", "File", "파일", "f"}, {"tabs", "SQL tabs", "SQL 탭", "g"},
		{"edit", "Edit", "편집", "e"}, {"session", "Session", "세션", "s"},
		{"execute", "Execute", "실행", "x"}, {"view", "View", "보기", "v"},
		{"tools", "Tools", "도구", "t"}, {"help", "Help", "도움말", "h"},
	}
	doc, err := ui.CandidateTokens()
	if err != nil {
		t.Fatal(err)
	}
	raw, err := doc.Palette("dark", "8")
	if err != nil {
		t.Fatal(err)
	}
	palette, err := ui.Resolve(raw)
	if err != nil {
		t.Fatal(err)
	}
	for _, lang := range []string{"en", "ko"} {
		t.Run(lang, func(t *testing.T) {
			var items []ui.MenuItem
			for _, g := range groups {
				label := g.en
				if lang == "ko" {
					label = g.ko
				}
				items = append(items, ui.MenuItem{ID: g.id, Label: label, Mnemonic: g.key})
			}
			items = append(items, ui.MenuItem{ID: "about", Parent: "help", Label: "About"})
			model, err := ui.NewMenu(items)
			if err != nil {
				t.Fatal(err)
			}
			var event ui.MenuEvent
			view, err := ui.NewMenuBarView(model, palette, func(e ui.MenuEvent) { event = e })
			if err != nil {
				t.Fatal(err)
			}
			screen := drawingScreen(t)
			wide := model.BarLayout(120)
			for _, width := range []int{120, 80, 60, 52, 40, 20, 120} {
				screen.SetSize(width, 8)
				view.SetRect(0, 0, width, 1)
				view.Draw(screen)
				screen.Show()
				layout := model.BarLayout(width)
				for n, cell := range layout.Cells {
					if cell.ID != wide.Cells[n].ID || strings.TrimSpace(cell.Text) != strings.TrimSpace(wide.Cells[n].Text) {
						t.Fatalf("width %d clipped or reordered a menu label: %+v", width, layout)
					}
				}
				if width == 120 {
					if layout.Next || len(layout.Cells) != len(wide.Cells) {
						t.Fatalf("wide layout did not restore every item: %+v", layout)
					}
					for n, cell := range layout.Cells {
						if cell != wide.Cells[n] {
							t.Fatalf("wide layout did not restore padding: %+v", layout)
						}
					}
				}
				if width == 60 && lang == "en" {
					if layout.Next || len(layout.Cells) != len(groups) || layout.Cells[len(groups)-1].Text != "Help" {
						t.Fatalf("all English labels should fit at 60 columns with compact padding: %+v", layout)
					}
					last := layout.Cells[len(groups)-1]
					outputCell(t, screen, last.Start, 0, "H")
					outputCell(t, screen, last.Start+3, 0, "p")
				}
				if (width <= 52 || width == 60 && lang == "ko") && !layout.Next {
					t.Fatalf("width %d should expose overflow: %+v", width, layout)
				}
				if !layout.Next {
					continue
				}
				outputCell(t, screen, width-1, 0, ">")
				for _, method := range []string{"mouse", "keyboard"} {
					event = ui.MenuEvent{}
					if method == "mouse" {
						view.MouseHandler()(ui.MouseLeftClick, ui.NewEventMouse(width-1, 0, ui.Button1, ui.ModNone), func(ui.Primitive) {})
					} else {
						view.InputHandler()(ui.NewEventKey(ui.KeyRune, '>', ui.ModNone), func(ui.Primitive) {})
					}
					if event.Kind != "open_request" || event.ID != "@overflow" {
						t.Fatalf("width %d %s did not request overflow: %+v", width, method, event)
					}
					model.Open(event.ID, "editor")
					if opened := model.Click("help"); opened.Kind != "open" {
						t.Fatalf("width %d %s could not reach the hidden Help menu: %+v", width, method, opened)
					}
					if closed := model.Close(); closed.ReturnID != "editor" {
						t.Fatalf("width %d %s lost the caller: %+v", width, method, closed)
					}
				}
			}
		})
	}
}
