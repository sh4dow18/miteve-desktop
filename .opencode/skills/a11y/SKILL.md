---
name: a11y
description: Use when building or remediating any UI in miteve-desktop to enforce accessibility with keyboard, focus management, contrast, and accessible forms.
license: MIT
compatibility: opencode
---

# A11y — accessibility only

This skill covers ONLY a11y. It does NOT cover motion curves or copy translation.

## Checklist order

1. Semantics: `header/main/nav/footer/section` with `aria-label` when there are 2+ landmarks. One `h1` per view in `src/features/*/ui/*Page.tsx`. Skip link `Saltar al contenido` → `#main`.
2. Keyboard: every actionable CTA/link/menu/row is operable with Tab/Enter/Space/Escape. Visible focus (`:focus-visible` ring via tokens). `div onClick` without `role=button tabIndex=0` + keyboard handler is forbidden. Logical focus order in the shell and dialogs.
3. Dialogs: trapped focus + Escape closes + focus returns to the trigger (`SourceModal`, `UploadConfirmModal`); `aria-modal="true"` and associated label. Upload confirmation is never visual-only.
4. Contrast + targets: text 4.5:1, large 3:1, pointer target ≥ 32px (44px when touch is possible) on `#141414`. Test both `sonner` Toaster states.
5. Media/forms: descriptive `alt` on posters (`alt=""` when decorative); forms (`login`, `suggest-content` filters, `obtain-content` source) with explicit `<label>`, `aria-describedby` on friendly ES errors, success with `aria-live="polite"`.
6. Async state: job progress and upload result announced with `aria-live="polite"` (`role="progressbar"` with `aria-valuenow`); suggestions page change announces `"Página N de M"`.
7. Motion: respect `prefers-reduced-motion` (see `motion-ux`).

## Naming

- Error/aria keys via centralized ES strings (`src/shared/lib/messages.ts`): `Login_Error_Credenciales`, `Common_Cerrar`. Accessible base components in `src/shared/ui/*` — prefer them.

## miteve-desktop examples

- ✅ `src/features/obtain-content/ui/SourceModal.tsx` with trapped focus + Escape closes + `aria-label` per quality (360p/1080p).
- ✅ `JobProgress` with `role="progressbar"` + `aria-valuenow` and ES status text.
- ❌ Upload button as a `div onClick` with no role; ❌ error shown only in red with no text (`aria-describedby` missing).

## Verification

- Keyboard-only walkthrough login → solicitar contenido → obtener → subir; axe-core 0 critical violations, no `aria-*` misuse, no empty `button/a`. See `docs/qa.md`.

## Out of scope

- Do NOT define copy text here. See `error-handling`.
- Do NOT define animation timing here. See `motion-ux`.
- Do NOT define visual styles here. See `tailwind-theming`.
