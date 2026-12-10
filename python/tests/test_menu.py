import json,unittest
from pathlib import Path
import tuivory as ui
F=json.loads((Path(__file__).resolve().parents[2]/'design/menu-cases.json').read_text())
class Menu(unittest.TestCase):
 def test_shared(self):
  for case in F['scenarios']:
   m=ui.Menu([ui.MenuItem(**i)for i in F['items']]);self.assertEqual(m.open(case['root'],case['caller']).kind,'open')
   for s in case['steps']:
    e=m.handle(s['action'],s.get('value',''),5);self.assertEqual((e.kind,e.id,e.return_id),(s['event'],s['id'],case['caller']))
    self.assertEqual(m.opened,not s.get('closed',False))
    if m.opened:self.assertEqual(m.focused,s.get('focus',''));self.assertEqual(m.path,s.get('path',[]))
 def test_atomic_updates_and_validation(self):
  items=[ui.MenuItem(**i)for i in F['items']];m=ui.Menu(items);m.open('file','origin');m.handle('next');m.handle('activate');m.handle('next');before=m.path
  with self.assertRaises(ValueError):m.set_items(items+[items[0]])
  self.assertEqual(m.path,before);m.set_items(items);self.assertEqual(m.focused,'deep');items[4].disabled=True;e=m.set_items(items);self.assertEqual((e.kind,e.return_id),('close','origin'));self.assertFalse(m.opened)
  bad=[[ui.MenuItem('unicode', mnemonic='K')], [ui.MenuItem('@back')],[ui.MenuItem('a',parent='b'),ui.MenuItem('b',parent='a')],[ui.MenuItem('a',parent='missing')],[ui.MenuItem('a',mnemonic='f'),ui.MenuItem('b',mnemonic='F')],[ui.MenuItem('a',separator=True),ui.MenuItem('b',parent='a')]]
  for items in bad:
   with self.assertRaises(ValueError):ui.Menu(items)
 def test_spans_bar_geometry_and_scope(self):
  m=ui.Menu([ui.MenuItem(**i)for i in F['items']]);m.open('file','editor')
  for ascii in [False,True]:
   for width in range(0,90):
    for height in range(0,12):
     rows=m.layout(width,height,ascii);self.assertLessEqual(len(rows),height)
     for r in rows:
      self.assertLessEqual(ui.cells(r.text),width)
      for s in r.spans:self.assertLessEqual(s.start+s.width,width);self.assertLessEqual(ui.cells(s.text),s.width)
     for c in m.bar_layout(width).cells:self.assertLessEqual(c.start+c.width,width);self.assertLessEqual(ui.cells(c.text),c.width)
  for width in range(40):
   for height in range(20):
    v=ui.Rect(3,2,width,height);r=ui.menu_placement(ui.Rect(70,18,1,1),v,40,20);self.assertTrue(v.x<=r.x<=r.x+r.width<=v.x+v.width);self.assertTrue(v.y<=r.y<=r.y+r.height<=v.y+v.height)
  for theme in ['dark','light','blackwhite']:
   for colors in ['8','16','256','truecolor']:
    c=ui.Canvas(40,12,ui.Palette(theme,colors));m.draw(c,ui.Rect(1,1,38,10));self.assertIsNone(c.cursor);self.assertEqual([cell.text for row in c.data for cell in row if cell.style.underline], ['R']);self.assertEqual(m.click_id('off').kind,'')
  focus=ui.Focus('root',[ui.FocusTarget('editor')]);focus.open('popup',[ui.FocusTarget('menu')]);self.assertTrue(focus.route('root').blocked);m.open('file','editor');e=m.handle('activate');focus.close('popup');self.assertEqual(e.return_id,focus.focused)
 def test_popup_host_blocks_background_and_restores_cursor(self):
  from tuivory._menu_example import MenuDemo
  from tuivory.terminal import Terminal
  for theme in ['dark','light','blackwhite']:
   for colors in ['8','16','256','truecolor']:
    for ascii in [False,True]:
     h=MenuDemo(True,True);c=ui.Canvas(72,18,ui.Palette(theme,colors));h.draw(c,ui.Rect(1,1,70,15),ascii=ascii)
     self.assertIsNone(c.cursor);self.assertEqual(h.focus.depth,1)
     initial=h.editor.value;h.pointer(2,1,0);h.handle('insert',text='z');self.assertEqual(h.editor.value,initial)
     h.pointer(65,13,2);h.draw(c,ui.Rect(1,1,70,15),ascii=ascii);self.assertGreaterEqual(h.content.x,1);self.assertLessEqual(h.content.x+h.content.width,71)
     h.handle('cancel');self.assertEqual(h.focus.depth,0);self.assertEqual(h.focus.focused,'editor')
     h.handle('insert',text='z');self.assertNotEqual(h.editor.value,initial);h.draw(c,ui.Rect(1,1,70,15),ascii=ascii);self.assertIsNotNone(c.cursor)
  m=ui.Menu([ui.MenuItem('a',label='A')]);m.open('');c=ui.Canvas(12,8,ui.Palette())
  for w in range(12):
   for h in range(8):
    r=m.draw_popup(c,ui.Rect(0,0,w,h),'Popup',padding=99999)
    self.assertTrue(0<=r.width<=w and 0<=r.height<=h)
  row=ui.List([ui.Item("long","abcdefghijklmnop")]).layout(8,1)[0];self.assertEqual(ui.cells(row.text),8);self.assertTrue(row.text.endswith("~"))
  t=Terminal()
  for seq,key in [(b'\x1b[21~','f10'),(b'\x1b[21;2~','shift_f10')]:
   for split in range(1,len(seq)):
    t._buffer=seq[:split];self.assertIsNone(t._parse());t._buffer+=seq[split:];self.assertEqual(t._parse().key,key)

