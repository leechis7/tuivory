import { cells, clean, graphemes } from "./index.js";
import type { Canvas, Node, Tree } from "./index.js";

export function drawTreeRow(
  tree: Tree, canvas: Canvas, x: number, y: number, width: number, node: Node,
  expanded: boolean, focused: boolean, ascii: boolean,
): void {
  const selected = tree.selected === node.id;
  const mainRole = selected ? "selection" : "body";
  if (selected)
    canvas.write(x, y, ">".padEnd(width), mainRole, focused, width);

  let arrow = ascii ? "." : "·";
  if (tree.branches.has(node.id))
    arrow = expanded ? (ascii ? "v" : "▾") : (ascii ? ">" : "▸");
  const icon = ascii ? node.ascii_icon : node.icon;
  const primary = "  ".repeat(tree.depth.get(node.id)!) + arrow + " "
    + (icon ? icon + " " : "") + (node.name ?? "")
    + (node.count !== undefined ? " (" + node.count + ")" : "");

  let column = 2 - tree.horizontal;
  for (const [label, role] of [
    [primary, mainRole], ["  " + (node.secondary ?? ""), selected ? "selection" : "hint"],
  ]) {
    if (column >= width) break;
    let visible = label;
    if (column < 2) {
      const glyphs = graphemes(clean(label));
      let start = 0;
      while (start < glyphs.length && column < 2)
        column += cells(glyphs[start++]);
      visible = glyphs.slice(start).join("");
    }
    if (visible && column < width) {
      canvas.write(x + column, y, visible, role, selected && focused, width - column);
      column += cells(visible);
    }
  }
}
