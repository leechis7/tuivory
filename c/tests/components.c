#include "tuivory.h"
#include <assert.h>
#include <stdlib.h>
#include <string.h>
/* Compare the public ANSI buffer for one cell to the expected semantic style. */
static void check_tree_cell(TuiCanvas *source, int x, const char *glyph,
                            const char *role, int focused) {
  TuiCanvas *actual = tui_canvas_new(1, 1, "dark", "truecolor");
  TuiCanvas *expected = tui_canvas_new(1, 1, "dark", "truecolor");
  assert(actual && expected && tui_canvas_surface(expected, "editor") == TUI_OK);
  assert(tui_canvas_blit(actual, source, (TuiRect){x, 1, 1, 1}, 0, 0) == TUI_OK);
  assert(tui_canvas_write(expected, 0, 0, glyph, role, focused, 1) == TUI_OK);
  char *a = tui_canvas_ansi(actual), *b = tui_canvas_ansi(expected);
  assert(a && b && !strcmp(a, b));
  tui_string_free(a);
  tui_string_free(b);
  tui_canvas_free(actual);
  tui_canvas_free(expected);
}

static void tree_presentation(void) {
  TuiNode nodes[] = {{.id = "root", .name = "Root"},
                     {.id = "leaf", .name = "x한B", .secondary = "DETAIL", .has_count = 1}};
  TuiTree *tree = tui_tree_new(nodes, 2);
  TuiCanvas *c = tui_canvas_new(24, 2, "dark", "truecolor");
  TuiRect area = {0, 0, 24, 2};
  assert(tree && c && tui_canvas_surface(c, "editor") == TUI_OK);
  for (int ascii = 0; ascii <= 1; ++ascii) {
    assert(tui_tree_draw(tree, c, area, 1, ascii) == TUI_OK);
    char *line = tui_canvas_line(c, 1);
    assert(strstr(line, ascii ? "  . x한B (0)  DETAIL" : "  · x한B (0)  DETAIL") == line);
    tui_string_free(line);
    check_tree_cell(c, 10, "0", "body", 0);
    check_tree_cell(c, 14, "D", "hint", 0);
  }
  tui_tree_handle(tree, "pan_right", 2);
  assert(tui_tree_draw(tree, c, area, 1, 0) == TUI_OK);
  char *line = tui_canvas_line(c, 1);
  assert(strstr(line, "   B (0)  DETAIL") == line);
  tui_string_free(line);
  tui_tree_handle(tree, "pan_left", 2);
  tui_tree_handle(tree, "down", 2);
  assert(tui_tree_draw(tree, c, area, 1, 0) == TUI_OK);
  check_tree_cell(c, 14, "D", "selection", 1);
  check_tree_cell(c, 23, " ", "selection", 1);
  tui_tree_free(tree);
  tui_canvas_free(c);
}

static void menu_cell(TuiCanvas *source, int x, int y, const char *theme,
                      const char *profile, const char *glyph, const char *role) {
  TuiCanvas *actual = tui_canvas_new(1, 1, theme, profile);
  TuiCanvas *expected = tui_canvas_new(1, 1, theme, profile);
  assert(actual && expected);
  assert(tui_canvas_blit(actual, source, (TuiRect){x, y, 1, 1}, 0, 0) == TUI_OK);
  assert(tui_canvas_write(expected, 0, 0, glyph, role, 0, 1) == TUI_OK);
  char *a = tui_canvas_ansi(actual), *b = tui_canvas_ansi(expected);
  assert(a && b && !strcmp(a, b));
  tui_string_free(a);
  tui_string_free(b);
  tui_canvas_free(actual);
  tui_canvas_free(expected);
}

