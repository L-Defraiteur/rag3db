import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode, type RefObject, type UIEvent } from "react";
import { ArrowDown } from "lucide-react";

// **The magnet scroll** (30 November 2026, Lucie, for the chat and a task's thread): near the bottom (less than
// `NEAR` px), what arrives is followed in real time; scrolled up, the view stays where it is — no jump, even when
// content arrives or an image loads higher up (the browser's scroll anchoring keeps the content in view) — and a
// « nouveaux messages ↓ » pill brings back to the bottom with a click, which follows again. One hook for every scrolling
// list of messages; `MagnetScroll` is its box.

/// How near the bottom counts as « at the bottom ».
export const NEAR = 80;

/// The magnet of a scrolling box: `onScroll` on the box; `arrived()` when new content was rendered (a message, a step):
/// the box follows it when the person was near the bottom, else the pill says it is there; `pill` is drawn over the box.
/// `followGrowth`: what grows by itself is followed too (an image that loads); the chat says no, since unfolding a tool
/// never sticks it back to the bottom (its ticket of 2026) and its tokens come through `arrived()`.
export function useMagnet<T extends HTMLElement>(box: RefObject<T | null>, followGrowth = true) {
  const near = useRef(true);
  const [unseen, setUnseen] = useState(false);
  const toBottom = useCallback(() => {
    const b = box.current;
    if (!b) return;
    b.scrollTop = b.scrollHeight;
    near.current = true;
    setUnseen(false);
  }, [box]);
  const onScroll = useCallback((e: UIEvent<T>) => {
    const b = e.currentTarget;
    near.current = b.scrollHeight - b.scrollTop - b.clientHeight < NEAR;
    if (near.current) setUnseen(false);
  }, []);
  const arrived = useCallback(() => {
    if (near.current) toBottom();
    else setUnseen(true);
  }, [toBottom]);
  // What grows at the bottom by itself (an image that loads, a message that streams) is followed too, when near.
  useEffect(() => {
    const b = box.current;
    if (!followGrowth || !b || typeof ResizeObserver === "undefined") return;
    const o = new ResizeObserver(() => {
      if (near.current) b.scrollTop = b.scrollHeight;
    });
    for (const c of Array.from(b.children)) o.observe(c);
    return () => o.disconnect();
  });
  const pill = unseen ? (
    <button type="button" data-new-below onClick={toBottom}
      className="absolute bottom-3 left-1/2 z-10 inline-flex -translate-x-1/2 items-center gap-1.5 rounded-full border border-[var(--hive-action)] bg-[var(--hive-card-open)] px-3 py-1 text-xs font-semibold text-[var(--hive-text)] shadow-md">
      nouveaux messages <ArrowDown className="size-3.5" />
    </button>
  ) : null;
  return { onScroll, arrived, pill, toBottom, near };
}

/// **A box of messages with the magnet**: `tick` changes when new content arrived (the number of lines, say).
export function MagnetScroll({ tick, className, children, ...rest }: { tick: unknown; className?: string; children: ReactNode; [k: `data-${string}`]: string | undefined }) {
  const box = useRef<HTMLDivElement>(null);
  const { onScroll, arrived, pill, toBottom } = useMagnet(box);
  const first = useRef(true);
  useLayoutEffect(() => {
    // The first content opens at the bottom; what comes after follows the magnet.
    if (first.current) {
      first.current = false;
      toBottom();
      return;
    }
    arrived();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tick]);
  return (
    <div className="relative min-h-0" data-component="MagnetScroll">
      <div ref={box} data-magnet onScroll={onScroll} className={`overflow-y-auto [overflow-anchor:auto] ${className ?? ""}`} {...rest}>
        <div>{children}</div>
      </div>
      {pill}
    </div>
  );
}
