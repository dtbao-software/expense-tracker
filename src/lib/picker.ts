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

/** Enter and Space should reach the picker too, not just the mouse. */
export function openPickerOnKey(event: React.KeyboardEvent<HTMLInputElement>): void {
  if (event.key === "Enter" || event.key === " ") openPicker(event);
}
