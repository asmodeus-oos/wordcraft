# Design System: Light, Dark and Transparency

This document is the single source of truth for WordCraft's visual design. It is distilled from the
rustyfiles design system (palette, backdrop materials, glass washes) and adapted to WordCraft's egui
token model (`theme::Tokens`). Every new UI surface must follow it.

## 1. Principles

1. **Tokens only.** Widgets never hard-code colours. All colours come from `theme::Tokens` (or the
   rustyfiles `Palette` when porting a surface). A token missing for a new surface means adding a
   token, not inlining a colour.
2. **Two modes, one system.** Light and dark are the same layout with different tokens. Mode is
   chosen by the user (Light / Dark / System) and follows the OS live. Dark page (document view) is
   separate from the interface theme and never changes with it.
3. **Transparency is a material, not a style.** See-through surfaces (Mica, Acrylic, Glass) are
   system-provided backdrops. Their wash alphas are fixed per material and per mode. Widgets do not
   invent their own alpha.
4. **Contrast first.** Text must reach 4.5:1 and controls 3:1 in both modes. Colour is never the
   only signal.
5. **Keyboard and focus.** Every surface works by keyboard. Focus moves egui's focus, not only a
   painted highlight. Live regions announce changes.

## 2. Modes

WordCraft supports three interface modes (File > Options > General, View > Interface Theme):

- **Light** - fixed light palette.
- **Dark** - fixed dark palette.
- **System** - follows the OS light/dark appearance live.

A fourth, **Black (OLED)**, is borrowed from rustyfiles: pure black surfaces, white text, no glass.
It is off by default and has its own switch.

Rules:

- Dark page (View > Switch Modes) changes how pages are drawn, never the interface.
- Mode changes apply live to all open windows.
- A surface must be readable in both Light and Dark without mode-specific layout changes.

## 3. Transparency and Backdrop Materials

Materials, in order of see-through strength:

| Material | Use | Notes |
|---|---|---|
| Solid | Default on systems without materials | Opaque window ground |
| Mica | Default where available | Quiet, nearly opaque tone over the desktop |
| Mica Alt | Secondary windows | Slightly clearer |
| Acrylic | Popups, overlays | Blurred behind |
| Glass (HyperGlass) | Optional, GPU only | Live screen shows through; veil wash controls it |

### Wash alphas (rustyfiles `glass_washes`)

Over glass, the window and content backgrounds use a veil whose alpha depends on a surface value
(0..=100, default 50):

- Dark: window 0.18, content 0.22 at 50; 0.00 at 0; 0.40 / 0.45 at 100.
- Light: window 0.20, content 0.35 at 50; 0.00 at 0; 0.30 / 0.50 at 100.

The veil only grows with the value. Bars over glass keep their own wash (`glass_bar_wash`):
0.40 at 0, 0.55 at 50, 0.70 at 100, so text stays readable at every setting.

### Rules

- Bars, title bars and sidebars over glass use a wash of their own, never the raw screen.
- Popups over a glass owner fall back to a solid fill when glass is unavailable.
- The Black theme is always opaque: no glass, no washes.
- On systems without materials, the palette paints the window itself (solid backdrop).

## 4. Tokens (Colour)

WordCraft uses `theme::Tokens`. Rustyfiles uses `Palette` with HSLA alphas. When porting a surface,
map as follows.

### Core surfaces

| Token (WordCraft) | Light | Dark | Alpha over material |
|---|---|---|---|
| title_bar | #F0F0F0 | #1C1C1C wash | 0.0 over Mica/Glass |
| ribbon | #F9F9F9 | #202020 wash | 0.0 over Mica/Glass |
| tab_strip | #F0F0F0 | #1C1C1C wash | 0.0 over Mica/Glass |
| canvas | #E6E6E6 | #141414 wash | 0.45 dark / 0.50 light |
| panel | #FAFAFA | #202020 wash | opaque |
| border | #E1E1E1 | white 8% | - |
| text | #242424 (90% alpha) | white 94% | - |
| text_dim | #616161 | white 70% | - |
| accent | #3B5BDB | #60CDFF | - |

### rustyfiles palette reference (HSLA, alpha is the see-through amount)

Light:
- window_bg #F3F3F3 @ 0.30
- content_bg #FFFFFF @ 0.50
- tile_bg #FFFFFF @ 0.70
- tile_hover #F9F9F9 @ 0.50
- border/divider black @ 0.07
- text black @ 0.90, secondary black @ 0.62, tertiary black @ 0.45
- hover black @ 0.04, pressed black @ 0.07, selection black @ 0.06

Dark:
- window_bg #202020 @ 0.40
- content_bg #141414 @ 0.45
- tile_bg white @ 0.0512
- tile_hover white @ 0.0837
- border/divider white @ 0.08 / 0.07
- text white @ 0.94, secondary white @ 0.70, tertiary white @ 0.46
- hover white @ 0.06, pressed white @ 0.10, selection white @ 0.085

### Selection

