#include "tuivory.hpp"
#include <cassert>
static void menu_presentation(const std::string &theme, const std::string &colors,
                              bool en, bool ascii) {
  using namespace tuivory;
  MenuItem file, edit, open, off;
  file.id = "file";
  file.label = en ? "File" : "파일";
  file.mnemonic = "f";
  edit.id = "edit";
  edit.label = en ? "Edit" : "편집";
  edit.mnemonic = "e";
  open = file;
  open.id = "open";
  open.parent = "file";
  open.shortcut = "Ctrl+O";
  off.id = "off";
  off.parent = "file";
  off.label = "X";
  off.disabled = true;
  MenuItem copy;
  copy.id = "copy";
  copy.parent = "edit";
  copy.label = "Copy";
  Menu menu({file, edit, open, off, copy});
  Canvas c(40, 9, Palette(theme, colors), "editor");
  const auto base = c.palette.style("menu.surface"), selected = c.palette.style("menu.selection"),
             disabled = c.palette.style("menu.disabled");
  assert(base.background != selected.background && base.foreground != base.background);
  assert(disabled.background == base.background && disabled.foreground != base.background);
  assert(disabled.foreground != base.foreground || disabled.dim);
  auto check_cell = [&](int x, int y, const std::string &glyph, const std::string &role) {
    const auto &cell = c.data[y][x];
    assert(cell.text == glyph && cell.style.sgr() == c.palette.style(role).sgr());
  };
  menu.draw_bar(c, {0, 0, 40, 1});
  const auto joined = en ? file.label : file.label + "(F)";
  assert(c.data[0][2].style.underline == en && !c.data[0][3].style.underline);
  assert(c.lines()[0].find(joined) != std::string::npos);
  const int boundary = 1 + cells(joined) + 2;
  assert(menu.bar_click(boundary - 1, 40).id == "file");
  assert(menu.bar_click(boundary, 40).id == "edit");
  assert(menu.bar_layout(7).next);
  assert(menu.bar_click(6,7).id == "@overflow");
  assert(menu.handle_bar("overflow").id == "@overflow");
  assert(menu.open("@overflow","editor").kind == "open" && menu.overflow_opened());
  assert(menu.click_id("edit").kind == "open");
  assert(menu.click_id("copy").return_id == "editor");
  assert(menu.bar_click(0,1).id == "@overflow");
  const auto bar = menu.bar_layout(40);
  assert(!bar.previous && bar.cells.size() == 2 && bar.cells[1].start == boundary);
  const Rect source{36, 5, 1, 1}, bar_area{2, 0, 40, 1};
  assert(menu.popup_anchor(bar_area, source).x == source.x);
  menu.open("edit", "editor");
  auto anchor = menu.popup_anchor(bar_area, source);
  assert(anchor.x == bar_area.x + boundary && anchor.y == bar_area.y && anchor.height == 1);
  menu.open("", "preview");
  assert(menu.click_id("file").kind == "open");
  anchor = menu.popup_anchor(bar_area, source);
  assert(anchor.x == source.x && anchor.y == source.y && anchor.width == source.width);
  menu.open("file", "editor");
  assert(menu.content_size() == std::make_pair(cells(joined) + 2 + 1 + 6, 2));
  auto rows = menu.layout(menu.content_size().first, 2, ascii);
  assert(rows.size() == 2 && rows[0].text.find(joined) != std::string::npos &&
         rows[0].text.find("Ctrl+O") != std::string::npos);
  const Rect popup{2, 1, 26, 7};
  menu.draw_popup(c, popup, "", 1, ascii);
  check_cell(2, 1, ascii ? "+" : "╔", "menu.surface");
  menu.draw_popup(c, popup, "", 1, ascii, MenuBorder::Single);
  check_cell(2, 1, ascii ? "+" : "┌", "menu.surface");
  c.write(1, 2, "한", "editor");
  c.write(27, 2, "한", "editor");
  auto content = menu.draw_popup(c, popup, "한글한글한글한글한글한글한글", 1, ascii,
                                 MenuBorder::Double);
  check_cell(2, 1, ascii ? "+" : "╔", "menu.surface");
  check_cell(27, 1, ascii ? "+" : "╗", "menu.surface");
  check_cell(2, 7, ascii ? "+" : "╚", "menu.surface");
  check_cell(27, 7, ascii ? "+" : "╝", "menu.surface");
  check_cell(2, 2, ascii ? "|" : "║", "menu.surface");
  check_cell(3, 2, " ", "menu.surface");
  check_cell(4, 3, ">", "menu.selection");
  assert(c.data[3][6].style.underline == en && !c.data[3][7].style.underline);
  check_cell(15, 3, " ", "menu.selection");
  check_cell(25, 3, "O", "menu.selection");
  check_cell(25, 4, " ", "menu.disabled");
  check_cell(25, 5, " ", "menu.surface");
  check_cell(39, 0, " ", "menu.surface");
  assert(c.data[2][1].text == " " && c.data[2][28].owner == -1);
  assert(menu.click(0, 1, content.height).kind.empty() && menu.opened());
  auto event = menu.click(content.width - 1, 0, content.height);
  assert(event.kind == "activate" && event.return_id == "editor" && !menu.opened());
}

