package tuivory

import (
	"fmt"
	"maps"
	"sync"
)

var menuRoleNames = [...]string{"menu.surface", "menu.selection", "menu.disabled"}

// Cache only the three read-only menu pairs for each theme/profile. Callers can
// freely change the palette returned by MenuPalette.
var standardMenuPalettes = sync.OnceValues(func() (map[string]Palette, error) {
	doc, err := CandidateTokens()
	if err != nil {
		return nil, err
	}
	palettes := make(map[string]Palette, len(doc.Palettes))
	for name, raw := range doc.Palettes {
		roles := TokenPalette{}
		for _, role := range menuRoleNames {
			roles[role] = raw[role]
		}
		palettes[name], err = Resolve(roles)
		if err != nil {
			return nil, err
		}
	}
	return palettes, nil
})

// MenuPalette returns a copy of base with any missing menu roles supplied by
// the shared theme/profile. A nil base returns just the three menu roles.
func MenuPalette(base Palette, theme, profile string) (Palette, error) {
	palettes, err := standardMenuPalettes()
	if err != nil {
		return nil, err
	}
	roles, ok := palettes[theme+"-"+profile]
	if !ok {
		return nil, fmt.Errorf("menu: unknown palette %s-%s", theme, profile)
	}
	out := maps.Clone(roles)
	maps.Copy(out, base)
	return out, nil
}

// Older/custom palettes use the host's existing bar colors and keep disabled
// text on the same surface. The supplied palette is already a private copy.
func addLegacyMenuRoles(p Palette) {
	if _, ok := p["menu.surface"]; !ok {
		p["menu.surface"] = p["header"]
	}
	if _, ok := p["menu.selection"]; !ok {
		p["menu.selection"] = p["selection"]
	}
	if _, ok := p["menu.disabled"]; !ok {
		disabled := p["disabled"]
		disabled.BG = p["menu.surface"].BG
		// A host's disabled foreground may have been chosen for a different background.
		if surfaceContrast(disabled.FG, disabled.BG) < 2 {
			disabled.FG = p["menu.surface"].FG
		}
		disabled.Bold = false
		p["menu.disabled"] = disabled
	}
}