static void menu_presentation(const char *theme, const char *profile, int en,
                              int ascii) {
  const char *label = en ? "File" : "파일", *joined = en ? "File" : "파일(F)";
  TuiMenuItem items[] = {{.id="file", .label=label, .mnemonic="f"},
                         {.id="edit", .label=en ? "Edit" : "편집", .mnemonic="e"},
                         {.id="open", .parent="file", .label=label, .mnemonic="f", .shortcut="Ctrl+O"},
                         {.id="off", .parent="file", .label="X", .disabled=1},
                         {.id="copy", .parent="edit", .label="Copy"}};
  TuiMenu *m = tui_menu_new(items, 5);
  TuiCanvas *c = tui_canvas_new(40, 9, theme, profile);
  TuiStyle base, selected, disabled;
  assert(m && c && tui_canvas_surface(c, "editor") == TUI_OK);
  assert(tui_style(theme, profile, "menu.surface", 0, &base) == TUI_OK);
  assert(tui_style(theme, profile, "menu.selection", 0, &selected) == TUI_OK);
  assert(tui_style(theme, profile, "menu.disabled", 0, &disabled) == TUI_OK);
  assert(base.background != selected.background && base.foreground != base.background);
  assert(disabled.background == base.background && disabled.foreground != base.background);
  assert(disabled.foreground != base.foreground || disabled.dim);
  assert(tui_menu_draw_bar(m, c, (TuiRect){0, 0, 40, 1}) == TUI_OK);
  if (en) {
    char *ansi = tui_canvas_ansi(c);
    assert(ansi && strstr(ansi, ";4mF"));
    tui_string_free(ansi);
  }
  char *line = tui_canvas_line(c, 0);
  assert(strstr(line, joined));
  tui_string_free(line);
  int boundary = 1 + tui_cells(joined) + 2;
  assert(!strcmp(tui_menu_bar_click(m, boundary - 1, 40).id, "file"));
  assert(!strcmp(tui_menu_bar_click(m, boundary, 40).id, "edit"));
  TuiMenuBarLayout bar;
  assert(tui_menu_bar_layout(m, 7, &bar) == TUI_OK && bar.next);
  assert(!strcmp(tui_menu_bar_click(m, 6, 7).id, "@overflow"));
  assert(!strcmp(tui_menu_handle_bar(m, "overflow", "").id, "@overflow"));
  assert(!strcmp(tui_menu_open(m, "@overflow", "editor").kind, "open"));
  assert(tui_menu_overflow_opened(m));
  assert(!strcmp(tui_menu_click_id(m, "edit").kind, "open"));
  assert(!strcmp(tui_menu_click_id(m, "copy").return_id, "editor"));
  assert(!strcmp(tui_menu_bar_click(m, 0, 1).id, "@overflow"));
  assert(tui_menu_bar_layout(m, 40, &bar) == TUI_OK && !bar.previous);
  assert(bar.count == 2 && bar.cells[1].start == boundary);
  TuiRect source = {36, 5, 1, 1}, bar_area = {2, 0, 40, 1};
  assert(tui_menu_popup_anchor(m, bar_area, source).x == source.x);
  assert(tui_menu_open(m, "edit", "editor").result == TUI_OK);
  TuiRect anchor = tui_menu_popup_anchor(m, bar_area, source);
  assert(anchor.x == bar_area.x + boundary && anchor.y == bar_area.y && anchor.height == 1);
  assert(tui_menu_open(m, "", "preview").result == TUI_OK);
  assert(!strcmp(tui_menu_click_id(m, "file").kind, "open"));
  anchor = tui_menu_popup_anchor(m, bar_area, source);
  assert(anchor.x == source.x && anchor.y == source.y && anchor.width == source.width);
  assert(tui_menu_open(m, "file", "editor").result == TUI_OK);
  int width, height;
  assert(tui_menu_content_size(m, &width, &height) == TUI_OK);
  assert(width == tui_cells(joined) + 2 + 1 + 6 && height == 2);
  const TuiMenuRow *rows;
  size_t count;
  assert(tui_menu_layout(m, width, height, ascii, &rows, &count) == TUI_OK);
  assert(count == 2 && strstr(rows[0].text, joined) && strstr(rows[0].text, "Ctrl+O"));
  TuiRect popup = {2, 1, 26, 7}, content;
  assert(tui_menu_draw_popup(m, c, popup, "", 1, ascii, &content) == TUI_OK);
  menu_cell(c, 2, 1, theme, profile, ascii ? "+" : "╔", "menu.surface");
  assert(tui_menu_draw_popup_with_border(m, c, popup, "", 1, ascii,
                                        TUI_MENU_BORDER_SINGLE, &content) == TUI_OK);
  menu_cell(c, 2, 1, theme, profile, ascii ? "+" : "┌", "menu.surface");
  assert(tui_canvas_write(c, 1, 2, "한", "editor", 0, 2) == TUI_OK);
  assert(tui_canvas_write(c, 27, 2, "한", "editor", 0, 2) == TUI_OK);
  assert(tui_menu_draw_popup_with_border(m, c, popup, "한글한글한글한글한글한글한글",
                                         1, ascii, TUI_MENU_BORDER_DOUBLE, &content) == TUI_OK);
  menu_cell(c, 2, 1, theme, profile, ascii ? "+" : "╔", "menu.surface");
  menu_cell(c, 27, 1, theme, profile, ascii ? "+" : "╗", "menu.surface");
  menu_cell(c, 2, 7, theme, profile, ascii ? "+" : "╚", "menu.surface");
  menu_cell(c, 27, 7, theme, profile, ascii ? "+" : "╝", "menu.surface");
  menu_cell(c, 2, 2, theme, profile, ascii ? "|" : "║", "menu.surface");
  menu_cell(c, 3, 2, theme, profile, " ", "menu.surface");
  menu_cell(c, 4, 3, theme, profile, ">", "menu.selection");
  if (en) {
    char *ansi = tui_canvas_ansi(c);
    assert(ansi && strstr(ansi, ";4mF") && strstr(strstr(ansi, ";4mF") + 4, ";4mF"));
    tui_string_free(ansi);
  }
  menu_cell(c, 15, 3, theme, profile, " ", "menu.selection");
  menu_cell(c, 25, 3, theme, profile, "O", "menu.selection");
  menu_cell(c, 25, 4, theme, profile, " ", "menu.disabled");
  menu_cell(c, 25, 5, theme, profile, " ", "menu.surface");
  menu_cell(c, 39, 0, theme, profile, " ", "menu.surface");
  line = tui_canvas_line(c, 2);
  assert(!strstr(line, "한") && tui_cells(line) == 40);
  tui_string_free(line);
  assert(!strcmp(tui_menu_click(m, 0, 1, content.height).kind, ""));
  assert(tui_menu_opened(m));
  TuiMenuEvent event = tui_menu_click(m, content.width - 1, 0, content.height);
  assert(!strcmp(event.kind, "activate") && !strcmp(event.return_id, "editor"));
  assert(!tui_menu_opened(m));
  tui_canvas_free(c);
  tui_menu_free(m);
}
int main(void) {
  tree_presentation();
  TuiNode nodes[] = {{.id = "r", .name = "Root"},
                     {.id = "g", .name = "Group", .parent = "r"},
                     {.id = "a", .name = "한글 👩‍💻", .parent = "g"},
                     {.id = "z", .name = "Other"}};
  TuiTree *t = tui_tree_new(nodes, 4);
  assert(t);
  assert(!strcmp(tui_tree_handle(t, "right", 3).kind, "expand"));
  assert(!strcmp(tui_tree_handle(t, "down", 3).id, "g"));
  assert(!strcmp(tui_tree_handle(t, "right", 3).kind, "expand"));
  assert(!strcmp(tui_tree_handle(t, "right", 3).id, "a"));
  assert(!strcmp(tui_tree_handle(t, "left", 3).id, "g"));
  assert(!strcmp(tui_tree_handle(t, "left", 3).kind, "collapse"));
  assert(tui_cells("한글 👩‍💻") == 7);
  assert(tui_cells("\xff") == -1);
  assert(tui_cells("\xf8\x90\x80\x80") == -1);
  assert(tui_cells("\xc0\xaf") == -1);
  assert(tui_cells("\xed\xa0\x80") == -1);
  assert(tui_cells("\xf4\x90\x80\x80") == -1);
  assert(tui_cells("\xe2\x82") == -1);
  const char *themes[] = {"dark", "light", "blackwhite"},
             *profiles[] = {"8", "16", "256", "truecolor"};
  for (int th = 0; th < 3; th++)
    for (int p = 0; p < 4; p++) {
      for (int en = 0; en <= 1; en++)
        for (int ascii = 0; ascii <= 1; ascii++)
          menu_presentation(themes[th], profiles[p], en, ascii);
      TuiCanvas *c = tui_canvas_new(20, 5, themes[th], profiles[p]);
      assert(c);
      assert(tui_canvas_write(c, 0, 0, "한글💻abc", "body", 0, 20) == TUI_OK);
      char *line = tui_canvas_line(c, 0);
      assert(strstr(line, "한글💻abc"));
      tui_string_free(line);
      assert(tui_canvas_write(c, 1, 0, " X", "selection", 0, 2) == TUI_OK);
      line = tui_canvas_line(c, 0);
      assert(!strncmp(line, "  X ", 4));
      tui_string_free(line);
      TuiRect r = tui_canvas_panel(c, (TuiRect){0, 1, 20, 4}, "Tuivory", 1, 0);
      assert(tui_tree_draw(t, c, r, 1, 0) == TUI_OK);
      tui_canvas_cursor(c, 3, 2, 2);
      char *ansi = tui_canvas_ansi(c);
      assert(ansi);
      assert(!strstr(ansi, " q"));
      assert(!strstr(ansi, "\033[?12"));
      tui_string_free(ansi);
      for (int y = 0; y < 5; y++) {
        line = tui_canvas_line(c, y);
        assert(tui_cells(line) <= 20);
        tui_string_free(line);
      }
      tui_canvas_free(c);
    }
  TuiState s = {.disabled = 1};
  assert(!tui_state_editable(s));
  assert(!tui_state_activatable(s));
  tui_tree_free(t);
  tui_canvas_free(NULL);
  tui_tree_free(NULL);
  tui_string_free(NULL);
}
