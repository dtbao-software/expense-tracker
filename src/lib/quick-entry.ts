/**
 * Pure helpers behind the keyboard-first entry form (see
 * docs/memory-ai/rule/fast-entry-goal.md). No React, no DOM, no imports, so
 * `node --test` can run them directly - keep it that way.
 */

/** Settings key holding the id of the category used for the last saved expense. */
export const LAST_CATEGORY_KEY = "last_category_id";

/** The same for income, kept apart so a salary does not change what the next expense defaults to. */
export const LAST_INCOME_CATEGORY_KEY = "last_income_category_id";

/**
 * The side a key typed in the amount field switches to: `+` money in, `-` money
 * out, `null` for any other key. Neither is ever part of an amount.
 */
export function sideForKey(key: string): "expense" | "income" | null {
  if (key === "+") return "income";
  if (key === "-") return "expense";
  return null;
}

/**
 * Typed after the digits: `50k` -> 50.000, `2tr` / `2m` -> 2.000.000. `t` is for
 * "triệu" so `2tr` reads the way the calendar writes amounts; the trailing `r` is
 * just a non-digit the amount field drops.
 */
const MULTIPLIERS: Record<string, number> = {
  k: 1_000,
  t: 1_000_000,
  m: 1_000_000,
};

/** Upper bound for a scaled amount: far past any real expense, still a safe integer. */
export const MAX_AMOUNT = 999_999_999_999;

/**
 * Applies a multiplier key to the amount typed so far.
 * Returns `null` when the key is not a multiplier, the amount is empty, or the
 * result would exceed `MAX_AMOUNT` - the caller then leaves the field as it is.
 */
export function scaleAmount(amount: number, key: string): number | null {
  const factor = MULTIPLIERS[key.toLowerCase()];
  if (factor === undefined || amount <= 0) return null;
  const scaled = amount * factor;
  return scaled <= MAX_AMOUNT ? scaled : null;
}

type WithId = { id: number };

/**
 * The category the form should have selected: keep the current one while it still
 * exists, else the remembered last-used one, else the first in the list.
 */
export function defaultCategoryId(
  categories: WithId[],
  current: number | null,
  remembered: number | null,
): number | null {
  const exists = (id: number | null) => id !== null && categories.some((c) => c.id === id);
  if (exists(current)) return current;
  if (exists(remembered)) return remembered;
  return categories.length > 0 ? categories[0].id : null;
}

/** Most suggestion chips the form shows (the server's `FREQUENT_LIMIT`). */
export const SUGGESTION_LIMIT = 10;

type Suggestion = { amount: number; categoryId: number; count: number };

/**
 * The server's frequent amounts that can still be used: each joined to its
 * category, dropping any whose category was deleted since, in the server's order
 * (most frequent first), at most `SUGGESTION_LIMIT`.
 */
export function usableSuggestions<C extends WithId>(
  suggestions: Suggestion[],
  categories: C[],
): (Suggestion & { category: C })[] {
  const usable: (Suggestion & { category: C })[] = [];
  for (const s of suggestions) {
    const category = categories.find((c) => c.id === s.categoryId);
    if (category) usable.push({ ...s, category });
    if (usable.length === SUGGESTION_LIMIT) break;
  }
  return usable;
}

/** `Alt+1` .. `Alt+9` pick the category at that position in the displayed order. */
export function categoryAtShortcut(categories: WithId[], key: string): number | null {
  if (!/^[1-9]$/.test(key)) return null;
  return categories[Number(key) - 1]?.id ?? null;
}

/** Shown after a save attempt with no amount. */
export const AMOUNT_MISSING = "Nhập số tiền lớn hơn 0.";

/**
 * The error line of the entry form. The missing-amount error is derived, not
 * stored: it shows only while the amount is still missing, so a chip, a
 * suggestion or a keystroke that fixes the amount takes it away at once. Any other
 * error (one the server sent back) is `other`.
 */
export function formError(state: { amountTried: boolean; amount: number; other: string }): string {
  if (state.amountTried && state.amount <= 0) return AMOUNT_MISSING;
  return state.other;
}

/** The icon a category gets when none was typed. */
export const DEFAULT_CATEGORY_ICON = "📌";

/** What was typed in a category's icon field, or the default when it is blank. */
export function categoryIcon(raw: string): string {
  return raw.trim() || DEFAULT_CATEGORY_ICON;
}
