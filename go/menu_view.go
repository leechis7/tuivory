package tuivory

import (
	"github.com/gdamore/tcell/v2"
	"github.com/rivo/tview"
	"slices"
)

// MenuKey maps component-local keys only. Hosts assign F10, Alt and global keys.
func MenuKey(e *tcell.EventKey) (string, string) {
	switch e.Key() {
	case tcell.KeyUp:
		return "previous", ""
	case tcell.KeyDown:
		return "next", ""
	case tcell.KeyLeft:
		return "left", ""
	case tcell.KeyRight:
		return "right", ""
	case tcell.KeyHome:
		return "first", ""
	case tcell.KeyEnd:
		return "last", ""
	case tcell.KeyPgUp:
		return "page_up", ""
	case tcell.KeyPgDn:
		return "page_down", ""
	case tcell.KeyEscape:
		return "cancel", ""
	case tcell.KeyEnter:
		return "activate", ""
	case tcell.KeyRune:
		if e.Modifiers()&(tcell.ModCtrl|tcell.ModAlt) == 0 {
			return "mnemonic", string(e.Rune())
		}
	}
	return "", ""
}

// MenuBorder chooses the frame drawn by a PanelView around a MenuView.
type MenuBorder uint8

const (
	MenuBorderSingle MenuBorder = iota
	MenuBorderDouble
)

// MenuView uses selection cues independently of focus. Its enclosing
// PanelView uses PopupBorder, which NewMenuView defaults to double. Both borders support ASCII.
type MenuView struct {
	*RowsView
	ASCII       bool
	PopupBorder MenuBorder
}

func NewMenuView(model *Menu, palette Palette, ascii bool, onEvent func(MenuEvent)) (*MenuView, error) {
	height := 1
	v := &MenuView{ASCII: ascii, PopupBorder: MenuBorderDouble}
	rows, e := NewRowsView(func(w, h int) []ComponentLine {
		height = h
		lines := model.Layout(w, h, v.ASCII)
		for n := range lines {
			line := &lines[n]
			if at, ok := model.index[line.ID]; ok && len(line.Spans) > 0 {
				item := model.items[at]
				line.Spans = appendMenuMnemonic(line.Spans, item, line.Spans[0],
					gridTextWidth(menuRowPrefix(item, line.Focused, v.ASCII)))
			}
		}
		return lines
	}, palette)
	v.RowsView = rows
	if rows != nil {
		rows.menu = true
	}
	if e != nil {
		return nil, e
	}
	emit := func(e MenuEvent) {
		if onEvent != nil && e.Kind != "" {
			onEvent(e)
		}
	}
	v.Key = func(e *tcell.EventKey) { action, value := MenuKey(e); emit(model.Handle(action, value, height)) }
	v.Click = func(l ComponentLine) { emit(model.Click(l.ID)) }
	v.Mouse = func(a tview.MouseAction, e *tcell.EventMouse, focus func(tview.Primitive)) (bool, tview.Primitive) {
		x, y := e.Position()
		if !v.InRect(x, y) {
			return false, nil
		}
		switch a {
		case tview.MouseScrollUp:
			emit(model.Handle("previous", "", height))
		case tview.MouseScrollDown:
			emit(model.Handle("next", "", height))
		case tview.MouseLeftDoubleClick:
			return true, nil
		case tview.MouseMove, tview.MouseLeftClick:
			left, top, width, _ := v.GetInnerRect()
			if x < left || x >= left+width {
				return true, nil
			}
			at := y - top
			if at >= 0 && at < len(v.visible) {
				line := v.visible[at]
				if line.ID == "" || line.Role == "menu.disabled" {
					return true, nil
				}
				if a == tview.MouseMove {
					model.Focus(line.ID)
				} else if event := model.Click(line.ID); event.Kind != "" {
					focus(v)
					emit(event)
				}
			}
		default:
			return false, nil
		}
		return true, nil
	}
	return v, nil
}
func NewMenuBarView(model *Menu, palette Palette, onEvent func(MenuEvent)) (*RowsView, error) {
	width := 1
	v, e := NewRowsView(func(w, h int) []ComponentLine {
		width = w
		if h <= 0 {
			return nil
		}
		l := model.BarLayout(w)
		line := ComponentLine{Role: "menu.surface"}
		if l.Previous {
			line.Text = "<"
		}
		for _, c := range l.Cells {
			span := ComponentSpan{Start: c.Start, Width: c.Width, Text: c.Text, Role: c.Role, Focused: c.Focused}
			item := model.items[model.index[c.ID]]
			padding := (c.Width - max(1, gridTextWidth(menuLabel(item)))) / 2
			line.Spans = appendMenuMnemonic(append(line.Spans, span), item, span, padding)
		}
		if l.Next && w > 0 {
			role := "menu.surface"
			if model.OverflowOpened() || slices.Contains(model.barOverflow, model.bar) {
				role = "menu.selection"
			}
			line.Spans = append(line.Spans, ComponentSpan{Start: w - 1, Width: 1, Text: ">", Role: role})
		}
		return []ComponentLine{line}
	}, palette)
	if e != nil {
		return nil, e
	}
	v.menu = true
	emit := func(e MenuEvent) {
		if onEvent != nil && e.Kind != "" {
			onEvent(e)
		}
	}
	v.Key = func(e *tcell.EventKey) {
		a, s := MenuKey(e)
		if s == ">" {
			a = "overflow"
		}
		if a == "next" {
			a = "activate"
		}
		if e.Key() == tcell.KeyUp {
			return
		}
		emit(model.HandleBar(a, s))
	}
	v.Pointer = func(_ ComponentLine, x int) { emit(model.BarClick(x, width)) }
	v.Mouse = func(a tview.MouseAction, e *tcell.EventMouse, focus func(tview.Primitive)) (bool, tview.Primitive) {
		x, y := e.Position()
		if !v.InRect(x, y) {
			return false, nil
		}
		if a == tview.MouseLeftDoubleClick {
			return true, nil
		}
		if a != tview.MouseLeftClick {
			return false, nil
		}
		left, top, w, _ := v.GetInnerRect()
		if y != top {
			return false, nil
		}
		event := model.BarClick(x-left, w)
		if event.Kind != "" {
			focus(v)
			emit(event)
		}
		return true, nil
	}

	return v, nil
}
