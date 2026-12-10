import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as ui from "../dist/index.js";
const f = JSON.parse(
  readFileSync(new URL("../../design/menu-cases.json", import.meta.url)),
);
for (const c of f.scenarios) {
  const m = new ui.Menu(f.items);
  assert.equal(m.open(c.root, c.caller).kind, "open");
  for (const s of c.steps) {
    const e = m.handle(s.action, s.value ?? "", 5);
    assert.deepEqual([e.kind, e.id, e.returnId], [s.event, s.id, c.caller]);
    assert.equal(m.opened, !s.closed);
    if (m.opened) {
      assert.equal(m.focused, s.focus ?? "");
      assert.deepEqual(m.path, s.path ?? []);
    }
  }
}
const m = new ui.Menu(f.items);
m.open("file", "origin");
m.handle("next");
m.handle("activate");
m.handle("next");
const before = m.path;
assert.throws(() => m.setItems([...f.items, f.items[0]]));
assert.deepEqual(m.path, before);
m.setItems(f.items);
assert.equal(m.focused, "deep");
const changed = structuredClone(f.items);
changed[4].disabled = true;
assert.equal(m.setItems(changed).kind, "close");
assert.equal(m.opened, false);
for (const items of [
  [{ id: "@back" }],
  [{ id: "unicode", mnemonic: "K" }],
  [
    { id: "a", parent: "b" },
    { id: "b", parent: "a" },
  ],
  [{ id: "a", parent: "missing" }],
  [
    { id: "a", mnemonic: "f" },
    { id: "b", mnemonic: "F" },
  ],
  [
    { id: "a", separator: true },
    { id: "b", parent: "a" },
  ],
])
  assert.throws(() => new ui.Menu(items));
m.setItems(f.items);
m.open("file", "editor");
for (const ascii of [false, true])
  for (let width = 0; width < 90; width++)
    for (let height = 0; height < 12; height++) {
      const rows = m.layout(width, height, ascii);
      assert.ok(rows.length <= height);
      for (const r of rows) {
        assert.ok(ui.cells(r.text) <= width);
        for (const s of r.spans) {
          assert.ok(s.start + s.width <= width);
          assert.ok(ui.cells(s.text) <= s.width);
        }
      }
      for (const c of m.barLayout(width).cells) {
        assert.ok(c.start + c.width <= width);
        assert.ok(ui.cells(c.text) <= c.width);
      }
    }
for (let width = 0; width < 40; width++)
  for (let height = 0; height < 20; height++) {
    const v = ui.rect(3, 2, width, height),
      r = ui.menuPlacement(ui.rect(70, 18, 1, 1), v, 40, 20);
    assert.ok(r.x >= v.x && r.x + r.width <= v.x + v.width);
    assert.ok(r.y >= v.y && r.y + r.height <= v.y + v.height);
  }
for (const theme of ["dark", "light", "blackwhite"])
  for (const colors of ["8", "16", "256", "truecolor"]) {
    const c = new ui.Canvas(40, 12, new ui.Palette(theme, colors));
    m.draw(c, ui.rect(1, 1, 38, 10), false);
    assert.equal(c.cursor, null);
    assert.deepEqual(c.data.flat().filter(cell => cell.style.underline).map(cell => cell.text), ["R"]);
    assert.equal(m.clickId("off").kind, "");
  }
console.log(
  "Menu shared hierarchy, return requests, atomic validation, clipping/placement and selection-only rendering passed",
);
const { MenuDemo } = await import("../examples/menu-host.mjs");
for (const theme of ["dark", "light", "blackwhite"])
  for (const colors of ["8", "16", "256", "truecolor"])
    for (const ascii of [false, true]) {
      const host = new MenuDemo(true, true),
        c = new ui.Canvas(72, 18, new ui.Palette(theme, colors));
      host.draw(c, ui.rect(1, 1, 70, 15), ascii);
      assert.equal(c.cursor, null);
      assert.equal(host.focus.depth, 1);
      const initial = host.editor.value;
      host.pointer(2, 1, 0);
      host.handle("insert", "z");
      assert.equal(host.editor.value, initial);
      host.pointer(65, 13, 2);
      host.draw(c, ui.rect(1, 1, 70, 15), ascii);
      assert.ok(
        host.content.x >= 1 && host.content.x + host.content.width <= 71,
      );
      host.handle("cancel");
      assert.equal(host.focus.depth, 0);
      assert.equal(host.focus.focused, "editor");
      host.handle("insert", "z");
      assert.notEqual(host.editor.value, initial);
      host.draw(c, ui.rect(1, 1, 70, 15), ascii);
      assert.ok(c.cursor);
    }
for (let w = 0; w < 12; w++)
  for (let h = 0; h < 8; h++) {
    const menu = new ui.Menu([{ id: "a", label: "A" }]);
    menu.open("");
    const r = menu.drawPopup(
      new ui.Canvas(12, 8),
      ui.rect(0, 0, w, h),
      "Popup",
      99999,
    );
    assert.ok(r.width >= 0 && r.width <= w && r.height >= 0 && r.height <= h);
  }
console.log(
  "Menu example background blocking, right-click placement, scope return and restored real cursor passed",
);

{
  const row = new ui.List([{ id: "long", label: "abcdefghijklmnop" }]).layout(
    8,
    1,
  )[0];
  assert.equal(ui.cells(row.text), 8);
  assert.ok(row.text.endsWith("~"));
}