- Quiet fill (`selection`) for sidebars, menus, tabs.
- Accent pill on the left edge of a selected row (3 px, rounded, joined when rows are adjacent).
- Optional accent-tinted selection (0..60% strength) for file lists only.

## 5. Typography and Shape (Zero Sharp Corners Rule)

- Font family comes from settings; interface size is 50..300% (Auto follows display scale).
- **Hard rule: no sharp corners in UI chrome.** Every chrome surface, button, row, tab, indicator,
  card, gallery, menu, tooltip, swatch, input, ruler badge, handle, and dialog uses rounded corners
  from this exact ladder:
  - `3 px` (`1.5–2 px` pill ends) — leading `3 px` vertical selection accent pill, drop bars, slider ticks.
  - `4 px` — keytip badges, ruler readouts, swatch cells, table resize/move handles, inline strips.
  - `6 px` — all buttons (Primary, Secondary, Ghost, Split, Icon, Toggle, Caption), sidebar rows, list/tree rows, inputs, menu rows, tabs.
  - `8 px` — floating workspace card, Backstage content card, ribbon island, docked pane frames, popups, mini toolbar, settings cards, dialogs.
  - `12 px` — floating windows and modal window shells.
  - `Full` — switches, sliders, progress bars, Backstage back button, pills.
- **Document-content exception**: WYSIWYG page paper, table cell borders, DOCX rectangles, text
  selection highlights, and the literal `"square"` character-enclosure glyph stay faithful to Word geometry.
- **Translucent side menus**: Backstage (`File`), docked Navigation & Task Panes, and Options sit
  directly over the translucent window backdrop (`SurfaceKind::Chrome`, `0.0` wash over OS material)
  with `6 px` rounded rows and a `3 px` rounded leading accent pill on the active item.
- **Accent color**: Follows the OS system accent colour live (macOS `controlAccentColor`, Windows
  `UISettings`, Linux FreeDesktop Settings portal) with fallback `#3B5BDB` light / `#60CDFF` dark.
- Row height 32 px baseline (30 px menu rows).
- Title bar height 36 px (32 px compact).

## 6. Bot (Assistant) Surface

The assistant/bot panel is a floating surface. Its design:

- **Container**: card background (`balloon`/`panel`) with a border, rounded corners (medium radius).
- **Light mode**: white card, #242424 text, subtle border #E1E1E1.
- **Dark mode**: #202020 wash card, white 94% text, white 8% border.
- **Transparency**: when over glass, the card uses the glass wash (0.55 bar wash minimum for any
  text-bearing bar). The bot panel never sits directly on the live screen without a wash.
- **Accent**: APP_COLOR (#3B5BDB light / #60CDFF dark) for the send button and focus ring.
- **Hover/pressed**: token hover/pressed, never custom.
- **Focus**: visible focus ring in accent; keyboard operable; live region announces new messages.
- **Contrast**: 4.5:1 for text, 3:1 for the send button.

## 7. Accessibility

- Text 4.5:1, controls 3:1 in both modes.
- Colour is never the only signal (icons + text + state).
- Keyboard navigation moves egui focus.
- Live regions announce changes (new messages, mode switch).
- Reduced motion respected (Animations setting).
- Screen readers read controls with role + translated name + state.

## 8. Theme Files (rustyfiles format)

Themes are folders with `theme.toml`:

```toml
font = "Jade Sans"
text_percent = 112

[dark]
accent = "#88C0D0"
window_bg = "#2E3440"
content_bg = "#3B4252CC"
text = "#ECEFF4"

[light]
accent = "#5E81AC"

[[file_colors]]
extensions = ["rs", "py", "js"]
dark = "#30B0C7"
light = "#1B7A8C"
```

Keys: window_bg, titlebar_bg, sidebar_bg, content_bg, address_bar_bg, card_bg, bar_bg, tile_bg,
tile_hover, border, divider, text, text_secondary, text_tertiary, accent, accent_text, hover,
menu_hover_bg, menu_hover_text, pressed, selection, selection_border, tab_active, danger.

Values: #RRGGBB or #RRGGBBAA. Missing keys keep the built-in value.

Appearance (backdrop, opacity, material) is set via an `[appearance]` table in add-on bundles:
background_image, background_opacity (0.05..0.60), backdrop (mica/micaalt/acrylic/solid/glass),
menu_material (automatic/...), accent_active_tab, accent_address_bar.

## 9. How to Apply in WordCraft

- Read `Appearance` from settings; resolve to dark/light via `Appearance::is_dark`.
- Build `Tokens::light()` / `Tokens::dark()` accordingly.
- Interface size via `InterfaceSize` (Auto follows display scale).
- Animations via `Animations` (System/On/Off) mapped to motion.
- Never introduce new colour literals in UI code; extend `Tokens` instead.
- For a new surface, check this document first, then `docs/architecture.md`.

## 10. Do Not

- Do not hard-code colours in widgets.
- Do not invent new alpha values; use the wash tables.
- Do not make layout depend on mode.
- Do not drop keyboard focus or contrast.
