import { neighbourIndex } from "./navigation";

/**
 * Open a native date/time picker from the element's own event.
 *
 * The date and time fields lay a transparent `<input>` over a Vietnamese label,
 * because the native rendering follows the webview locale (08/14/2026, 8:00 PM).
 * The catch: Chromium only opens a time picker when the clock icon itself is
 * clicked, and that icon is invisible here — so the field looked dead. Calling
 * `showPicker()` from the click makes the whole field open it.
 */
export function openPicker(event: {
  currentTarget: HTMLInputElement;
  preventDefault: () => void;
}): void {
  const el = event.currentTarget;
  if (typeof el.showPicker !== "function") return;
  event.preventDefault();
  try {
    el.showPicker();
  } catch {
    // Thrown when the call is not tied to a user gesture, or when the picker is
    // already open. Neither is worth interrupting the user for.
  }
}

const TABBABLE = "a[href], button, input, select, textarea, [tabindex]";

/**
 * A native date or time input is several stops for Tab (day, month, year), and
 * here those segments are invisible: Tab seemed to do nothing three times. Make
 * the field one stop by moving focus to its neighbour in document order.
 */
function tabPastSegments(event: React.KeyboardEvent<HTMLInputElement>): void {
  const stops = Array.from(document.querySelectorAll<HTMLElement>(TABBABLE)).filter(
    (el) => el.tabIndex >= 0 && !el.matches(":disabled") && el.getClientRects().length > 0,
  );
  const next = neighbourIndex(stops.length, stops.indexOf(event.currentTarget), event.shiftKey);
  if (next === null) return;
  event.preventDefault();
  stops[next].focus();
}

/** Enter and Space should reach the picker too, not just the mouse; Tab leaves at once. */
export function openPickerOnKey(event: React.KeyboardEvent<HTMLInputElement>): void {
  if (event.key === "Enter" || event.key === " ") openPicker(event);
  else if (event.key === "Tab" && !event.ctrlKey && !event.altKey && !event.metaKey) tabPastSegments(event);
}