for (const theme of ["dark", "light", "blackwhite"])
  for (const colors of ["8", "16", "256", "truecolor"]) {
    const p = new ui.Palette(theme, colors);
    const normal = p.style("menu.surface"), selected = p.style("menu.selection"), disabled = p.style("menu.disabled");
    assert.notEqual(normal.background, p.style("surface").background);
    assert.notEqual(normal.background, selected.background);
    assert.equal(normal.background, disabled.background);
    assert.notDeepEqual(normal, disabled);
    for (const english of [false, true])
      for (const ascii of [false, true]) {
        const demo = new MenuDemo(english), menu = demo.menu;
        const c = new ui.Canvas(72, 18, p), area = ui.rect(1, 0, 70, 17);
        demo.draw(c, area, ascii);
        const label = english ? "File" : "파일(F)";
        assert.ok(c.lines()[0].includes(label));
        assert.ok(!c.lines()[0].includes("File(F)"));
        assert.equal(c.data[0][3].style.underline, english);
        assert.equal(c.data[0][4].style.underline, false);
        const [first, edit] = menu.barLayout(area.width).cells;
        assert.equal(first.width, ui.cells(label) + 2);
        assert.equal(first.start + first.width, edit.start);
        assert.equal(menu.barClick(edit.start - 1, area.width).id, "file");
        demo.pointer(area.x + edit.start, area.y, 0);
        for (const width of [14, 70]) {
          demo.draw(c, ui.rect(area.x, area.y, width, area.height), ascii);
          const active = menu.barLayout(width).cells.find(cell => cell.focused);
          assert.equal(demo.popup.x, Math.min(area.x + (active?.start ?? width - 1), area.x + width - demo.popup.width));
        }
        assert.deepEqual(menu.path, ["edit"]);
        menu.open("file", "editor");
        menu.drawPopup(c, ui.rect(1, 2, 24, 9), "", 1, ascii);
        assert.equal(c.data[2][1].text, ascii ? "+" : "╔");
        for (const border of ["single", "double"]) {
          assert.equal(menu.focus("new"), true);
          c.write(0, 2, "界".repeat(15));
          const content = menu.drawPopup(c, ui.rect(1, 2, 24, 9), "[x]가".repeat(12), 1, ascii, border);
          assert.equal(c.data[2][1].text, ascii ? "+" : border === "double" ? "╔" : "┌");
          assert.equal(c.data[2][24].text, ascii ? "+" : border === "double" ? "╗" : "┐");
          for (const x of [0, 25]) assert.equal(c.data[2][x].text, " ");
          assert.deepEqual(c.data[3][2].style, normal);
          assert.deepEqual(c.data[content.y][content.x].style, selected);
          assert.equal(c.data[content.y][content.x + 2].style.underline, english);
          assert.deepEqual(c.data[content.y + 2][content.x].style, disabled);
          assert.deepEqual(c.data[0][70].style, normal);
          assert.equal(menu.click(0, 2).kind, "");
          assert.equal(menu.handle("mnemonic", "r").kind, "open");
          assert.equal(menu.path.at(-1), "recent");
          menu.handle("back");
        }
        assert.equal(menu.close().returnId, "editor");
        demo.sync();
        assert.equal(demo.focus.focused, "editor");
      }
  }

{
  const label = "긴 파일 이름.long.txt", shortcut = "Ctrl+Alt+Shift+Enter then Ctrl+O";
  const menu = new ui.Menu([
    {id: "file", label: "파일", mnemonic: "f"},
    {id: "open", label, parent: "file", mnemonic: "o", shortcut, icon: "界", ascii_icon: "[doc]", secondary: "설명"},
  ]);
  const bar = ui.rect(3, 1, 64, 1), source = ui.rect(22, 8, 1, 1);
  menu.open("", "editor");
  menu.handle("mnemonic", "f");
  assert.deepEqual(menu.popupAnchor(bar, source), source);
  const [width] = menu.contentSize();
  assert.equal(width, ui.cells("  [doc] " + label + "(O)  설명 " + shortcut));
  const row = menu.layout(width, 6, true).find(r => r.id === "open");
  assert.ok(row.text.endsWith(shortcut));
  assert.ok(row.text.includes(label + "(O)"));
  menu.open("file", "editor");
  assert.deepEqual(menu.popupAnchor(bar, source), ui.rect(4, 1, ui.cells(" 파일(F) "), 1));
}

{
  const menu = new ui.Menu([{id:"file",label:"File",mnemonic:"f"},{id:"edit",label:"편집",mnemonic:"e"},
                            {id:"off",label:"Unavailable",disabled:true}]);
  assert.deepEqual(menu.barLayout(24).cells.map(c=>c.text), ["File", "편집(E)", "Unavailable"]);
  assert.equal(menu.barClick(4,24).kind,"");
  assert.deepEqual(menu.barLayout(9).cells.map(c=>c.id), ["file"]);
  assert.equal(menu.barClick(8,9).id, "@overflow");
  assert.equal(menu.handleBar("overflow").id, "@overflow");
  assert.equal(menu.open("@overflow","editor").kind, "open");
  assert.equal(menu.overflowOpened, true);
  assert.equal(menu.focus("file") || menu.focus("off"), false);
  assert.equal(menu.focused,"edit");
  assert.equal(menu.handle("activate").returnId,"editor");
  assert.equal(menu.barClick(0,1).id,"@overflow");
  assert.equal(menu.barLayout(40).next,false);
}
