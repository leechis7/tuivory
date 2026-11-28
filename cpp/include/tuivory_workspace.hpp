#pragma once
// Internal part of the single tuivory.hpp entry point.
namespace tuivory {
struct Tab {
  std::string id, title;
  bool edited = false, closable = false, disabled = false;
};
struct TabCell {
  std::string id, text;
  int start = 0, width = 0;
  bool active = false, focused = false, disabled = false;
};
class Tabs {
  std::vector<Tab> items_;
  void reconcile() {
    std::vector<std::string> ids;
    for (const auto &t : items_)
      if (!t.disabled)
        ids.push_back(t.id);
    if (std::find(ids.begin(), ids.end(), active) == ids.end())
      active = ids.empty() ? "" : ids.front();
    if (std::find(ids.begin(), ids.end(), focused) == ids.end())
      focused = active;
  }
  static int item_width(const Tab &t) {
    return std::clamp(cells(t.title) + 5, 6, 24);
  }

public:
  std::string active, focused;
  int first = 0;
  explicit Tabs(std::vector<Tab> items) : items_(std::move(items)) {
    std::set<std::string> ids;
    for (const auto &t : items_)
      if (t.id.empty() || !ids.insert(t.id).second)
        throw std::invalid_argument("empty/duplicate tab ID");
    reconcile();
  }