class MenuPresentation(unittest.TestCase):
    def test_localized_output_and_hits(self):
        from tuivory._menu_example import MenuDemo
        for theme in ('dark', 'light', 'blackwhite'):
            for profile in ('8', '16', '256', 'truecolor'):
                palette = ui.Palette(theme, profile)
                normal = palette.style('menu.surface')
                selected = palette.style('menu.selection')
                disabled = palette.style('menu.disabled')
                self.assertNotEqual(normal.background, palette.style('surface').background)
                self.assertNotEqual(normal.background, selected.background)
                self.assertEqual(disabled.background, normal.background)
                self.assertNotEqual(normal, disabled)
                for english in (False, True):
                    for ascii in (False, True):
                        demo = MenuDemo(english)
                        menu = demo.menu
                        canvas = ui.Canvas(72, 18, palette)
                        area = ui.Rect(1, 0, 70, 17)
                        demo.draw(canvas, area, ascii=ascii)
                        label = 'File' if english else '파일(F)'
                        self.assertIn(label, canvas.lines()[0])
                        self.assertNotIn('File(F)', canvas.lines()[0])
                        self.assertEqual(canvas.data[0][3].style.underline, english)
                        self.assertFalse(canvas.data[0][4].style.underline)
                        first, edit = menu.bar_layout(area.width).cells
                        self.assertEqual(first.width, ui.cells(label) + 2)
                        self.assertEqual(first.start + first.width, edit.start)
                        self.assertEqual(menu.bar_click(edit.start - 1, area.width).id, 'file')
                        demo.pointer(area.x + edit.start, area.y, 0)
                        for width in (14, 70):
                            demo.draw(canvas, ui.Rect(area.x, area.y, width, area.height), ascii=ascii)
                            active = next((c for c in menu.bar_layout(width).cells if c.focused), None)
                            self.assertEqual(demo.popup.x, min(area.x + (active.start if active else width-1), area.x + width - demo.popup.width))
                        self.assertEqual(menu.path, ['edit'])
                        menu.open('file', 'editor')
                        menu.draw_popup(canvas, ui.Rect(1, 2, 24, 9), ascii=ascii)
                        self.assertEqual(canvas.data[2][1].text, '+' if ascii else '╔')
                        for border in ('single', 'double'):
                            self.assertTrue(menu.focus('new'))
                            canvas.write(0, 2, '界' * 15)
                            content = menu.draw_popup(canvas, ui.Rect(1, 2, 24, 9), '[x]가' * 12,
                                                      ascii=ascii, border=border)
                            self.assertEqual(canvas.data[2][1].text, '+' if ascii else ('╔' if border == 'double' else '┌'))
                            self.assertEqual(canvas.data[2][24].text, '+' if ascii else ('╗' if border == 'double' else '┐'))
                            for x in (0, 25):
                                self.assertEqual(canvas.data[2][x].text, ' ')
                            self.assertEqual(canvas.data[3][2].style, normal)
                            self.assertEqual(canvas.data[content.y][content.x].style, selected)
                            self.assertEqual(canvas.data[content.y][content.x + 2].style.underline, english)
                            self.assertEqual(canvas.data[content.y + 2][content.x].style, disabled)
                            self.assertEqual(canvas.data[0][70].style, normal)
                            self.assertEqual(menu.click(0, 2).kind, '')
                            self.assertEqual(menu.handle('mnemonic', 'r').kind, 'open')
                            self.assertEqual(menu.path[-1], 'recent')
                            menu.handle('back')
                        self.assertEqual(menu.close().return_id, 'editor')
                        demo.sync()
                        self.assertEqual(demo.focus.focused, 'editor')

    def test_preferred_size_and_nested_context_anchor(self):
        label, shortcut = '긴 파일 이름.long.txt', 'Ctrl+Alt+Shift+Enter then Ctrl+O'
        menu = ui.Menu([ui.MenuItem('file', '파일', mnemonic='f'),
                        ui.MenuItem('open', label, parent='file', mnemonic='o', shortcut=shortcut,
                                    icon='界', ascii_icon='[doc]', secondary='설명')])
        viewport = ui.Rect(3, 1, 64, 1)
        source = ui.Rect(22, 8, 1, 1)
        menu.open('', 'editor')
        menu.handle('mnemonic', 'f')
        self.assertEqual(menu.popup_anchor(viewport, source), source)
        width, _ = menu.content_size()
        self.assertEqual(width, ui.cells('  [doc] ' + label + '(O)  설명 ' + shortcut))
        row = next(r for r in menu.layout(width, 6, True) if r.id == 'open')
        self.assertTrue(row.text.endswith(shortcut))
        self.assertIn(label + '(O)', row.text)
        menu.open('file', 'editor')
        self.assertEqual(menu.popup_anchor(viewport, source), ui.Rect(4, 1, ui.cells(' 파일(F) '), 1))

    def test_compact_bar_and_overflow(self):
        menu = ui.Menu([ui.MenuItem('file', 'File', mnemonic='f'),
                        ui.MenuItem('edit', '편집', mnemonic='e'),
                        ui.MenuItem('off', 'Unavailable', disabled=True)])
        self.assertEqual(len(menu.bar_layout(40).cells), 3)
        full = menu.bar_layout(24)
        self.assertEqual([c.text for c in full.cells], ['File', '편집(E)', 'Unavailable'])
        self.assertFalse(full.next)
        self.assertEqual(menu.bar_click(4,24).kind, '')
        self.assertEqual([c.id for c in menu.bar_layout(9).cells], ['file'])
        self.assertEqual(menu.bar_click(8,9).id, '@overflow')
        self.assertEqual(menu.handle_bar('overflow').id, '@overflow')
        menu.open('@overflow', 'editor')
        self.assertTrue(menu.overflow_opened)
        self.assertFalse(menu.focus('file') or menu.focus('off'))
        self.assertEqual(menu.focused, 'edit')
        self.assertEqual(menu.handle('activate').return_id, 'editor')
        self.assertEqual(menu.bar_click(0,1).id, '@overflow')
        self.assertFalse(menu.bar_layout(40).next)
