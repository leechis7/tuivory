#pragma once
namespace tuivory {
enum class MenuBorder { Single, Double };
struct MenuItem {
  std::string id, parent, label, secondary, shortcut, mnemonic, icon,
      ascii_icon;
  bool disabled = false, separator = false;
};
struct MenuEvent {
  std::string kind, id, return_id;
};
struct MenuSpan {
  int start = 0, width = 0;
  std::string text, role;
};
struct MenuRow {
  std::string id, text, role;
  std::vector<MenuSpan> spans;
  bool focused = false;
};
struct MenuBarCell {
  std::string id, text, role;
  int start = 0, width = 0;
  bool focused = false;
};
struct MenuBarLayout {
  std::vector<MenuBarCell> cells;
  bool previous = false, next = false;
};
class Menu {
  struct Data {
    std::map<std::string, std::size_t> index;
    std::map<std::string, std::vector<std::string>> children;
  };
  std::vector<MenuItem> items_;
  Data data_;
  std::vector<std::string> path_;
  std::map<std::string, std::string> focus_;
  std::map<std::string, int> tops_;
  bool opened_ = false, context_ = false;
  std::string caller_, bar_;
  int width_ = 0;
  std::vector<std::string> bar_overflow_, overflow_;
  std::vector<MenuRow> hits_;
  static std::string lower(std::string s) {
    for (auto &c : s)
      if (c >= 'A' && c <= 'Z')
        c = static_cast<char>(c + ('a' - 'A'));
    return s;
  }
  static bool mnemonic(const std::string &s) {
    return s.size() == 1 &&
           ((s[0] >= 'A' && s[0] <= 'Z') || (s[0] >= 'a' && s[0] <= 'z') ||
            (s[0] >= '0' && s[0] <= '9'));
  }
  static Data validate(const std::vector<MenuItem> &items) {
    if (items.size() > 10000)
      throw std::invalid_argument("too many menu items");
    Data d;
    std::set<std::pair<std::string, std::string>> keys;
    for (std::size_t n = 0; n < items.size(); n++) {
      const auto &i = items[n];
      if (i.id.empty() || i.id[0] == '@' || !d.index.emplace(i.id, n).second)
        throw std::invalid_argument("invalid menu ID");
      for (const auto *s : {&i.id, &i.parent, &i.label, &i.secondary,
                            &i.shortcut, &i.icon, &i.ascii_icon})
        cells(*s);
      if (!i.mnemonic.empty() &&
          (!mnemonic(i.mnemonic) || i.separator ||
           !keys.insert({i.parent, lower(i.mnemonic)}).second))
        throw std::invalid_argument("invalid sibling mnemonic");
      d.children[i.parent].push_back(i.id);
    }
    for (const auto &i : items) {
      if (i.separator && d.children.count(i.id))
        throw std::invalid_argument("separator children");
      std::set<std::string> seen{i.id};
      auto parent = i.parent;
      int depth = 1;
      while (!parent.empty()) {
        auto it = d.index.find(parent);
        if (it == d.index.end() || !seen.insert(parent).second ||
            items[it->second].separator)
          throw std::invalid_argument("invalid parent/cycle");
        if (++depth > 32)
          throw std::invalid_argument("menu depth exceeds32");
        parent = items[it->second].parent;
      }
    }
    return d;
  }
  std::vector<std::string> children(const std::string &p) const {
    auto it = data_.children.find(p);
    return it == data_.children.end() ? std::vector<std::string>{} : it->second;
  }
  std::vector<std::string> popup_ids(const std::string &parent) const {
    return parent.empty() && !overflow_.empty() ? overflow_ : children(parent);
  }
  bool popup_usable(const std::string &id, const std::string &parent) const {
    return usable(id, parent) && (!parent.empty() || overflow_.empty() ||
        std::find(overflow_.begin(), overflow_.end(), id) != overflow_.end());
  }
  bool usable(const std::string &id, const std::string &p) const {
    auto it = data_.index.find(id);
    if (it == data_.index.end())
      return false;
    const auto &i = items_[it->second];
    return i.parent == p && !i.disabled && !i.separator;
  }
  std::string first(const std::string &p) const {
    for (const auto &id : children(p))
      if (usable(id, p))
        return id;
    return "";
  }
  std::string parent() const { return path_.empty() ? "" : path_.back(); }
  bool back_allowed() const {
    return path_.size() > 1 || (context_ && !path_.empty());
  }
  void reconcile() {
    auto p = parent(), id = focused_id();
    if (id == "@back" && back_allowed())
      return;
    if (!popup_usable(id, p)) {
      std::string candidate;
      for (const auto &entry : popup_ids(p))
        if (usable(entry,p)) { candidate = entry; break; }
      focus_[p] = candidate.empty() && back_allowed() ? "@back" : candidate;
    }
  }
  MenuEvent event(std::string kind, std::string id = "") const {
    return {std::move(kind), std::move(id), caller_};
  }
  MenuEvent finish(std::string kind, std::string id = "") {
    opened_ = false;
    overflow_.clear();
    path_.clear();
    hits_.clear();
    return event(std::move(kind), std::move(id));
  }
  MenuEvent enter(std::string id) {
    path_.push_back(id);
    reconcile();
    return event("open", id);
  }
  MenuEvent switch_root(bool next) {
    auto ids = children("");
    ids.erase(
        std::remove_if(ids.begin(), ids.end(),
                       [&](const std::string &id) { return !usable(id, ""); }),
        ids.end());
    if (ids.empty())
      return {};
    auto found = std::find(ids.begin(), ids.end(), bar_);
    std::size_t at = found == ids.end() ? 0 : found - ids.begin(),
                step = next ? 1 : ids.size() - 1;
    for (std::size_t n = 0; n < ids.size(); n++) {
      at = (at + step) % ids.size();
      if (ids[at] != bar_ && !children(ids[at]).empty())
        return open(ids[at], caller_);
    }
    return {};
  }
  static std::size_t mnemonic_index(const MenuItem &item) {
    if (item.mnemonic.empty() ||
        std::any_of(item.label.begin(), item.label.end(), [](unsigned char c) { return c > 127; }))
      return std::string::npos;
    return lower(item.label).find(lower(item.mnemonic));
  }
  static std::string label(const MenuItem &i) {
    auto key = i.mnemonic;
    for (auto &c : key)
      if (c >= 'a' && c <= 'z')
        c = static_cast<char>(c - ('a' - 'A'));
    return i.label + (key.empty() || mnemonic_index(i) != std::string::npos ? "" : "(" + key + ")");
  }
  static std::string row_prefix(const MenuItem &i, bool current, bool ascii) {
    const auto &icon = ascii ? (i.ascii_icon.empty() && !i.icon.empty() ? "*" : i.ascii_icon) : i.icon;
    return std::string(current ? "> " : "  ") + (icon.empty() ? "" : icon + " ") +
           (i.id == "@back" ? "< " : "");
  }
  static std::string row_text(const MenuItem &i, bool current, bool ascii) {
    return row_prefix(i, current, ascii) + label(i) +
           (i.secondary.empty() ? "" : "  " + i.secondary);
  }
  static void draw_mnemonic(Canvas &canvas, int x, int y, const MenuItem &item,
                            const std::string &role, const std::string &text, int prefix) {
    auto index = mnemonic_index(item);
    if (item.disabled || index == std::string::npos)
      return;
    int at = prefix + static_cast<int>(index);
    auto visible = clip(text, at + 1);
    if (cells(text) > at && !visible.empty() && visible.back() == item.label[index])
      canvas.write(x + at, y, item.label.substr(index, 1), role, true, 1);
  }
  std::vector<MenuItem> rows() const {
    std::vector<MenuItem> out;
    if (back_allowed()) {
      MenuItem b;
      b.id = "@back";
      b.label = back_label;
      out.push_back(b);
      MenuItem separator;
      separator.separator = true;
      out.push_back(separator);
    }
    for (const auto &id : popup_ids(parent()))
      out.push_back(items_[data_.index.at(id)]);
    return out;
  }

public:
  std::string back_label = "Back", empty_label = "(empty)";
  explicit Menu(std::vector<MenuItem> items) { set_items(std::move(items)); }
  const std::vector<MenuItem> &items() const { return items_; }
  bool overflow_opened() const { return !overflow_.empty(); }
  bool opened() const { return opened_; }
  const std::vector<std::string> &path() const { return path_; }
  std::string focused_id() const {
    auto it = focus_.find(parent());
    return it == focus_.end() ? "" : it->second;
  }
  std::string return_id() const { return caller_; }
  std::string bar_focused_id() const { return bar_; }
  std::string title() const {
    std::string out;
    for (const auto &id : path_) {
      if (!out.empty())
        out += " / ";
      out += clean(items_[data_.index.at(id)].label);
    }
    return out;
  }
  MenuEvent set_items(std::vector<MenuItem> items) {
    auto data = validate(items);
    items_ = std::move(items);
    data_ = std::move(data);
    for (auto it = focus_.begin(); it != focus_.end();)
      if (!it->first.empty() && !data_.index.count(it->first))
        it = focus_.erase(it);
      else
        ++it;
    for (auto it = tops_.begin(); it != tops_.end();)
      if (!it->first.empty() && !data_.index.count(it->first))
        it = tops_.erase(it);
      else
        ++it;
    hits_.clear();
    if (!usable(bar_, ""))
      bar_ = first("");
    bar_overflow_.clear();
    if (!overflow_.empty()) return close();
    for (std::size_t n = 0; n < path_.size(); n++)
      if (!usable(path_[n], n ? path_[n - 1] : "") ||
          children(path_[n]).empty())
        return close();
    if (opened_)
      reconcile();
    return {};
  }
  MenuEvent open(std::string id = "", std::string caller = "") {
    std::vector<std::string> path;
    bool overflow = id == "@overflow";
    if (overflow && bar_overflow_.empty()) return {};
    auto at = overflow ? std::string{} : id;
    while (!at.empty()) {
      auto it = data_.index.find(at);
      if (it == data_.index.end())
        return {};
      const auto &i = items_[it->second];
      if (i.disabled || i.separator)
        return {};
      path.insert(path.begin(), at);
      at = i.parent;
    }
    overflow_ = overflow ? bar_overflow_ : std::vector<std::string>{};
    caller_ = std::move(caller);
    path_ = std::move(path);
    hits_.clear();
    for (std::size_t n = 0; n < path_.size(); n++)
      focus_[n ? path_[n - 1] : ""] = path_[n];
    context_ = id.empty() || overflow;
    opened_ = true;
    if (!path_.empty())
      bar_ = path_.front();
    if (!id.empty() && !overflow && children(id).empty())
      return finish("activate", id);
    reconcile();
    return event("open", id);
  }
  MenuEvent close() { return opened_ ? finish("close") : MenuEvent{}; }
  MenuEvent back() {
    if (!opened_)
      return {};
    if (!back_allowed())
      return close();
    path_.pop_back();
    reconcile();
    return event("back", parent());
  }
  bool focus(const std::string &id) {
    if (!opened_)
      return false;
    if ((id == "@back" && back_allowed()) || popup_usable(id, parent())) {
      focus_[parent()] = id;
      return true;
    }
    return false;
  }
  MenuEvent handle(std::string action, const std::string &value = "",
                   int height = 10) {
    if (!opened_)
      return {};
    reconcile();
    auto p = parent(), id = focused_id();
    if (action == "cancel" || action == "back")
      return back();
    if (action == "close")
      return close();
    if (action == "left")
      return back_allowed() ? back()
             : context_     ? MenuEvent{}
                            : switch_root(false);
    if (action == "right") {
      if (popup_usable(id, p) && !children(id).empty())
        return enter(id);
      return !back_allowed() && !context_ ? switch_root(true) : MenuEvent{};
    }
    if (action == "activate") {
      if (id == "@back")
        return back();
      if (!popup_usable(id, p))
        return {};
      return children(id).empty() ? finish("activate", id) : enter(id);
    }
    if (action == "mnemonic") {
      if (!mnemonic(value))
        return {};
      for (const auto &candidate : popup_ids(p)) {
        const auto &i = items_[data_.index.at(candidate)];
        if (usable(candidate, p) && !i.mnemonic.empty() &&
            lower(i.mnemonic) == lower(value)) {
          focus_[p] = candidate;
          return handle("activate", "", height);
        }
      }
      return {};
    }
    std::vector<std::string> ids;
    if (back_allowed())
      ids.push_back("@back");
    for (const auto &candidate : popup_ids(p))
      if (usable(candidate, p))
        ids.push_back(candidate);
    if (ids.empty())
      return {};
    auto found = std::find(ids.begin(), ids.end(), id);
    std::size_t at = found == ids.end() ? 0 : found - ids.begin(),
                step = static_cast<std::size_t>(height > 1 ? height - 1 : 1);
    if (action == "previous" || action == "up")
      at = (at + ids.size() - 1) % ids.size();
    else if (action == "next" || action == "down")
      at = (at + 1) % ids.size();
    else if (action == "first" || action == "home")
      at = 0;
    else if (action == "last" || action == "end")
      at = ids.size() - 1;
    else if (action == "page_up")
      at = at > step ? at - step : 0;
    else if (action == "page_down")
      at = std::min(ids.size() - 1, at + step);
    else
      return {};
    focus_[p] = ids[at];
    return event("focus", ids[at]);
  }
  MenuEvent handle_bar(std::string action, const std::string &value = "") {
    if (action == "overflow")
      return bar_overflow_.empty() ? MenuEvent{} : MenuEvent{"open_request", "@overflow", ""};
    auto ids = children("");
    ids.erase(
        std::remove_if(ids.begin(), ids.end(),
                       [&](const std::string &id) { return !usable(id, ""); }),
        ids.end());
    if (ids.empty())
      return {};
    auto found = std::find(ids.begin(), ids.end(), bar_);
    std::size_t at = found == ids.end() ? 0 : found - ids.begin();
    if (action == "previous" || action == "left")
      at = (at + ids.size() - 1) % ids.size();
    else if (action == "next" || action == "right")
      at = (at + 1) % ids.size();
    else if (action == "first" || action == "home")
      at = 0;
    else if (action == "last" || action == "end")
      at = ids.size() - 1;
    else if (action == "activate" || action == "down")
      return {"open_request", ids[at], ""};
    else if (action == "mnemonic") {
      if (!mnemonic(value))
        return {};
      for (const auto &id : ids) {
        const auto &i = items_[data_.index.at(id)];
        if (!i.mnemonic.empty() && lower(i.mnemonic) == lower(value)) {
          bar_ = id;
          return {"open_request", id, ""};
        }
      }
      return {};
    } else
      return {};
    bar_ = ids[at];
    return {"focus", bar_, ""};
  }
  MenuEvent click_id(const std::string &id) {
    return focus(id) ? handle("activate") : MenuEvent{};
  }
  MenuEvent click(int x, int y, int height = 10) {
    if (!opened_ || x < 0 || x >= width_ || y < 0 || y >= height ||
        static_cast<std::size_t>(y) >= hits_.size())
      return {};
    return click_id(hits_[y].id);
  }
  std::pair<int, int> content_size() const {
    auto data = rows();
    int width = data.empty() ? std::max(12, cells(clean(empty_label))) : 12;
    for (const auto &i : data) {
      if (i.separator)
        continue;
      int body = std::max(cells(row_text(i, false, false)), cells(row_text(i, false, true)));
      int shortcut = cells(clean(i.shortcut));
      int arrow = children(i.id).empty() ? 0 : 2;
      width = std::max(width, body + shortcut + (shortcut > 0) + arrow);
    }
    return {std::min(width, 4096), std::max(1, static_cast<int>(data.size()))};
  }
  std::vector<MenuRow> layout(int width, int height, bool ascii = false) {
    hits_.clear();
    width_ = width = std::max(0, std::min(65535, width));
    height = std::max(0, std::min(4096, height));
    if (!opened_ || !width || !height)
      return {};
    reconcile();
    auto data = rows();
    if (data.empty()) {
      hits_.push_back({"", clip(empty_label, width, true), "menu.surface", {}, false});
      return hits_;
    }
    int at = 0;
    for (std::size_t n = 0; n < data.size(); n++)
      if (data[n].id == focused_id())
        at = static_cast<int>(n);
    auto p = parent();
    int top = std::min(tops_[p], at);
    if (at >= top + height)
      top = at - height + 1;
    top = std::min(top, std::max(0, static_cast<int>(data.size()) - height));
    tops_[p] = top;
    for (int n = top; n < std::min(top + height, static_cast<int>(data.size()));
         n++) {
      const auto &i = data[n];
      if (i.separator) {
        std::string line;
        for (int x = 0; x < width; x++)
          line += ascii ? "-" : "─";
        hits_.push_back({"", line, "menu.surface", {}, false});
        continue;
      }
      bool current = i.id == focused_id();
      auto role = i.disabled ? "menu.disabled" : current ? "menu.selection" : "menu.surface";
      auto text = row_text(i, current, ascii);
      auto suffix = children(i.id).empty() ? "" : ascii ? " >" : " ›";
      auto shortcut = clean(i.shortcut);
      int available = width - cells(text) - cells(suffix) - 1;
      int reserve = std::min(std::max(available, width / 3), cells(shortcut));
      std::string tail =
          reserve ? " " + clip(shortcut, reserve) + suffix : suffix;
      int tw = std::min(width, cells(tail));
      auto left = clip(text, width - tw, true);
      std::vector<MenuSpan> spans = {{0, width, left, role}};
      if (tw)
        spans.push_back({width - tw, tw, clip(tail, tw), role});
      auto combined = left +
                      std::string(std::max(0, width - tw - cells(left)), ' ') +
                      clip(tail, tw);
      hits_.push_back({i.id, combined, role, std::move(spans), current});
    }
    return hits_;
  }
  void draw(Canvas &c, Rect r, bool ascii = false) {
    if (!opened_)
      return;
    c.fill(r, "menu.surface");
    auto out = layout(r.width, r.height, ascii);
    for (std::size_t y = 0; y < out.size(); y++) {
      const auto &row = out[y];
      c.fill({r.x, r.y + static_cast<int>(y), r.width, 1}, row.role);
      if (row.spans.empty())
        c.write(r.x, r.y + static_cast<int>(y), row.text, row.role, false,
                r.width, false);
      for (const auto &s : row.spans)
        c.write(r.x + s.start, r.y + static_cast<int>(y), s.text, s.role, false,
                s.width, false);
      auto item = data_.index.find(row.id);
      if (item != data_.index.end() && !row.spans.empty()) {
        const auto &source = items_[item->second];
        draw_mnemonic(c, r.x, r.y + static_cast<int>(y), source, row.role,
                      row.spans.front().text, cells(row_prefix(source, row.focused, ascii)));
      }
    }
  }
  // The host owns placement/visibility; returned coordinates are used for hits.
  Rect draw_popup(Canvas &c, Rect r, const std::string &title = "",
                  int padding = 1, bool ascii = false) {
    return draw_popup(c, r, title, padding, ascii, MenuBorder::Double);
  }
  Rect draw_popup(Canvas &c, Rect r, const std::string &title, int padding,
                  bool ascii, MenuBorder border) {
    if (!opened_)
      return {r.x, r.y, 0, 0};
    auto inner = c.frame(r, title, border == MenuBorder::Double, ascii,
                         "menu.surface", c.palette.style("menu.surface"));
    padding = std::max(0, std::min(4096, padding));
    int px = std::min(padding, inner.width / 2),
        py = std::min(padding, inner.height / 2);
    Rect content{inner.x + px, inner.y + py, std::max(0, inner.width - 2 * px),
                 std::max(0, inner.height - 2 * py)};
    draw(c, content, ascii);
    return content;
  }
  MenuBarLayout bar_layout(int width) {
    MenuBarLayout out;
    bar_overflow_.clear();
    width = std::clamp(width, 0, 65535);
    if (!width) return out;
    std::vector<MenuBarCell> items;
    int compact = -1;
    for (const auto &id : children("")) {
      const auto &item = items_[data_.index.at(id)];
      if (item.separator) continue;
      auto text = clean(label(item));
      int w = std::max(1, cells(text));
      bool focused = id == bar_;
      auto role = item.disabled ? "menu.disabled" : focused ? "menu.selection" : "menu.surface";
      items.push_back({id, std::move(text), role, 0, w, focused});
      compact += w + 1;
    }
    bool padded = compact + static_cast<int>(items.size()) + 3 <= width;
    int x = padded ? 1 : 0;
    int limit = compact > width ? width - 2 : width;
    for (auto it = items.begin(); it != items.end(); ++it) {
      auto &item = *it;
      if (padded) { item.text = " " + item.text + " "; item.width += 2; }
      if (x + item.width > limit) {
        for (; it != items.end(); ++it) bar_overflow_.push_back(it->id);
        break;
      }
      item.start = x;
      x += item.width + (padded ? 0 : 1);
      out.cells.push_back(std::move(item));
    }
    out.next = !bar_overflow_.empty();
    return out;
  }
  Rect popup_anchor(Rect bar, Rect source) {
    if (!opened_ || bar.height <= 0) return source;
    auto layout = bar_layout(bar.width);
    auto anchor_x = [&](int start) { return std::min(bar.x, std::numeric_limits<int>::max() - start) + start; };
    if (bar.width > 0 && (overflow_opened() || (layout.next && !context_ && !path_.empty() &&
        std::find(bar_overflow_.begin(),bar_overflow_.end(),path_[0]) != bar_overflow_.end())))
      return {anchor_x(bar.width - 1), bar.y, 1, 1};
    if (context_ || path_.empty()) return source;
    for (const auto &cell : layout.cells)
      if (cell.id == path_.front()) {
        int x = std::min(bar.x, std::numeric_limits<int>::max() - cell.start) + cell.start;
        return {x, bar.y, cell.width, 1};
      }
    return source;
  }
  MenuEvent bar_click(int x, int width) {
    if (x < 0 || x >= width)
      return {};
    auto l = bar_layout(width);
    if (x == 0 && l.previous)
      return handle_bar("previous");
    if (x + 1 == width && l.next)
      return handle_bar("overflow");
    for (const auto &c : l.cells)
      if (x >= c.start && x < c.start + c.width && usable(c.id, "")) {
        bar_ = c.id;
        return {"open_request", c.id, ""};
      }
    return {};
  }
  void draw_bar(Canvas &c, Rect r) {
    if (r.height <= 0)
      return;
    c.fill({r.x, r.y, r.width, 1}, "menu.surface");
    auto l = bar_layout(r.width);
    for (const auto &cell : l.cells) {
      c.fill({r.x + cell.start, r.y, cell.width, 1}, cell.role);
      c.write(r.x + cell.start, r.y, cell.text, cell.role, false, cell.width,
              false);
      const auto &item = items_[data_.index.at(cell.id)];
      const int padding = (cell.width - std::max(1, cells(label(item)))) / 2;
      draw_mnemonic(c, r.x + cell.start, r.y, item, cell.role, cell.text, padding);
    }
    if (l.previous)
      c.write(r.x, r.y, "<", "menu.surface", false, 1);
    if (l.next)
      c.write(r.x + r.width - 1, r.y, ">", overflow_opened() ||
              std::find(bar_overflow_.begin(), bar_overflow_.end(), bar_) != bar_overflow_.end()
                ? "menu.selection" : "menu.surface", false, 1);
  }
};
inline Rect menu_placement(Rect anchor, Rect viewport, int width, int height) {
  long long vw = std::max(0, viewport.width), vh = std::max(0, viewport.height),
            w = std::min<long long>(std::max(0, width), vw),
            h = std::min<long long>(std::max(0, height), vh),
            x = std::max<long long>(
                viewport.x,
                std::min<long long>(static_cast<long long>(viewport.x) + vw - w,
                                    anchor.x)),
            y = static_cast<long long>(anchor.y) + std::max(0, anchor.height);
  if (y + h > static_cast<long long>(viewport.y) + vh)
    y = static_cast<long long>(anchor.y) - h;
  y = std::max<long long>(
      viewport.y,
      std::min<long long>(static_cast<long long>(viewport.y) + vh - h, y));
  return {static_cast<int>(x), static_cast<int>(y), static_cast<int>(w),
          static_cast<int>(h)};
}
} // namespace tuivory