  DropRequest request_drop(const std::string &, const std::string &,
                           const std::string &, const DragOptions &,
                           const DropPolicy & = {}) const;
  DropRequest request_drop(const std::string &, const std::string &,
                           const std::string &) const;
  Tabs apply_drop(const DropRequest &) const;
  DropRequest keyboard_drop(const std::string &, const DragOptions &,
                            const DropPolicy & = {}) const;
  DropRequest keyboard_drop(const std::string &) const;
  const std::vector<Tab> &items() const { return items_; }
  Event handle(const std::string &action) {
    reconcile();
    std::vector<const Tab *> enabled;
    for (const auto &t : items_)
      if (!t.disabled)
        enabled.push_back(&t);
    if (enabled.empty())
      return {};
    int i = 0;
    while (enabled[i]->id != focused)
      i++;
    if (action == "activate") {
      active = focused;
      return {"activate", active, {}};
    }
    if (action == "close")
      return enabled[i]->closable ? Event{"close", focused, {}} : Event{};
    int target = i;
    if (action == "previous")
      target = std::max(0, i - 1);
    else if (action == "next")
      target = std::min(static_cast<int>(enabled.size()) - 1, i + 1);
    else if (action == "first")
      target = 0;
    else if (action == "last")
      target = static_cast<int>(enabled.size()) - 1;
    if (target != i) {
      focused = enabled[target]->id;
      return {"focus", focused, {}};
    }
    return {};
  }
  std::vector<TabCell> layout(int width) {
    reconcile();
    if (width <= 2 || items_.empty())
      return {};
    int target = 0;
    for (std::size_t i = 0; i < items_.size(); i++)
      if (items_[i].id == focused)
        target = static_cast<int>(i);
    first = std::clamp(first, 0, target);
    auto sum = [&](int start) {
      int w = 0;
      for (int i = start; i <= target; i++)
        w += item_width(items_[i]);
      return w;
    };
    while (first < target && sum(first) > width - 2)
      first++;
    while (first > 0 && sum(first - 1) <= width - 2)
      first--;
    std::vector<TabCell> out;
    int x = 1;
    for (std::size_t i = first; i < items_.size() && x < width - 1; i++) {
      const auto &t = items_[i];
      int w = std::min(item_width(t), width - 1 - x);
      if (w < 4 && !out.empty())
        break;
      bool a = t.id == active, f = t.id == focused;
      auto suffix =
          std::string(t.edited ? " *" : "") + (t.closable ? " x" : "");
      auto text = clip(
          std::string(f ? ">" : " ") + (a ? "[" : " ") +
              clip(t.title,
                   std::max(0, w - 3 - static_cast<int>(suffix.size())), true) +
              suffix + (a ? "]" : " "),
          w, true);
      out.push_back({t.id, text, x, w, a, f, t.disabled});
      x += w;
    }
    return out;
  }
  Event click(int x, int width) {
    auto views = layout(width);
    if (x == 0 && first > 0)
      return handle("previous");
    if (width > 0 && x == width - 1 &&
        first + static_cast<int>(views.size()) <
            static_cast<int>(items_.size()))
      return handle("next");
    for (const auto &v : views)
      if (x >= v.start && x < v.start + v.width && !v.disabled) {
        focused = v.id;
        bool close =
            v.text.size() >= 2 && (v.text.substr(v.text.size() - 2) == "x]" ||
                                   v.text.substr(v.text.size() - 2) == "x ");
        if (close &&
            std::any_of(
                items_.begin(), items_.end(),
                [&](const auto &t) { return t.id == v.id && t.closable; }) &&
            x == v.start + cells(v.text) - 2)
          return {"close", v.id, {}};
        active = v.id;
        return {"activate", v.id, {}};
      }
    return {};
  }
  void draw(Canvas &c, Rect r, bool has_focus = true, bool ascii = false) {
    auto views = layout(r.width);
    draw_rail(c, r, views, first, has_focus, ascii);
  }
private:
  friend class DragState;
  static int title_row(int height) { return height >= 3 ? 1 : 0; }
  void draw_rail(Canvas &c, Rect r, const std::vector<TabCell> &views,
                 int start, bool has_focus, bool ascii) const {
    c.fill(r);
    if (r.height <= 0) return;
    const std::string edge = ascii ? "|" : "│", dash = ascii ? "-" : "─";
    const int y = r.y + title_row(r.height);
    const auto border = c.palette.text_on_surface("hint", c.surface_role);
    auto line = [&](int count) {
      std::string out;
      for (int i=0;i<count;++i) out += dash;
      return out;
    };
    if (r.height >= 2) c.write_style(r.x,y+1,line(r.width),border,r.width);
    if (start > 0) c.write_style(r.x,y,"<",border,1);
    if (start + static_cast<int>(views.size()) < static_cast<int>(items_.size()) && r.width > 0)
      c.write_style(r.x+r.width-1,y,">",border,1);
    for (const auto &v : views) {
      const char *role = v.disabled ? "disabled" : v.active ? "selection" : "body";
      const bool focus = has_focus && v.focused;
      const int x=r.x+v.start, w=v.width;
      c.write(x,y,std::string(w,' '),role,focus,w);
      if (w < 4) { c.write(x,y,v.text,role,focus,w); continue; }
      const auto end = v.text.back() == (v.active ? ']' : ' ') ? v.text.size()-1 : v.text.size();
      const auto text = std::string(v.focused ? ">" : " ") + v.text.substr(2,end-2);
      c.write(x,y,edge,role,focus,1);
      c.write(x+1,y,text,role,focus,w-2);
      c.write(x+w-1,y,edge,role,focus,1);
      if (r.height >= 3)
        c.write_style(x,r.y,(ascii ? "+" : "┌")+line(w-2)+(ascii ? "+" : "┐"),border,w);
      if (r.height >= 2 && v.active) {
        c.fill({x,y+1,w,1});
        c.write_style(x,y+1,ascii ? "+" : "┘",border,1);
        c.write_style(x+w-1,y+1,ascii ? "+" : "└",border,1);
      }
    }
  }
};
struct SplitLayout {
  int first = 0, divider = 0, second = 0;
  bool compact = false;
};
class Split {
public:
  int preferred = 0, first_min = 1, second_min = 1;
  Split(int first = 1, int second = 1, int size = 0)
      : preferred(size), first_min(std::max(1, first)),
        second_min(std::max(1, second)) {}
  SplitLayout layout(int total) const {
    if (total < 0)
      throw std::invalid_argument("negative split size");
    if (static_cast<long long>(total) <
        static_cast<long long>(first_min) + second_min + 1)
      return {0, 0, total, true};
    int first = std::clamp(preferred ? preferred : (total - 1) / 2, first_min,
                           total - 1 - second_min);
    return {first, 1, total - first - 1, false};
  }
  bool resize(int total, int position) {
    auto old = layout(total);
    if (old.compact)
      return false;
    preferred = std::clamp(position, first_min, total - 1 - second_min);
    return old.first != preferred;
  }
};
enum class SplitSide { neither, first, second };

class SplitControl {
  SplitSide side_ = SplitSide::neither;
  double ratio_ = 0;
  bool pressed_ = false, moved_ = false;
  int start_ = 0, total_ = 0;

public:
  SplitSide collapsed() const { return side_; }
  bool captured() const { return pressed_; }
  bool dragging() const { return pressed_ && moved_; }
  void cancel_pointer() { pressed_ = moved_ = false; }
  bool visible_focus(bool active_second) const {
    return side_ == SplitSide::neither ? active_second : side_ == SplitSide::first;
  }
  SplitLayout layout(const Split &split, int total) const {
    if (side_ != SplitSide::neither && total > 0) {
      int first = side_ == SplitSide::first ? 0 : total - 1;
      return {first, 1, total - 1 - first, false};
    }
    auto old = split.layout(total);
    if (ratio_ && !old.compact) {
      auto scaled = split;
      scaled.preferred = std::max(1, static_cast<int>(ratio_ * (total - 1) + .5));
      return scaled.layout(total);
    }
    return old;
  }
  bool toggle(const Split &split, int total, SplitSide side) {
    cancel_pointer();
    if (side_ != SplitSide::neither) side_ = SplitSide::neither;
    else if (side == SplitSide::first || side == SplitSide::second) {
      auto old = layout(split, total);
      if (!ratio_ && !old.compact) ratio_ = double(old.first) / (total - 1);
      side_ = side;
    } else return false;
    return true;
  }
  bool resize(Split &split, int total, int position) {
    auto old = layout(split, total);
    if (side_ != SplitSide::neither || old.compact) return false;
    split.resize(total, position);
    ratio_ = 0;
    return split.preferred != old.first;
  }
  bool pointer(Split &split, int total, int position, bool inside, std::string_view action, SplitSide side) {
    if (action == "cancel") {
      bool had = captured();
      cancel_pointer();
      return had;
    }
    if (action == "down") {
      cancel_pointer();
      auto old = layout(split, total);
      if (!inside || old.divider != 1 || position != old.first) return false;
      pressed_ = true;
      start_ = position;
      total_ = total;
      return true;
    }
    if (!pressed_ || (action != "move" && action != "up")) return false;
    if (total != total_) { cancel_pointer(); return true; }
    moved_ = moved_ || action == "move" || position != start_ || !inside;
    if (moved_) resize(split, total, position);
    if (action == "up") {
      bool click = !moved_;
      cancel_pointer();
      if (click) toggle(split, total, side);
    }
    return true;
  }
};

inline std::string_view split_glyph(bool rows, bool ascii, bool grip, SplitSide side,
                                    SplitSide collapsed = SplitSide::neither) {
  if (collapsed != SplitSide::neither) side = collapsed;
  if (grip && side != SplitSide::neither) {
    bool first = (side == SplitSide::first) != (collapsed != SplitSide::neither);
    if (rows) return ascii ? (first ? "^" : "v") : (first ? "↑" : "↓");
    return ascii ? (first ? "<" : ">") : (first ? "‹" : "›");
  }
  return rows ? (ascii ? "-" : "─") : (ascii ? "|" : "│");
}

struct LineRun {
  std::string text, role, id;
  int start = 0, width = 0;
};
struct LineLayout {
  std::vector<LineRun> runs;
  std::size_t omitted = 0;
  std::string text() const {
    std::string out;
    for (const auto &r : runs)
      out += r.text;
    return out;
  }
  std::string hit(int x) const {
    for (const auto &r : runs)
      if (x >= r.start && x < r.start + r.width)
        return r.id;
    return {};
  }
  void draw(Canvas &canvas, Rect area) const {
    canvas.fill(area);
    for (const auto &r : runs)
      canvas.write(area.x + r.start, area.y, r.text, r.role, false,
                   std::max(0, area.width - r.start));
  }
};
struct PathItem {
  std::string id, label;
};
inline std::string tail_cells(const std::string &text, int width) {
  if (cells(text) <= width)
    return clip(text, width);
  if (width <= 0)
    return {};
  const auto gs = graphemes(text);
  std::size_t start = gs.size();
  int used = 0;
  while (start > 0 && used + gs[start - 1].width <= width - 1)
    used += gs[--start].width;
  std::string out = "~";
  for (; start < gs.size(); start++)
    out += gs[start].text;
  return out;
}
inline LineLayout breadcrumbs(const std::vector<PathItem> &items, int width) {
  LineLayout out;
  if (items.empty() || width <= 0)
    return out;
  int x = 0;
  auto add = [&](const std::string &text, const std::string &id,
                 const std::string &role) {
    auto value = clip(text, cells(text));
    out.runs.push_back({value, role, id, x, cells(value)});
    x += cells(value);
  };
  std::int64_t full = 3 * static_cast<std::int64_t>(items.size() - 1);
  for (const auto &p : items)
    full += cells(p.label);
  if (full <= width) {
    for (std::size_t i = 0; i < items.size(); i++) {
      if (i)
        add(" / ", "", "hint");
      add(items[i].label, items[i].id, i + 1 == items.size() ? "body" : "hint");
    }
    return out;
  }
  const auto &last = items.back();
  std::string prefix;
  if (items.size() > 2 &&
      cells(items.front().label) + 9 + cells(last.label) <= width) {
    add(items.front().label, items.front().id, "hint");
    prefix = " / ... / ";
  } else if (items.size() > 1 && width >= 7)
    prefix = "... / ";
  add(prefix, "", "hint");
  add(tail_cells(last.label, width - x), last.id, "body");
  return out;
}
struct StatusItem {
  std::string id, text, role = "hint";
  int priority = 0;
};
inline LineLayout status_line(std::vector<StatusItem> items, int width) {
  std::stable_sort(
      items.begin(), items.end(),
      [](const auto &a, const auto &b) { return a.priority > b.priority; });
  LineLayout out;
  out.omitted = items.size();
  if (width <= 0)
    return out;
  int x = 0;
  std::size_t included = 0;
  auto add = [&](const std::string &text, const std::string &role,
                 const std::string &id) {
    out.runs.push_back({text, role, id, x, cells(text)});
    x += cells(text);
  };
  for (std::size_t i = 0; i < items.size(); i++) {
    const auto &item = items[i];
    int reserve =
        i + 1 < items.size()
            ? static_cast<int>(
                  std::string(" +" + std::to_string(items.size() - i - 1))
                      .size())
            : 0;
    std::string sep = included ? " | " : "",
                prefix = item.role == "error" || item.role == "warning" ? "! "
                         : item.role == "edited"                        ? "* "
                         : item.role == "success"                       ? "+ "
                         : item.role == "info"                          ? "i "
                                                                        : "",
                text = prefix + clip(item.text, cells(item.text));
    int needed = cells(sep) + cells(text);
    if (needed + reserve > width - x) {
      if (included)
        break;
      int available = width - reserve > 0 ? width - reserve : width;
      text = available == 1 && !prefix.empty() ? prefix.substr(0, 1)
                                               : clip(text, available, true);
      sep.clear();
    }
    if (!sep.empty())
      add(sep, "hint", "");
    add(text, item.role.empty() ? "body" : item.role, item.id);
    included++;
    if (needed + reserve > width)
      break;
  }
  out.omitted = items.size() - included;
  const auto marker = " +" + std::to_string(out.omitted);
  if (out.omitted && x + static_cast<int>(marker.size()) <= width)
    add(marker, "hint", "");
  return out;
}
} // namespace tuivory
