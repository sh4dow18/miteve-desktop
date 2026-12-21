---
name: motion-ux
description: Use when adding animations in miteve-desktop with framer-motion for reveals, lists, job progress, and modals.
license: MIT
compatibility: opencode
---

# Motion UX — animation feel only

This skill covers ONLY motion. It does NOT cover copy or data fetching. (Stack: `framer-motion` 12 + CSS keyframes in `src/shared/styles/globals.css`.)

## Order

1. Single library: `framer-motion` (`motion.div`, `AnimatePresence`). No GSAP/Lenis unless justified in the PR. CSS keyframes in `src/shared/styles/globals.css` (`fadeUp`, `shimmer`, `pulse`) only for skeletons/waiting states; new work uses framer-motion.
2. Placement: logic in the owning feature (`src/features/obtain-content/ui/*`, `src/features/suggest-content/ui/*`, `src/shared/ui/*`), never a manual rAF `useEffect` when framer solves it, never a 20-line inline `<style>`.
3. Performance: animate `transform/opacity` only (`y`, `opacity`, `scale`). Lists use `staggerChildren`; job progress uses `scaleX` over the track, not animated `width`. Kill animations on unmount (`AnimatePresence exit`).
4. UX: content visible by default (no blocking `initial={{opacity:0}}`; animate only `animate` from visible). Respect `prefers-reduced-motion: reduce` → framer-motion `useReducedMotion()` to disable.
5. Copy-safe: numbers with `Intl.NumberFormat`, text via centralized ES strings (see `error-handling`). Motion never hardcodes copy.

## Naming

- Named variants `fadeUp`, `staggerRow`, `modalSpring`. Standard `transition={{ duration: 0.25, ease: "easeOut" }}`; spring only on modals (`SourceModal`, `UploadConfirmModal`).

## miteve-desktop examples

- ✅ `ObtainContentPanel` job reveal with `whileInView once`; `SuggestionSkeleton` CSS shimmer; `SourceModal` `modalSpring` + `AnimatePresence exit`.
- ❌ Animating the sidebar's `top/left/width`; ❌ global `Lenis` smooth-scroll without justification; ❌ hiding the list until the initial animation finishes.

## Verification

- 60fps, no jank at the minimum window (~960×640), no CLS, no console warnings. Test with keyboard + reduced-motion on. See `a11y`, `docs/qa.md`.

## Out of scope

- Do NOT decide file layout here. See `srp-audit`.
- Do NOT define copy/strings here. See `error-handling`.
- Do NOT define tokens here. See `tailwind-theming`.
