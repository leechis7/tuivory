import csv
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from check_palette import color_rgb, contrast, inspect


class PaletteChecks(unittest.TestCase):
    def test_known_contrast(self):
        self.assertAlmostEqual(contrast('#000000', '#ffffff'), 21)
        self.assertAlmostEqual(contrast('#008080', '#008080'), 1)

    def test_profile_and_cube(self):
        self.assertEqual(color_rgb('231', 'light-256'), '#ffffff')
        self.assertEqual(color_rgb('16', 'dark-256'), '#000000')
        self.assertEqual(color_rgb('232', 'dark-256'), '#080808')
        with self.assertRaises(ValueError):
            color_rgb('8', 'dark-8')
        with self.assertRaises(ValueError):
            color_rgb('#ffffff', 'dark-16')
        with self.assertRaises(ValueError):
            color_rgb('256', 'dark-256')

    def test_menu_surfaces_across_profiles(self):
        source = Path(__file__).resolve().parents[1] / 'design/themes/lazyora-candidate.csv'
        profiles = {}
        with source.open(encoding='utf-8-sig', newline='') as stream:
            for row in csv.DictReader(stream):
                profiles.setdefault(row['profile'], {})[row['role']] = row
        for profile, roles in profiles.items():
            with self.subTest(profile=profile):
                normal, selected, disabled = (roles['menu.' + name] for name in ('surface', 'selection', 'disabled'))
                self.assertNotEqual(normal['reference_bg'], roles['surface']['reference_bg'])
                self.assertNotEqual(normal['reference_bg'], selected['reference_bg'])
                self.assertEqual(normal['reference_bg'], disabled['reference_bg'])
                for row, target in ((normal, 4.5), (selected, 4.5), (disabled, 2.0)):
                    self.assertGreaterEqual(contrast(row['reference_fg'], row['reference_bg']), target)
                    if profile.startswith('blackwhite-'):
                        for rgb in (row['reference_fg'], row['reference_bg']):
                            self.assertEqual(rgb[1:3], rgb[3:5])
                            self.assertEqual(rgb[3:5], rgb[5:7])

    def test_candidate_and_bold_failure(self):
        source = Path(__file__).resolve().parents[1] / 'design/themes/lazyora-candidate.csv'
        count, errors = inspect(source)
        self.assertEqual(count, 12 * 22)
        self.assertEqual(errors, [])
        with source.open(encoding='utf-8-sig', newline='') as stream:
            rows = list(csv.DictReader(stream))
        # Black-on-olive is readable until ANSI bold maps black to gray.
        row = next(r for r in rows if r['profile'] == 'dark-8' and r['role'] == 'edited')
        row = dict(row, font_weight='bold')
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / 'palette.csv'
            with path.open('w', encoding='utf-8', newline='') as stream:
                writer = csv.DictWriter(stream, fieldnames=list(row), lineterminator='\n')
                writer.writeheader()
                writer.writerow(row)
            _, errors = inspect(path)
        self.assertTrue(any('bold-bright contrast' in e for e in errors), errors)


if __name__ == '__main__':
    unittest.main()
