package io.tuivory;
import static io.tuivory.Tuivory.*;

import java.util.List;
public final class ComponentsTest {
  private static void check(boolean value) {
    if (!value)
      throw new AssertionError();
  }
  private static void menuCell(Canvas c, int x, int y, String glyph, String role) {
    var cell = c.data[y][x];
    check(cell.text.equals(glyph) && cell.style.equals(c.palette.style(role)));
  }
  private static void menuPresentation(String theme, String colors, boolean en, boolean ascii) {
    var file = new MenuItem("file", en ? "File" : "파일");
    file.mnemonic = "f";
    var edit = new MenuItem("edit", en ? "Edit" : "편집");
    edit.mnemonic = "e";
    var open = new MenuItem("open", file.label);
    open.parent = "file";
    open.mnemonic = "f";
    open.shortcut = "Ctrl+O";
    var off = new MenuItem("off", "X");
    off.parent = "file";
    off.disabled = true;
    var copy = new MenuItem("copy", "Copy");
    copy.parent = "edit";
    var m = new Menu(List.of(file, edit, open, off, copy));
    var c = new Canvas(40, 9, new Palette(theme, colors), "editor");
    var base = c.palette.style("menu.surface");
    var selected = c.palette.style("menu.selection");
    var disabled = c.palette.style("menu.disabled");
    check(base.background() != selected.background() && base.foreground() != base.background());
    check(disabled.background() == base.background() && disabled.foreground() != base.background());
    check(disabled.foreground() != base.foreground() || disabled.dim());
    m.drawBar(c, new Rect(0, 0, 40, 1));
    String joined = en ? file.label : file.label + "(F)";
    check(c.data[0][2].style.underline() == en && !c.data[0][3].style.underline());
    check(c.lines().get(0).contains(joined));
    int boundary = 1 + cells(joined) + 2;
    check(m.barClick(boundary - 1, 40).id().equals("file"));
    check(m.barClick(boundary, 40).id().equals("edit"));
    check(m.barLayout(7).next());
    check(m.barClick(6,7).id().equals("@overflow"));
    check(m.handleBar("overflow","").id().equals("@overflow"));
    check(m.open("@overflow","editor").kind().equals("open") && m.overflowOpened());
    check(m.clickId("edit").kind().equals("open"));
    check(m.clickId("copy").returnId().equals("editor"));
    check(m.barClick(0,1).id().equals("@overflow"));
    var bar = m.barLayout(40);
    check(!bar.previous() && bar.cells().size() == 2 && bar.cells().get(1).start() == boundary);
    var source = new Rect(36, 5, 1, 1);
    var barArea = new Rect(2, 0, 40, 1);
    check(m.popupAnchor(barArea, source).equals(source));
    m.open("edit", "editor");
    var anchor = m.popupAnchor(barArea, source);
    check(anchor.x() == barArea.x() + boundary && anchor.y() == barArea.y() && anchor.height() == 1);
    m.open("", "preview");
    check(m.clickId("file").kind().equals("open"));
    check(m.popupAnchor(barArea, source).equals(source));
    m.open("file", "editor");
    int[] size = m.contentSize();
    check(size[0] == cells(joined) + 2 + 1 + 6 && size[1] == 2);
    var rows = m.layout(size[0], size[1], ascii);
    check(rows.size() == 2 && rows.get(0).text().contains(joined)
        && rows.get(0).text().contains("Ctrl+O"));
    var popup = new Rect(2, 1, 26, 7);
    m.drawPopup(c, popup, "", 1, ascii);
    menuCell(c, 2, 1, ascii ? "+" : "╔", "menu.surface");
    m.drawPopup(c, popup, "", 1, ascii, MenuBorder.SINGLE);
    menuCell(c, 2, 1, ascii ? "+" : "┌", "menu.surface");
    c.write(1, 2, "한", "editor");
    c.write(27, 2, "한", "editor");
    var content = m.drawPopup(c, popup, "한글".repeat(7), 1, ascii, MenuBorder.DOUBLE);
    menuCell(c, 2, 1, ascii ? "+" : "╔", "menu.surface");
    menuCell(c, 27, 1, ascii ? "+" : "╗", "menu.surface");
    menuCell(c, 2, 7, ascii ? "+" : "╚", "menu.surface");
    menuCell(c, 27, 7, ascii ? "+" : "╝", "menu.surface");
    menuCell(c, 2, 2, ascii ? "|" : "║", "menu.surface");
    menuCell(c, 3, 2, " ", "menu.surface");
    menuCell(c, 4, 3, ">", "menu.selection");
    check(c.data[3][6].style.underline() == en && !c.data[3][7].style.underline());
    menuCell(c, 15, 3, " ", "menu.selection");
    menuCell(c, 25, 3, "O", "menu.selection");
    menuCell(c, 25, 4, " ", "menu.disabled");
    menuCell(c, 25, 5, " ", "menu.surface");
    menuCell(c, 39, 0, " ", "menu.surface");
    check(c.data[2][1].text.equals(" ") && c.data[2][28].owner == -1);
    check(m.click(0, 1, content.height()).kind().isEmpty() && m.opened());
    var event = m.click(content.width() - 1, 0, content.height());
    check(event.kind().equals("activate") && event.returnId().equals("editor") && !m.opened());
  }
  public static void main(String[] args) {
    var tree = new Tree(List.of(new Node("r", "Root"), new Node("g", "Group", "r"),
        new Node("a", "한글 👩‍💻", "g"), new Node("z", "Other")));
    check(tree.handle("right", 3).kind().equals("expand"));
    check(tree.handle("down", 3).id().equals("g"));
    check(tree.handle("right", 3).kind().equals("expand"));
    check(tree.handle("right", 3).id().equals("a"));
    check(tree.handle("left", 3).id().equals("g"));
    check(tree.handle("left", 3).kind().equals("collapse"));
    check(cells("한글 👩‍💻") == 7);
    for (String theme : List.of("dark", "light", "blackwhite"))
      for (String colors : List.of("8", "16", "256", "truecolor")) {
        for (boolean en : List.of(false, true))
          for (boolean ascii : List.of(false, true))
            menuPresentation(theme, colors, en, ascii);
        var c = new Canvas(20, 5, new Palette(theme, colors));
        c.write(0, 0, "한글💻abc", "body");
        var style = c.data[0][0].style;
        c.write(1, 0, " X", "selection", false, 2);
        check(c.data[0][0].text.equals(" "));
        check(c.data[0][0].style.background() == style.background());
        check(c.data[0][3].text.equals(" "));
        check(c.data[0][3].owner == -1);
        check(c.data[0][3].style.background() == style.background());
        var inner = c.panel(new Rect(0, 1, 20, 4), "Tuivory", true, false);
        tree.draw(c, inner, true, false);
        c.setCursor(3, 2, 2);
        check(!c.ansi().contains(" q"));
        check(!c.ansi().contains("\033[?12"));
        for (String line : c.lines()) check(cells(line) <= 20);
      }
    var leaf = new Node("leaf", "x한B");
    leaf.secondary = "DETAIL";
    leaf.count = 0L;
    var detail = new Tree(List.of(new Node("root", "Root"), leaf));
    var canvas = new Canvas(24, 2, new Palette("dark", "truecolor"), "editor");
    var area = new Rect(0, 0, 24, 2);
    for (boolean ascii : List.of(false, true)) {
      detail.draw(canvas, area, true, ascii);
      check(canvas.lines().get(1).stripTrailing().equals((ascii ? "  ." : "  ·") + " x한B (0)  DETAIL"));
      check(canvas.data[1][10].style.equals(canvas.palette.textOnSurface("body", "editor", false)));
      check(canvas.data[1][14].style.equals(canvas.palette.textOnSurface("hint", "editor", false)));
    }
    detail.handle("pan_right", 2);
    detail.draw(canvas, area, true, false);
    check(canvas.lines().get(1).stripTrailing().equals("   B (0)  DETAIL"));
    detail.handle("pan_left", 2);
    detail.handle("down", 2);
    detail.draw(canvas, area, true, false);
    for (var cell : canvas.data[1]) check(cell.style.equals(canvas.palette.style("selection", true)));
    var state = new State();
    state.disabled = true;
    check(!state.editable());
    check(!state.activatable());
  }
}
