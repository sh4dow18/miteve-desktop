import { flushSync } from "react-dom";

/**
 * Runs a navigation inside a view transition so the page change crossfades.
 * Needed for `navigate(delta)`, which does not accept React Router's
 * `viewTransition` option.
 */
export function withViewTransition(update: () => void) {
  if (!document.startViewTransition) {
    update();
    return;
  }
  document.startViewTransition(() => {
    flushSync(update);
  });
}
