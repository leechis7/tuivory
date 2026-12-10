package tuivory

import (
	"slices"
	"strings"
)

func menuMnemonicIndex(i MenuItem) int {
	if i.Mnemonic == "" || strings.IndexFunc(i.Label, func(r rune) bool { return r > 127 }) >= 0 {
		return -1
	}
	return strings.Index(strings.ToLower(i.Label), strings.ToLower(i.Mnemonic))
}

func appendMenuMnemonic(spans []ComponentSpan, item MenuItem, span ComponentSpan, prefixWidth int) []ComponentSpan {
	index := menuMnemonicIndex(item)
	if item.Disabled || index < 0 {
		return spans
	}
	offset := prefixWidth + index
	glyph := item.Label[index : index+1]
	if offset < span.Width && gridTextWidth(span.Text) > offset &&
		strings.HasSuffix(gridFit(span.Text, offset+1, 0, "clip"), glyph) {
		spans = append(spans, ComponentSpan{Start: span.Start + offset, Width: 1, Text: glyph, Role: "menu.mnemonic:" + span.Role})
	}
	return spans
}

func menuLabel(i MenuItem) string {
	label := i.Label
	if i.Mnemonic != "" && menuMnemonicIndex(i) < 0 {
		label += "(" + strings.ToUpper(i.Mnemonic) + ")"
	}
	return label
}
func menuRowPrefix(i MenuItem, focused, ascii bool) string {
	prefix := "  "
	if focused {
		prefix = "> "
	}
	icon := i.Icon
	if ascii {
		icon = i.ASCIIIcon
		if icon == "" && i.Icon != "" {
			icon = "*"
		}
	}
	if icon != "" {
		prefix += icon + " "
	}
	if i.ID == "@back" {
		prefix += "< "
	}
	return prefix
}

func menuRowLabel(i MenuItem, focused, ascii bool) string {
	label := menuRowPrefix(i, focused, ascii) + menuLabel(i)
	if i.Secondary != "" {
		label += "  " + i.Secondary
	}
	return label
}

func (m *Menu) rows() []MenuItem {
	rows := []MenuItem{}
	if m.backAllowed() {
		rows = append(rows, MenuItem{ID: "@back", Label: m.BackLabel}, MenuItem{Separator: true})
	}
	for _, id := range m.popupChildren(m.parent()) {
		rows = append(rows, m.items[m.index[id]])
	}
	return rows
}

// ContentSize excludes the host panel's border/padding.
func (m *Menu) ContentSize() (int, int) {
	rows := m.rows()
	w := 0
	if len(rows) == 0 {
		w = gridTextWidth(m.EmptyLabel)
	}
	for _, i := range rows {
		if i.Separator {
			continue
		}
		size := max(gridTextWidth(menuRowLabel(i, false, false)), gridTextWidth(menuRowLabel(i, false, true)))
		if shortcut := gridTextWidth(i.Shortcut); shortcut > 0 {
			size += 1 + shortcut
		}
		if len(m.children[i.ID]) > 0 {
			size += 2 // Space and submenu arrow.
		}
		w = max(w, size)
	}
	return max(12, min(4096, w)), max(1, len(rows))
}
func (m *Menu) Layout(width, height int, ascii bool) []ComponentLine {
	if !m.opened || width <= 0 || height <= 0 {
		return nil
	}
	width = min(width, 65535)
	height = min(height, 4096)
	m.reconcile()
	rows := m.rows()
	if len(rows) == 0 {
		return []ComponentLine{{Text: CellText(m.EmptyLabel, width), Role: "menu.surface"}}
	}
	at := 0
	for n, i := range rows {
		if i.ID == m.FocusedID() {
			at = n
		}
	}
	p := m.parent()
	top := max(0, min(m.top[p], at))
	if at >= top+height {
		top = at - height + 1
	}
	top = min(top, max(0, len(rows)-height))
	m.top[p] = top
	out := []ComponentLine{}
	for n := top; n < len(rows) && len(out) < height; n++ {
		i := rows[n]
		if i.Separator {
			dash := "─"
			if ascii {
				dash = "-"
			}
			out = append(out, ComponentLine{Text: strings.Repeat(dash, width), Role: "menu.surface", Value: "@separator"})
			continue
		}
		focused := i.ID == m.FocusedID()
		role := "menu.surface"
		if i.Disabled {
			role = "menu.disabled"
		} else if focused {
			role = "menu.selection"
		}
		label := menuRowLabel(i, focused, ascii)
		suffix := ""
		if len(m.children[i.ID]) > 0 {
			suffix = " ›"
			if ascii {
				suffix = " >"
			}
		}
		shortcut := cleanTreeText(i.Shortcut)
		available := width - gridTextWidth(label) - gridTextWidth(suffix) - 1
		reserve := min(max(width/3, available), gridTextWidth(shortcut))
		if reserve > 0 {
			reserve++
		}
		tail := suffix
		if reserve > 0 {
			tail = " " + gridFit(shortcut, reserve-1, 0, "clip") + suffix
		}
		tw := min(width, gridTextWidth(tail))
		if tw > 0 {
			tail = gridFit(tail, tw, 0, "clip")
		}
		line := ComponentLine{ID: i.ID, Role: role, Focused: focused, Spans: []ComponentSpan{{Start: 0, Width: width, Text: CellText(label, max(0, width-tw)), Role: role, Focused: focused}}}
		if tw > 0 {
			line.Spans = append(line.Spans, ComponentSpan{Start: width - tw, Width: tw, Text: tail, Role: role, Focused: focused})
		}
		out = append(out, line)
	}
	return out
}

