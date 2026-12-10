"""Host-controlled focus, menus, geometry, feedback and drag requests."""
from __future__ import annotations
from dataclasses import dataclass, field
from copy import deepcopy
from .drawing import Canvas, Rect, cells, clip, clean, graphemes
from .models import ControlState, Event, Item, List, unique


@dataclass
class FocusTarget:
    id: str
    state: ControlState = field(default_factory=ControlState)
    hidden: bool = False


@dataclass(frozen=True)
class InputRoute:
    scope_id: str
    blocked: bool


@dataclass(frozen=True)
class PopupCloseRequest:
    id: str
    reason: str = 'escape'


class Focus:
    """Host-owned scope stack; empty popups still consume input."""
    def __init__(self,id,targets):
        if not id:raise ValueError('empty root scope')
        unique(targets)
        self.scopes=[dict(id=id,targets=deepcopy(targets),focused='',restore='',dismissible=False)]
        self._reconcile(self.scopes[-1])

    @staticmethod
    def _ids(scope):return [t.id for t in scope['targets'] if not t.hidden and t.state.focusable]

    def _reconcile(self,scope):
        ids=self._ids(scope)
        if scope['focused'] not in ids:scope['focused']=ids[0] if ids else ''

    @property
    def focused(self):return self.scopes[-1]['focused']

    @property
    def scope_id(self):return self.scopes[-1]['id']

    @property
    def depth(self):return len(self.scopes)-1

    def open(self,id,targets,initial='',dismissible=True):
        if not id or len(self.scopes)>=65 or any(s['id']==id for s in self.scopes):raise ValueError('invalid scope or depth')
        unique(targets)
        scope=dict(id=id,targets=deepcopy(targets),focused='',restore=self.focused,dismissible=dismissible)
        self._reconcile(scope)
        if initial:
            if initial not in self._ids(scope):raise ValueError('initial target not focusable')
            scope['focused']=initial
        self.scopes.append(scope)

    def update(self,id,targets):
        unique(targets)
        scope=next((s for s in self.scopes if s['id']==id),None)
        if scope is None:raise ValueError('unknown scope')
        owned=deepcopy(targets)
        scope['targets']=owned;self._reconcile(scope)

    def close(self,id):
        if self.depth==0 or self.scope_id!=id:raise ValueError('only top popup can close')
        restore=self.scopes.pop()['restore'];top=self.scopes[-1]
        if restore in self._ids(top):top['focused']=restore
        else:self._reconcile(top)
        return Event('focus',self.focused)

    def focus(self,id):
        if id not in self._ids(self.scopes[-1]):return False
        self.scopes[-1]['focused']=id;return True

    def move(self,previous=False):
        top=self.scopes[-1];ids=self._ids(top)
        if not ids:top['focused']=''
        else:
            at=ids.index(top['focused']) if top['focused'] in ids else None
            next=((at or 0)+len(ids)-1)%len(ids) if previous else (at+1)%len(ids) if at is not None else 0
            top['focused']=ids[next]
        return self.focused

    def request_close(self):
        return PopupCloseRequest(self.scope_id) if self.depth and self.scopes[-1]['dismissible'] else None

    def route(self,target=''):
        return InputRoute(self.scope_id,bool(target and target!=self.scope_id))

    def blocked(self,scope):return self.route(scope).blocked


@dataclass
class MenuItem(Item):
    mnemonic: str = ''


@dataclass(frozen=True)
class MenuEvent:
    kind: str = ''
    id: str = ''
    return_id: str = ''

    @property
    def data(self):return {'return_id':self.return_id}

    @property
    def text(self):return ''


@dataclass
class MenuSpan:
    start: int
    width: int
    text: str
    role: str


@dataclass
class MenuRow:
    id: str
    text: str
    role: str
    spans: list[MenuSpan] = field(default_factory=list)
    focused: bool = False


@dataclass
class MenuBarCell:
    id: str
    text: str
    role: str
    start: int
    width: int
    focused: bool


@dataclass
class MenuBarLayout:
    cells: list[MenuBarCell] = field(default_factory=list)
    previous: bool = False
    next: bool = False