int main() {
  using namespace tuivory;
  Tree tree({{"r", "Root"},
             {"g", "Group", "r"},
             {"a", "한글 👩‍💻", "g"},
             {"z", "Other"}});
  assert(tree.handle("right", 3).kind == "expand");
  assert(tree.handle("down", 3).id == "g");
  assert(tree.handle("right", 3).kind == "expand");
  assert(tree.handle("right", 3).id == "a");
  assert(tree.handle("left", 3).id == "g");
  assert(tree.handle("left", 3).kind == "collapse");
  assert(cells("한글 👩‍💻") == 7);
  for (const auto &bad : {"\xf8\x90\x80\x80", "\xc0\xaf", "\xed\xa0\x80",
                          "\xf4\x90\x80\x80", "\xe2\x82"}) {
    bool rejected = false;
    try {
      (void)cells(bad);
    } catch (const std::invalid_argument &) {
      rejected = true;
    }
    assert(rejected);
  }
  for (const auto &theme : {"dark", "light", "blackwhite"})
    for (const auto &colors : {"8", "16", "256", "truecolor"}) {
      for (bool en : {false, true})
        for (bool ascii : {false, true})
          menu_presentation(theme, colors, en, ascii);
      Canvas c(20, 5, Palette(theme, colors));
      c.write(0, 0, "한글💻abc");
      auto style = c.data[0][0].style;
      c.write(1, 0, " X", "selection", false, 2);
      assert(c.data[0][0].text == " ");
      assert(c.data[0][0].style.background == style.background);
      assert(c.data[0][3].text == " ");
      assert(c.data[0][3].owner == -1);
      assert(c.data[0][3].style.background == style.background);
      auto inner = c.panel({0, 1, 20, 4}, "Tuivory", true);
      tree.draw(c, inner);
      c.set_cursor(3, 2);
      const auto ansi = c.ansi();
      assert(ansi.find(" q") == std::string::npos);
      assert(ansi.find("\033[?12") == std::string::npos);
      for (const auto &line : c.lines())
        assert(cells(line) <= 20);
    }
  {
    Tree leaf({{"root", "Root"}, {"leaf", "x한B", "", "DETAIL", "", "", 0}});
    Canvas canvas(24, 2, Palette("dark", "truecolor"), "editor");
    const Rect area{0, 0, 24, 2};
    for (bool ascii : {false, true}) {
      leaf.draw(canvas, area, true, ascii);
      assert(canvas.lines()[1].find(ascii ? "  . x한B (0)  DETAIL" : "  · x한B (0)  DETAIL") == 0);
      assert(canvas.data[1][10].style.foreground == canvas.palette.text_on_surface("body","editor").foreground);
      assert(canvas.data[1][14].style.foreground == canvas.palette.text_on_surface("hint","editor").foreground);
    }
    leaf.handle("pan_right", 2);
    leaf.draw(canvas, area);
    assert(canvas.lines()[1].find("   B (0)  DETAIL") == 0);
    leaf.handle("pan_left", 2);
    leaf.handle("down", 2);
    leaf.draw(canvas, area);
    auto selection = canvas.palette.style("selection", true);
    for (const auto &cell : canvas.data[1]) {
      assert(cell.style.background == selection.background);
      assert(cell.style.underline);
    }
  }
  State s;
  s.disabled = true;
  assert(!s.editable());
  assert(!s.activatable());
}
