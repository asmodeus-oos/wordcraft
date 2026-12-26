---
name: design
description: Apply WordCraft's design system (light/dark modes, transparency and backdrop materials) to UI work. Use when adding or changing any user-facing surface, panel, dialog, or the assistant/bot panel.
---

# Design skill

Use this skill whenever you add or change a user-facing surface in WordCraft.

## Before you start

1. Read `docs/design.md` in full. It is the source of truth.
2. Read `crates/ui-egui/src/theme.rs` for `Appearance`, `InterfaceSize`, `Animations`.
3. Read `crates/ui-egui/src/theme/legacy.rs` for `Tokens`.

## Rules

- **Tokens only.** Never hard-code a colour. Use `Tokens` fields. If a token is missing, add it to
  `Tokens` (light and dark) instead of inlining.
- **Both modes.** Every surface must look correct in Light and Dark. Mode comes from
  `Appearance::is_dark`. Do not change layout by mode.
- **Transparency is a material.** Use the wash tables from `docs/design.md` section 3. Never invent
  alpha values. Bars over glass keep at least 0.40 wash.
- **Zero sharp corners.** Never use `CornerRadius::ZERO` in UI chrome. Use the ladder in
  `docs/design.md` section 5 (`3/4/6/8/12/Full`). Document WYSIWYG geometry is the only exception.
- **Translucent side menus.** Backstage, docked Navigation/Task panes, and Options sit on
  `SurfaceKind::Chrome` with `6 px` rounded rows and a `3 px` leading accent pill on the active item.
- **OS accent color.** Follow the live system accent with contrast-safe fallback seeds.
- **Bot/assistant panel** follows section 6: card background, border, medium radius, accent send
  button, visible focus ring, live region for new messages.
- **Accessibility**: 4.5:1 text, 3:1 controls, keyboard focus, reduced motion respected.
- **No colour-only signals**: pair colour with icon/text/state.

## Checklist for a new surface

- [ ] Uses only `Tokens` colours.
- [ ] Renders in Light and Dark.
- [ ] Works over Solid, Mica, Acrylic and Glass.
- [ ] Keyboard operable; focus visible.
- [ ] Contrast checked.
- [ ] No new colour literals.

## Do not

- Do not hard-code colours.
- Do not invent alpha values.
- Do not make layout depend on mode.
- Do not drop focus or contrast.