class Menu:
    def __init__(self,items):
        self._items=[];self._by_id={};self._children={};self._path=[];self._focus={};self._top={}
        self._bar_overflow=[];self._overflow=[]
        self.opened=False;self.context=False;self.return_id='';self.bar=''
        self.back_label='Back';self.empty_label='(empty)';self._hits=[];self._width=0
        self.set_items(items)

    @property
    def items(self):return deepcopy(self._items)

    @staticmethod
    def _validate(items):
        unique(items)
        if len(items)>10000:raise ValueError('too many menu items')
        by_id={i.id:i for i in items};children={};keys=set()
        for i in items:
            if i.id.startswith('@'):raise ValueError('reserved menu ID')
            if i.mnemonic:
                key=i.mnemonic.lower()
                if len(i.mnemonic)!=1 or not i.mnemonic.isascii() or not key.isalnum() or i.separator or (i.parent,key) in keys:raise ValueError('invalid/duplicate mnemonic')
                keys.add((i.parent,key))
            children.setdefault(i.parent,[]).append(i.id)
        for i in items:
            if i.separator and children.get(i.id):raise ValueError('separator cannot have children')
            parent=i.parent;seen={i.id};depth=1
            while parent:
                if parent not in by_id or parent in seen or by_id[parent].separator:raise ValueError('invalid parent/cycle')
                depth+=1
                if depth>32:raise ValueError('menu depth exceeds32')
                seen.add(parent);parent=by_id[parent].parent
        return by_id,children

    def set_items(self,items):
        owned=[deepcopy(i) if isinstance(i,MenuItem) else MenuItem(**vars(i)) for i in items]
        by_id,children=self._validate(owned)
        self._items,self._by_id,self._children=owned,by_id,children
        self._focus={p:id for p,id in self._focus.items() if not p or p in by_id}
        self._top={p:top for p,top in self._top.items() if not p or p in by_id}
        self._hits=[]
        self._bar_overflow=[]
        if not self._usable(self.bar,''):self.bar=self._first('')
        if self._overflow:return self.close()
        for n,id in enumerate(self._path):
            if not self._usable(id,self._path[n-1] if n else '') or not self._children.get(id):return self.close()
        if self.opened:self._reconcile()
        return MenuEvent()

    @property
    def path(self):return list(self._path)

    def _parent(self):return self._path[-1] if self._path else ''

    def _usable(self,id,parent):
        i=self._by_id.get(id)
        return bool(i is not None and i.parent==parent and not i.disabled and not i.separator)

    def _popup_children(self,parent):
        return self._overflow if not parent and self._overflow else self._children.get(parent,[])

    def _popup_usable(self,id,parent):
        return self._usable(id,parent) and (parent or not self._overflow or id in self._overflow)

    def _first(self,parent):return next((id for id in self._children.get(parent,[]) if self._usable(id,parent)),'')

    def _back_allowed(self):return len(self._path)>1 or self.context and bool(self._path)

    def _reconcile(self):
        p=self._parent();id=self._focus.get(p,'')
        if id=='@back' and self._back_allowed():return
        if not self._popup_usable(id,p):self._focus[p]=next((i for i in self._popup_children(p) if self._usable(i,p)), '') or ('@back' if self._back_allowed() else '')

    @property
    def overflow_opened(self):return bool(self._overflow)

    @property
    def focused(self):return self._focus.get(self._parent(),'')

    @property
    def bar_focused(self):return self.bar

    def title(self):return ' / '.join(clean(self._by_id[id].label) for id in self._path)

    def _event(self,kind='',id=''):return MenuEvent(kind,id,self.return_id)

    def _finish(self,kind,id=''):
        self._overflow=[];self.opened=False;self._path=[];self._hits=[];return self._event(kind,id)

    def open(self,id='',return_id=''):
        overflow = self._bar_overflow if id == '@overflow' else []
        if id == '@overflow' and not overflow:return MenuEvent()
        path=[];at='' if overflow else id
        while at:
            item=self._by_id.get(at)
            if item is None or item.disabled or item.separator:return MenuEvent()
            path.insert(0,at);at=item.parent
        self.return_id=return_id;self._path=path;self._hits=[]
        for n,child in enumerate(path):self._focus[path[n-1] if n else '']=child
        self._overflow=overflow;self.context=not id or bool(overflow);self.opened=True
        if path:self.bar=path[0]
        if id and not overflow and not self._children.get(id):return self._finish('activate',id)
        self._reconcile();return self._event('open',id)

    def close(self):return self._finish('close') if self.opened else MenuEvent()

    def back(self):
        if not self.opened:return MenuEvent()
        if not self._back_allowed():return self.close()
        self._path.pop();self._reconcile();return self._event('back',self._parent())

    def focus(self,id):
        if not self.opened:return False
        if id=='@back' and self._back_allowed() or self._popup_usable(id,self._parent()):self._focus[self._parent()]=id;return True
        return False

    def _enter(self,id):
        self._path.append(id);self._reconcile();return self._event('open',id)

    def _switch_root(self,next):
        ids=[id for id in self._children.get('',[]) if self._usable(id,'')]
        if not ids:return MenuEvent()
        at=ids.index(self.bar) if self.bar in ids else 0;step=1 if next else len(ids)-1
        for _ in ids:
            at=(at+step)%len(ids)
            if ids[at]!=self.bar and self._children.get(ids[at]):return self.open(ids[at],self.return_id)
        return MenuEvent()

    def handle(self,action,value='',height=10):
        if not self.opened:return MenuEvent()
        self._reconcile();p=self._parent();id=self.focused
        if action in ('cancel','back'):return self.back()
        if action=='close':return self.close()
        if action=='left':return self.back() if self._back_allowed() else MenuEvent() if self.context else self._switch_root(False)
        if action=='right':
            if self._popup_usable(id,p) and self._children.get(id):return self._enter(id)
            return self._switch_root(True) if not self._back_allowed() and not self.context else MenuEvent()
        if action=='activate':
            if id=='@back':return self.back()
            if not self._popup_usable(id,p):return MenuEvent()
            return self._enter(id) if self._children.get(id) else self._finish('activate',id)
        if action=='mnemonic':
            if len(value)!=1 or not value.isascii() or not value.isalnum():return MenuEvent()
            for candidate in self._popup_children(p):
                item=self._by_id[candidate]
                if self._popup_usable(candidate,p) and item.mnemonic and item.mnemonic.lower()==value.lower():self._focus[p]=candidate;return self.handle('activate','',height)
            return MenuEvent()
        ids=(['@back'] if self._back_allowed() else [])+[id for id in self._popup_children(p) if self._usable(id,p)]
        if not ids:return MenuEvent()
        at=ids.index(id) if id in ids else 0
        if action in ('previous','up'):at=(at+len(ids)-1)%len(ids)
        elif action in ('next','down'):at=(at+1)%len(ids)
        elif action in ('first','home'):at=0
        elif action in ('last','end'):at=len(ids)-1
        elif action=='page_up':at=max(0,at-max(1,height-1))
        elif action=='page_down':at=min(len(ids)-1,at+max(1,height-1))
        else:return MenuEvent()
        self._focus[p]=ids[at];return self._event('focus',ids[at])

    def handle_bar(self,action,value=''):
        if action == 'overflow':return MenuEvent('open_request','@overflow') if self._bar_overflow else MenuEvent()
        ids=[id for id in self._children.get('',[]) if self._usable(id,'')]
        if not ids:return MenuEvent()
        at=ids.index(self.bar) if self.bar in ids else 0
        if action in ('previous','left'):at=(at+len(ids)-1)%len(ids)
        elif action in ('next','right'):at=(at+1)%len(ids)
        elif action in ('first','home'):at=0
        elif action in ('last','end'):at=len(ids)-1
        elif action in ('activate','down'):return MenuEvent('open_request',ids[at])
        elif action=='mnemonic':
            if len(value)!=1 or not value.isascii() or not value.isalnum():return MenuEvent()
            for id in ids:
                item=self._by_id[id]
                if item.mnemonic and item.mnemonic.lower()==value.lower():self.bar=id;return MenuEvent('open_request',id)
            return MenuEvent()
        else:return MenuEvent()
        self.bar=ids[at];return MenuEvent('focus',self.bar)

    def click_id(self,id):return self.handle('activate') if self.focus(id) else MenuEvent()

    def click(self,x,y=None,height=10):
        if isinstance(x,str):return self.click_id(x)
        if not self.opened or x<0 or x>=self._width or y is None or y<0 or y>=min(height,len(self._hits)):return MenuEvent()
        return self.click_id(self._hits[y].id)

    @staticmethod
    def _mnemonic_index(item):
        return item.label.lower().find(item.mnemonic.lower()) if item.mnemonic and item.label.isascii() else -1

    def _label(self, item):
        suffix = '(' + item.mnemonic.upper() + ')' if item.mnemonic and self._mnemonic_index(item) < 0 else ''
        return item.label + suffix

    def _rows(self):
        return ([MenuItem('@back',self.back_label),MenuItem('',separator=True)] if self._back_allowed() else [])+[self._by_id[id] for id in self._popup_children(self._parent())]

    @staticmethod
    def _row_prefix(item, selected, ascii):
        icon = (item.ascii_icon or ('*' if item.icon else '')) if ascii else item.icon
        prefix = ('> ' if selected else '  ') + (icon + ' ' if icon else '')
        return prefix + ('< ' if item.id == '@back' else '')

    def _row_text(self, item, selected, ascii):
        return self._row_prefix(item, selected, ascii) + self._label(item) + ('  ' + item.secondary if item.secondary else '')

    def content_size(self):
        rows = self._rows()
        width = 12 if rows else max(12, cells(self.empty_label))
        for item in rows:
            if item.separator:
                continue
            body = max(cells(self._row_text(item, False, ascii)) for ascii in (False, True))
            shortcut = cells(item.shortcut)
            width = max(width, body + (1 + shortcut if shortcut else 0) +
                        (2 if self._children.get(item.id) else 0))
        return min(width, 4096), max(1, len(rows))

    def layout(self,width,height,ascii=False):
        self._hits=[];self._width=max(0,min(width,65535));height=max(0,min(height,4096));width=self._width
        if not self.opened or not width or not height:return []
        self._reconcile();rows=self._rows()
        if not rows:self._hits=[MenuRow('',clip(self.empty_label,width,True),'menu.surface')];return self._hits
        at=next((n for n,i in enumerate(rows) if i.id==self.focused),0);p=self._parent();top=min(self._top.get(p,0),at)
        if at>=top+height:top=at-height+1
        top=min(top,max(0,len(rows)-height));self._top[p]=top
        for i in rows[top:top+height]:
            if i.separator:self._hits.append(MenuRow('',('-' if ascii else '─')*width,'menu.surface'));continue
            current=i.id==self.focused;role='menu.disabled' if i.disabled else 'menu.selection' if current else 'menu.surface'
            text=self._row_text(i,current,ascii)
            suffix=(' >' if ascii else ' ›') if self._children.get(i.id) else ''
            shortcut=clean(i.shortcut)
            available = width - cells(text) - cells(suffix) - 1
            reserve = min(max(width // 3, available), cells(shortcut))
            tail=(' '+clip(shortcut,reserve)+suffix) if reserve else suffix;tw=min(width,cells(tail))
            left=clip(text,width-tw,True);spans=[MenuSpan(0,width,left,role)]
            if tw:spans.append(MenuSpan(width-tw,tw,clip(tail,tw),role))
            combined=left+' '*max(0,width-tw-cells(left))+clip(tail,tw)
            self._hits.append(MenuRow(i.id,combined,role,spans,current))
        return self._hits

    def _draw_mnemonic(self, canvas, x, y, id, role, text, prefix_width):
        item = self._by_id.get(id)
        index = self._mnemonic_index(item) if item and not item.disabled else -1
        if index >= 0:
            offset = prefix_width + index
            glyph = item.label[index]
            if clip(text, offset + 1).endswith(glyph) and cells(text) > offset:
                canvas.write(x + offset, y, glyph, role, focused=True, width=1)

    def draw(self,canvas,rect,*,ascii=False):
        if not self.opened:return
        canvas.fill(rect,'menu.surface')
        for y,row in enumerate(self.layout(rect.width,rect.height,ascii)):
            canvas.fill(Rect(rect.x,rect.y+y,rect.width,1),row.role)
            if not row.spans:canvas.write(rect.x,rect.y+y,row.text,row.role,width=rect.width,preserve_background=False)
            for span in row.spans:
                canvas.write(rect.x+span.start,rect.y+y,span.text,span.role,width=span.width,preserve_background=False)
            item = self._by_id.get(row.id)
            if item and row.spans:
                prefix_width = cells(self._row_prefix(item, row.focused, ascii))
                self._draw_mnemonic(canvas, rect.x, rect.y+y, row.id, row.role, row.spans[0].text, prefix_width)

    def draw_popup(self, canvas, rect, title='', *, padding=1, ascii=False, border='double'):
        """Draw inside the host's rectangle; return the content hit-test rectangle."""
        if not self.opened:
            return Rect(rect.x, rect.y, 0, 0)
        if border not in ('single', 'double'):
            raise ValueError("menu border must be 'single' or 'double'")
        inner = canvas._frame(rect, title, border == 'double', ascii,
                              'menu.surface', canvas.palette.style('menu.surface'))
        padding = max(0, min(4096, int(padding)))
        px, py = min(padding, inner.width // 2), min(padding, inner.height // 2)
        content = Rect(inner.x + px, inner.y + py,
                       max(0, inner.width - 2 * px), max(0, inner.height - 2 * py))
        self.draw(canvas, content, ascii=ascii)
        return content

    def bar_layout(self, width):
        width = max(0, min(width, 65535))
        out = MenuBarLayout()
        self._bar_overflow = []
        if not width:
            return out
        items = []
        for id in self._children.get('', []):
            item = self._by_id[id]
            if not item.separator:
                text = clean(self._label(item))
                items.append((item, text, max(1, cells(text))))
        compact = sum(w + 1 for _, _, w in items) - 1
        padded = compact + len(items) + 3 <= width
        x = 1 if padded else 0
        limit = width - 2 if compact > width else width
        for index, (item, text, w) in enumerate(items):
            if padded:
                text, w = ' ' + text + ' ', w + 2
            if x + w > limit:
                self._bar_overflow = [hidden.id for hidden, _, _ in items[index:]]
                break
            current = item.id == self.bar
            role = 'menu.disabled' if item.disabled else 'menu.selection' if current else 'menu.surface'
            out.cells.append(MenuBarCell(item.id, text, role, x, w, current))
            x += w + (0 if padded else 1)
        out.next = bool(self._bar_overflow)
        return out

    def popup_anchor(self, bar: Rect, source: Rect) -> Rect:
        """Use the open root's visible bar cells, or keep the source anchor."""
        if not self.opened or bar.height <= 0:
            return source
        layout = self.bar_layout(bar.width)
        if bar.width > 0 and (self._overflow or (layout.next and not self.context and self._path and self._path[0] in self._bar_overflow)):
            return Rect(bar.x + bar.width - 1, bar.y, 1, 1)
        if not self.context and self._path:
            for cell in layout.cells:
                if cell.id == self._path[0]:
                    return Rect(bar.x + cell.start, bar.y, cell.width, 1)
        return source

    def bar_click(self,x,width):
        if x<0 or x>=width:return MenuEvent()
        layout=self.bar_layout(width)
        if x==0 and layout.previous:return self.handle_bar('previous')
        if x+1==width and layout.next:return self.handle_bar('overflow')
        for cell in layout.cells:
            if cell.start<=x<cell.start+cell.width and self._usable(cell.id,''):self.bar=cell.id;return MenuEvent('open_request',cell.id)
        return MenuEvent()

    def draw_bar(self,canvas,rect):
        if rect.height<=0:return
        canvas.fill(Rect(rect.x,rect.y,rect.width,1),'menu.surface');layout=self.bar_layout(rect.width)
        for cell in layout.cells:
            canvas.fill(Rect(rect.x+cell.start,rect.y,cell.width,1),cell.role)
            canvas.write(rect.x+cell.start,rect.y,cell.text,cell.role,width=cell.width,preserve_background=False)
            self._draw_mnemonic(canvas, rect.x+cell.start, rect.y, cell.id, cell.role, cell.text, (cell.width-max(1,cells(self._label(self._by_id[cell.id]))))//2)
        if layout.previous:canvas.write(rect.x,rect.y,'<','menu.surface',width=1)
        if layout.next:
            role = 'menu.selection' if self.overflow_opened or self.bar in self._bar_overflow else 'menu.surface'
            canvas.write(rect.x+rect.width-1,rect.y,'>',role,width=1)


def menu_placement(anchor,viewport,width,height):
    w=min(max(0,width),max(0,viewport.width));h=min(max(0,height),max(0,viewport.height))
    x=max(viewport.x,min(viewport.x+max(0,viewport.width)-w,anchor.x));y=anchor.y+max(0,anchor.height)
    if y+h>viewport.y+viewport.height:y=anchor.y-h
    y=max(viewport.y,min(viewport.y+max(0,viewport.height)-h,y))
    return Rect(x,y,w,h)


@dataclass(frozen=True)
class SplitLayout:
    first: int
    divider: int
    second: int
    compact: bool


class Split:
    def __init__(self, first_min: int = 1, second_min: int = 1, preferred: int = 0):
        self.first_min, self.second_min = max(1, first_min), max(1, second_min)
        self.preferred = max(0, preferred)

    def layout(self, total: int) -> SplitLayout:
        if total < 0:
            raise ValueError('negative split size')
        if total < self.first_min + self.second_min + 1:
            return SplitLayout(0, 0, total, True)
        first = max(self.first_min, min(total - 1 - self.second_min, self.preferred or (total - 1) // 2))
        return SplitLayout(first, 1, total - first - 1, False)

    def resize(self, total: int, position: int) -> bool:
        old = self.layout(total)
        if old.compact:
            return False
        self.preferred = max(self.first_min, min(total - 1 - self.second_min, position))
        return self.preferred != old.first


class SplitControl:
    """Optional collapse and divider pointer capture; side is 0, 1 or 2."""
    def __init__(self):
        self.collapsed = 0
        self._ratio = 0.0
        self._press = None
        self._moved = False

    @property
    def captured(self): return self._press is not None

    @property
    def dragging(self): return self.captured and self._moved

    def cancel_pointer(self):
        self._press, self._moved = None, False

    def visible_focus(self, active_second):
        return self.collapsed == 1 if self.collapsed else active_second

    def layout(self, split, total):
        if self.collapsed and total > 0:
            first = 0 if self.collapsed == 1 else total - 1
            return SplitLayout(first, 1, total - 1 - first, False)
        layout = split.layout(total)
        if self._ratio and not layout.compact:
            return Split(split.first_min, split.second_min, max(1, int(self._ratio * (total - 1) + .5))).layout(total)
        return layout

    def toggle(self, split, total, side):
        self.cancel_pointer()
        if self.collapsed:
            self.collapsed = 0
        elif side in (1, 2):
            layout = self.layout(split, total)
            if not self._ratio and not layout.compact:
                self._ratio = layout.first / (total - 1)
            self.collapsed = side
        else:
            return False
        return True

    def resize(self, split, total, position):
        old = self.layout(split, total)
        if self.collapsed or old.compact: return False
        split.resize(total, position)
        self._ratio = 0.0
        return split.preferred != old.first

    def pointer(self, split, total, position, inside, action, side):
        if action == 'cancel':
            captured = self.captured
            self.cancel_pointer()
            return captured
        if action == 'down':
            self.cancel_pointer()
            layout = self.layout(split, total)
            if not inside or layout.divider != 1 or position != layout.first: return False
            self._press = (position, total)
            return True
        if not self.captured or action not in ('move', 'up'): return False
        start, size = self._press
        if total != size:
            self.cancel_pointer()
            return True
        self._moved = self._moved or action == "move" or position != start or not inside
        if self._moved: self.resize(split, total, position)
        if action == 'up':
            click = not self._moved
            self.cancel_pointer()
            if click: self.toggle(split, total, side)
        return True


def split_glyph(rows, ascii, grip, side, collapsed=0):
    side = collapsed or side
    if grip and side in (1, 2):
        first = (side == 1) != bool(collapsed)
        glyphs = ('^v' if ascii else '↑↓') if rows else ('<>' if ascii else '‹›')
        return glyphs[0 if first else 1]
    return ('-' if ascii else '─') if rows else ('|' if ascii else '│')


def split(rect: Rect, preferred: int, first_min: int = 0, second_min: int = 0, *, vertical: bool = False) -> tuple[Rect, Rect, Rect]:
    if min(rect.width, rect.height, preferred, first_min, second_min) < 0:
        raise ValueError("negative geometry")
    size = rect.height if vertical else rect.width
    layout = Split(first_min, second_min, preferred).layout(size)
    if layout.compact:
        return Rect(rect.x, rect.y, 0, 0), Rect(rect.x, rect.y, 0, 0), rect
    first, second = layout.first, layout.second
    if vertical:
        return (Rect(rect.x, rect.y, rect.width, first), Rect(rect.x, rect.y + first, rect.width, 1),
                Rect(rect.x, rect.y + first + 1, rect.width, second))
    return (Rect(rect.x, rect.y, first, rect.height), Rect(rect.x + first, rect.y, 1, rect.height),
            Rect(rect.x + first + 1, rect.y, second, rect.height))


def container(rect: Rect, ids: list[str], *, vertical: bool = False, gap: int = 0) -> dict[str, Rect]:
    if len(ids) != len(set(ids)) or any(not id for id in ids) or gap < 0:
        raise ValueError("invalid container IDs/gap")
    if not ids:
        return {}
    size = rect.height if vertical else rect.width
    usable = max(0, size - gap * (len(ids) - 1))
    result, offset = {}, 0
    for i, id in enumerate(ids):
        extent = usable // len(ids) + int(i < usable % len(ids))
        extent = min(extent, max(0, size - offset))
        result[id] = Rect(rect.x, rect.y + offset, rect.width, extent) if vertical else Rect(rect.x + offset, rect.y, extent, rect.height)
        offset = min(size, offset + extent + gap)
    return result


@dataclass(frozen=True)
class LineRun:
    text: str
    role: str
    id: str
    start: int
    width: int


@dataclass
class LineLayout:
    runs: list[LineRun] = field(default_factory=list)
    omitted: int = 0

    @property
    def text(self) -> str:
        return ''.join(r.text for r in self.runs)

    def add(self, text: str, role: str, id: str = '') -> None:
        text = clean(text)
        x = sum(r.width for r in self.runs)
        self.runs.append(LineRun(text, role, id, x, cells(text)))

    def hit(self, x: int) -> str:
        return next((r.id for r in self.runs if r.start <= x < r.start + r.width), '')

    def draw(self, canvas: Canvas, rect: Rect) -> None:
        canvas.fill(rect)
        for run in self.runs:
            canvas.write(rect.x + run.start, rect.y, run.text, run.role, width=max(0, rect.width - run.start))


def tail_cells(text: str, width: int) -> str:
    text = clean(text)
    if cells(text) <= width:
        return text
    if width <= 0:
        return ''
    parts, used, result = graphemes(text), 0, []
    for g in reversed(parts):
        if used + cells(g) > width - 1:
            break
        result.insert(0, g)
        used += cells(g)
    return '~' + ''.join(result)


def path_runs(items: list[tuple[str, str]], width: int) -> LineLayout:
    out = LineLayout()
    if not items or width <= 0:
        return out
    if sum(cells(label) for _, label in items) + 3 * (len(items) - 1) <= width:
        for i, (id, label) in enumerate(items):
            if i:
                out.add(' / ', 'hint')
            out.add(label, 'body' if i == len(items) - 1 else 'hint', id)
        return out
    prefix = ''
    if len(items) > 2 and cells(items[0][1]) + 9 + cells(items[-1][1]) <= width:
        out.add(items[0][1], 'hint', items[0][0])
        prefix = ' / ... / '
    elif len(items) > 1 and width >= 7:
        prefix = '... / '
    out.add(prefix, 'hint')
    out.add(tail_cells(items[-1][1], width - cells(out.text)), 'body', items[-1][0])
    return out


def breadcrumbs(items: list[tuple[str, str]], width: int, ascii: bool = False) -> str:
    return path_runs(items, width).text


@dataclass
class StatusItem:
    id: str
    text: str
    role: str = "hint"
    priority: int = 0


def status(items: list[StatusItem], width: int) -> list[StatusItem]:
    remaining, selected = max(0, width), set()
    for i, item in sorted(enumerate(items), key=lambda p: (-p[1].priority, p[0])):
        need = cells(item.text) + (3 if selected else 0)
        if need <= remaining:
            selected.add(i)
            remaining -= need
    return [item for i, item in enumerate(items) if i in selected]


def status_line(items: list[StatusItem], width: int) -> LineLayout:
    ordered = sorted(items, key=lambda item: -item.priority)
    out = LineLayout(omitted=len(items))
    if width <= 0:
        return out
    included = 0
    for i, item in enumerate(ordered):
        reserve = len(f' +{len(ordered) - i - 1}') if i + 1 < len(ordered) else 0
        separator = ' | ' if included else ''
        prefix = {'warning': '! ', 'error': '! ', 'edited': '* ', 'success': '+ ', 'info': 'i '}.get(item.role, '')
        text = prefix + clean(item.text)
        needed = cells(separator) + cells(text)
        if needed + reserve > width - cells(out.text):
            if included:
                break
            available = width - reserve if width - reserve > 0 else width
            text = prefix[:1] if available == 1 and prefix else clip(text, available, True)
            separator = ''
        if separator:
            out.add(separator, 'hint')
        out.add(text, item.role or 'body', item.id)
        included += 1
        if needed + reserve > width:
            break
    out.omitted = len(items) - included
    marker = f' +{out.omitted}'
    if out.omitted and cells(out.text) + len(marker) <= width:
        out.add(marker, 'hint')
    return out