// BarLayout compacts padding before moving whole items behind the right-edge overflow control.
func (m *Menu) BarLayout(width int) MenuBarLayout {
	var out MenuBarLayout
	m.barOverflow = nil
	width = min(65535, max(0, width))
	if width == 0 {
		return out
	}
	var items []MenuBarCell
	compactWidth := 0
	for _, id := range m.children[""] {
		item := m.items[m.index[id]]
		if item.Separator {
			continue
		}
		text := cleanTreeText(menuLabel(item))
		w := max(1, gridTextWidth(text))
		role, focused := "menu.surface", id == m.bar
		if item.Disabled {
			role = "menu.disabled"
		} else if focused {
			role = "menu.selection"
		}
		items = append(items, MenuBarCell{id, text, role, 0, w, focused})
		compactWidth += w + 1
	}
	if len(items) == 0 {
		return out
	}
	compactWidth--
	padded := compactWidth+len(items)+3 <= width
	x, limit := 0, width
	if padded {
		x = 1
	} else if compactWidth > width {
		limit = width - 2
	}
	for n, item := range items {
		if padded {
			item.Text = " " + item.Text + " "
			item.Width += 2
		}
		if item.Width > limit-x {
			for _, hidden := range items[n:] {
				m.barOverflow = append(m.barOverflow, hidden.ID)
			}
			break
		}
		item.Start = x
		out.Cells = append(out.Cells, item)
		x += item.Width
		if !padded {
			x++
		}
	}
	out.Next = len(m.barOverflow) > 0
	return out
}
func (m *Menu) BarClick(x, width int) MenuEvent {
	l := m.BarLayout(width)
	if x == 0 && l.Previous {
		return m.HandleBar("previous", "")
	}
	if x == width-1 && l.Next {
		return m.HandleBar("overflow", "")
	}
	for _, c := range l.Cells {
		if x >= c.Start && x < c.Start+c.Width && m.usable(c.ID, "") {
			m.bar = c.ID
			return MenuEvent{Kind: "open_request", ID: c.ID}
		}
	}
	return MenuEvent{}
}

// PopupAnchor uses the open menu bar item's visible cell range. A context menu
// and its submenus remain anchored to source, as does a menu with no visible bar item.
func (m *Menu) PopupAnchor(bar, source CellRect) CellRect {
	if !m.opened || bar.Height <= 0 {
		return source
	}
	layout := m.BarLayout(bar.Width)
	if bar.Width > 0 && (m.OverflowOpened() || (layout.Next && !m.context && len(m.path) > 0 && slices.Contains(m.barOverflow, m.path[0]))) {
		return CellRect{X: bar.X + bar.Width - 1, Y: bar.Y, Width: 1, Height: 1}
	}
	if m.context || len(m.path) == 0 {
		return source
	}
	for _, cell := range layout.Cells {
		if cell.ID == m.path[0] {
			return CellRect{X: bar.X + cell.Start, Y: bar.Y, Width: cell.Width, Height: 1}
		}
	}
	return source
}

// MenuPlacement clamps only the popup rectangle. Hosts choose anchors, panel
// padding and when/where the popup is shown; no backdrop or screen layout is owned.
func MenuPlacement(anchor, viewport CellRect, width, height int) CellRect {
	vw, vh := max(0, viewport.Width), max(0, viewport.Height)
	w, h := min(vw, max(0, width)), min(vh, max(0, height))
	x := max(viewport.X, min(viewport.X+vw-w, anchor.X))
	y := anchor.Y + max(0, anchor.Height)
	if y+h > viewport.Y+vh {
		y = anchor.Y - h
	}
	y = max(viewport.Y, min(viewport.Y+vh-h, y))
	return CellRect{X: x, Y: y, Width: w, Height: h}
}
