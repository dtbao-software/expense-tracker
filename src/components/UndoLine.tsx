import { useRef, type ReactNode } from "react";
import { Undo2 } from "lucide-react";
import { Button } from "@/components/ui/button";

type Props = {
  /** What was removed, e.g. "Đã xóa 20.000 ₫ · 🛵 Đi lại". */
  children: ReactNode;
  onUndo: () => void;
  /** True while the pointer or the focus rests on the line, so its countdown waits. */
  onHold: (held: boolean) => void;
  /** The delete came from the keyboard: the undo button takes the focus. */
  autoFocus: boolean;
  restoring: boolean;
};

/**
 * The line that takes a deleted row's place for a few seconds, the same height as
 * the row, so nothing below it moves under the pointer. Deleting needs no dialog
 * because this line can bring the row back.
 */
export default function UndoLine({ children, onUndo, onHold, autoFocus, restoring }: Props) {
  // Pointer and focus hold the line independently; it waits while either does.
  // Each delete mounts a new line (keyed by what was removed), so it starts clean
  // even when the previous one unmounted under the pointer.
  const hold = useRef({ pointer: false, focus: false });
  const setHold = (source: "pointer" | "focus", on: boolean) => {
    if (hold.current[source] === on) return;
    hold.current[source] = on;
    onHold(hold.current.pointer || hold.current.focus);
  };

  return (
    <li
      // Over, not Enter: the line appears under a pointer whose last element (the
      // delete button) was just removed, and React then never synthesises Enter.
      onPointerOver={() => setHold("pointer", true)}
      onPointerLeave={() => setHold("pointer", false)}
      onFocus={() => setHold("focus", true)}
      onBlur={() => setHold("focus", false)}
      className="fade-in flex min-h-11 items-center gap-3 rounded-xl px-2 py-1.5"
    >
      <span role="status" className="min-w-0 flex-1 truncate text-sm text-ink-muted">
        {children}
      </span>
      <Button
        variant="ghost"
        size="xs"
        autoFocus={autoFocus}
        disabled={restoring}
        onClick={onUndo}
        className="text-primary"
      >
        <Undo2 />
        Hoàn tác
      </Button>
    </li>
  );
}
