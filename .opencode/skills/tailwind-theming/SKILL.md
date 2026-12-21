---
name: tailwind-theming
description: Use when styling miteve-desktop with Tailwind v4 theme tokens, fixed dark background, shared UI primitives, and sonner toasts.
license: MIT
compatibility: opencode
---

# Tailwind Theming — styling only

This skill covers ONLY visual styling. It does NOT cover component choice, copy, or page structure.

## Decision order

1. Token in `@theme` (`src/shared/styles/globals.css`: `--color-primary: #2d9cdb`, `--color-primary-light: #5bc3ff`) → Tailwind class (`bg-primary text-primary-light`).
2. If no token exists: is it brand/state? → add it to `@theme`. One-off layout? → arbitrary Tailwind utility only as an exception.
3. `dark` is fixed `#141414` (`<div className="min-h-screen bg-[#141414] text-white">` in `src/App.tsx`): every new component must look right on that background, at the desktop minimum window (~960×640) and in its dialogs.
4. No light/dark toggle unless explicitly decided; if enabled, migrate `bg-[#141414]` to a semantic token first.

## Naming

- Classes: Tailwind utilities + variants (`md:`, `lg:`) + design-system props (`cva` variants). `style="..."` is forbidden except for CSS tokens (`style={{ background: "var(--color-primary)" }}`).
- Base components in `src/shared/ui/*` with `cva` + `clsx` + `tailwind-merge` + `lucide-react` icons; Radix headless primitives only when the component requires them (dialog, tooltip); do not duplicate Button/Dialog across two systems. Features (`src/features/suggest-content/ui/*`, `src/features/obtain-content/ui/*`, `src/features/login/ui/*`) consume those primitives.

## miteve-desktop examples

- ✅ `bg-[#141414] text-white` global shell; `text-primary` accents; `Toaster richColors position="top-center" closeButton` in `src/App.tsx`.
- ✅ Job progress bar with semantic tokens (`bg-primary` on `bg-white/10`) in `src/features/obtain-content/ui/JobProgress.tsx`.
- ❌ Hardcoded `bg-[#ff0000]` for errors → semantic token + friendly ES `sonner` toast.
- ❌ Hand-rolled new `Card` in a tab → reuse `src/shared/ui/*`.

## Verification

- `grep -rn "#[0-9a-fA-F]\{3,6\}" src --include=*.tsx | grep -v "141414\|globals.css"` should trend to empty (justified exceptions only).
- Check 960px/1280px/1600px + dialogs/progress at the minimum window. See `a11y`, `docs/qa.md`.

## Out of scope

- Do NOT choose components here. See `srp-audit`.
- Do NOT add copy here. See `error-handling`.
- Do NOT define motion curves here. See `motion-ux`.
- Do NOT define error/toast logic here. See `error-handling`.
