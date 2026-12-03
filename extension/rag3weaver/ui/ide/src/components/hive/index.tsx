// **The hive's shared components** (29 November 2026, S0 « composants et layout »): the containers the mock-ups share
// (Accueil, Workflows, Fil, Mails, Dispatch, Agent, Archiviste, Revue, Merge, Matin), so that each page is assembled
// from them. Their colours, radii and fonts are the theme's tokens only, through the `--hive-*` variables of
// `app.css` — never a colour written here (a witness reads this folder for one). Each root carries `data-component`,
// which the reference page `/ide/composants` and its witness read.
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Clock, MessageSquare, Pin } from "lucide-react";

const cx = (...c: (string | false | null | undefined)[]) => c.filter(Boolean).join(" ");

/// **The app's header**: the logo and the wordmark, the tabs, then whatever the page puts on the right.
export type Tab = { id: string; label: string; href?: string; soon?: boolean };
export function AppShell({ tabs, active, right, brand, brandLabel = "rag3weaver, la ruche", id, ...rest }: { brandLabel?: string; tabs: Tab[]; active?: string; right?: ReactNode; brand?: ReactNode; id?: string; [k: `data-${string}`]: string | undefined }) {
  return (
    <header id={id} data-app-shell data-component="AppShell" className="flex flex-wrap items-center gap-x-[18px] gap-y-2 border-b border-[var(--hive-border)] px-4 py-2" {...rest}>
      {brand ?? (
        <a href="/ide/" className="flex items-center gap-2.5" aria-label={brandLabel}>
          <img src="/ide/logo.webp" alt="" width={34} height={34} data-logo className="size-[34px] rounded-[8px] object-cover" />
          <span className="font-[family-name:var(--hive-font-title)] text-[20px] font-bold tracking-tight">rag3weaver</span>
        </a>
      )}
      <nav className="flex flex-wrap items-center gap-1" aria-label="Pages">
        {tabs.map((t) =>
          t.soon ? (
            <span key={t.id} data-tab={t.id} aria-disabled="true" className="inline-flex items-center gap-1.5 rounded-[8px] px-3.5 py-2 text-sm text-[var(--hive-text-2)]">
              {t.label}
              <SoonPill />
            </span>
          ) : (
            <a key={t.id} href={t.href} data-tab={t.id} aria-current={active === t.id ? "page" : undefined}
              className={cx("rounded-[8px] px-3.5 py-2 text-sm", active === t.id ? "bg-[var(--hive-lavender)] font-semibold text-[var(--hive-page)]" : "text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]")}>
              {t.label}
            </a>
          ),
        )}
      </nav>
      <div className="ml-auto flex min-w-0 items-center gap-2">{right}</div>
    </header>
  );
}

/// **The page's grid**: the left zone fixed, the centre flexible, the right zone fixed; every zone `min-width: 0`.
/// Narrower than 1100 px, the right zone goes under the centre; narrower than 900 px, every zone stacks. A page says
/// only which zones it fills.
export function PageGrid({ left: leftZone, centre, right: rightZone, head, leftOpen = true, rightOpen = true }: { left?: ReactNode; centre: ReactNode; right?: ReactNode; head?: ReactNode; leftOpen?: boolean; rightOpen?: boolean }) {
  // A folded zone leaves its place to the centre (Lucie, 29 November 2026: « moyen de replier les side bars »).
  const left = leftOpen ? leftZone : undefined;
  const right = rightOpen ? rightZone : undefined;
  const cols = left && right
    ? "min-[900px]:[grid-template-columns:280px_minmax(0,1fr)] min-[1100px]:[grid-template-columns:280px_minmax(0,1fr)_320px]"
    : left ? "min-[900px]:[grid-template-columns:280px_minmax(0,1fr)]"
    : right ? "min-[1100px]:[grid-template-columns:minmax(0,1fr)_320px]" : "";
  return (
    <div data-component="PageGrid" className={cx("grid w-full gap-4 [grid-template-columns:minmax(0,1fr)]", cols)}>
      {head ? <div className="col-span-full min-w-0">{head}</div> : null}
      {left ? <div data-zone="left" className="min-w-0 space-y-3">{left}</div> : null}
      <div data-zone="centre" className="min-w-0">{centre}</div>
      {right ? <div data-zone="right" className={cx("min-w-0 space-y-3", left ? "min-[900px]:col-span-2 min-[1100px]:col-span-1" : null)}>{right}</div> : null}
    </div>
  );
}

/// **A panel**: a section on the panel surface, its title in the titles' font, an optional tag or link on the right;
/// `tone` borders it in the waiting (gold) or action (violet) accent.
export function Panel({ title, aside, tone, children, id, className }: { title?: ReactNode; aside?: ReactNode; tone?: "wait" | "action"; children?: ReactNode; id?: string; className?: string }) {
  return (
    <section id={id} data-component="Panel" data-tone={tone}
      className={cx("min-w-0 space-y-2.5 rounded-[var(--hive-radius)] border bg-[var(--hive-panel)] p-3.5",
        tone === "wait" ? "border-[var(--hive-wait)]" : tone === "action" ? "border-[var(--hive-action)]" : "border-[var(--hive-border)]", className)}>
      {title ? (
        <div className="flex min-w-0 items-baseline gap-2">
          <h2 className={cx("font-[family-name:var(--hive-font-title)] text-base font-semibold", tone === "wait" && "text-[var(--hive-wait)]")}>{title}</h2>
          {aside ? <div className="ml-auto min-w-0 text-xs text-[var(--hive-text-2)]">{aside}</div> : null}
        </div>
      ) : null}
      {children}
    </section>
  );
}

/// **The label of a section**: capitals, spaced, in the labels' font.
export function SectionHeader({ children, right }: { children: ReactNode; right?: ReactNode }) {
  return (
    <div data-component="SectionHeader" className="flex min-w-0 items-center gap-2">
      <span className="font-[family-name:var(--hive-font-mono)] text-[11px] uppercase tracking-[0.12em] text-[var(--hive-text-2)]">{children}</span>
      {right ? <span className="ml-auto min-w-0">{right}</span> : null}
    </div>
  );
}

/// **A corner mark** of a card (Lucie, 30 November 2026: « si plus tard on veut mettre d'autres types de pastilles »):
/// a specimen, something unread, a pin, a deadline at risk. Small, its meaning on hover.
export type Pastille = "specimen" | "unread" | "pinned" | "deadline";
const PASTILLE: Record<Pastille, { title: string; node: ReactNode }> = {
  specimen: { title: "spécimen : un contenu d'exemple, en attendant les vraies données", node: <span className="block size-2 rounded-full bg-[var(--hive-wait)]" /> },
  unread: { title: "non lu depuis ta dernière visite", node: <span className="block size-2 rounded-full bg-[var(--hive-action)]" /> },
  pinned: { title: "épinglé : ton choix, gardé au prochain plan", node: <Pin className="size-3 text-[var(--hive-wait)]" /> },
  deadline: { title: "son échéance est menacée", node: <Clock className="size-3 text-[var(--hive-wait)]" /> },
};
export function CornerMarks({ marks }: { marks: Pastille[] }) {
  return (
    <span data-corner className="float-right ml-2 flex items-center gap-1 pt-0.5">
      {marks.map((m) => <span key={m} role="img" aria-label={PASTILLE[m].title} title={PASTILLE[m].title} data-pastille={m}>{PASTILLE[m].node}</span>)}
    </span>
  );
}

/// **A card** inside a panel or a column: the card surface; `open` marks the selected one. `corner`: its marks, in a row
/// of the top corner **inside** its borders, in the flow — they stack, never spill over the card nor cover its header.
/// `thread`: the address of the thread tied to the card (a ticket's, or the task's that handles it) — its shortcut in the
/// corner row, always seen, in both densities (Lucie, 30 November 2026: « Ouvrir le fil » on the card).
export function Card({ open, compact, corner, thread, children, className, ...rest }: { open?: boolean; compact?: boolean; corner?: Pastille[]; thread?: string; children?: ReactNode; className?: string; [k: `data-${string}`]: string | undefined }) {
  return (
    <div data-component="Card" data-open={open ? "true" : undefined} {...rest}
      // `shrink-0`: in a column that scrolls (a flex column), a card keeps the height of its content and the column
      // scrolls; it never gets crushed to fit (30 November 2026: an `overflow: hidden` let the cards shrink and cut).
      // One padding in both densities: the card's inside does not move from one view to the other — its marks and its
      // text keep their place (Lucie, 30 November 2026: the mark shifted left, the text right, the card grew).
      data-density={compact ? "compact" : "normal"}
      className={cx("min-w-0 shrink-0 rounded-[var(--hive-radius-card)] border px-3 py-2.5",
        open ? "border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "border-[var(--hive-border)] bg-[var(--hive-card)]", className)}>
      {corner?.length || thread ? (
        <span className="float-right ml-2 flex items-center gap-1.5">
          {thread ? <a href={thread} data-thread-link title="ouvrir le fil" aria-label="ouvrir le fil" className="text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]"><MessageSquare className="size-3.5" /></a> : null}
          {corner?.length ? <CornerMarks marks={corner} /> : null}
        </span>
      ) : null}
      {children}
    </div>
  );
}

/// **A state's badge**, a pill in the labels' font: en cours, t'attend, propose, prêt, à prendre, urgent (filled).
export type BadgeState = "en-cours" | "attend" | "propose" | "pret" | "a-prendre" | "urgent";
const BADGE: Record<BadgeState, string> = {
  "en-cours": "border-[var(--hive-lavender)] text-[var(--hive-lavender)]",
  attend: "border-[var(--hive-wait)] text-[var(--hive-wait)]",
  propose: "border-[var(--hive-action)] text-[var(--hive-action)]",
  pret: "border-[var(--hive-ready)] text-[var(--hive-ready)]",
  "a-prendre": "border-[var(--hive-text-2)] text-[var(--hive-text-2)]",
  urgent: "border-[var(--hive-wait)] bg-[var(--hive-wait)] font-bold text-[var(--hive-page)]",
};
export function Badge({ state, children }: { state: BadgeState; children: ReactNode }) {
  return (
    <span data-component="Badge" data-state={state} className={cx("inline-flex shrink-0 items-center rounded-full border px-2 py-0.5 font-[family-name:var(--hive-font-mono)] text-[10.5px] leading-none", BADGE[state])}>
      {children}
    </span>
  );
}

function SoonPill() {
  return <span className="rounded-full border border-[var(--hive-border)] px-1.5 py-px text-[11px] leading-none text-[var(--hive-text-2)]">bientôt</span>;
}

/// **« bientôt »**: a function not there yet, in its place, disabled, saying what it will do.
export function Soon({ id, label, what }: { id?: string; label: ReactNode; what: string }) {
  return (
    <span data-component="Soon" data-soon={id} aria-disabled="true" title={what}
      className="inline-flex min-w-0 max-w-full flex-wrap items-center gap-x-2 gap-y-1 rounded-[8px] border border-dashed border-[var(--hive-border)] px-3 py-1.5 text-sm text-[var(--hive-text-2)]">
      <span className="min-w-0 [overflow-wrap:anywhere]">{label}</span>
      <SoonPill />
    </span>
  );
}

/// **« spécimen »**: a real place filled with an example, for want of real data. Discreet, so as never to hide the real
/// layout (Lucie, 30 November 2026: a tag over a card hid its pin): a small dot in the element's corner, « spécimen » on
/// hover; the page says it once, by `SpecimenLegend`. `inline`: the dot after the content (a field, a figure in a line).
/// `bare`: the content marks itself (a card's `corner={["specimen"]}`), so the dot is not drawn twice.
export function Specimen({ children, id, inline, bare }: { children: ReactNode; id?: string; inline?: boolean; bare?: boolean }) {
  // Inside the element's bounds, never spilling over: a scrolling column would cut it (Lucie, 30 November 2026).
  const dot = bare ? null : (
    <span role="img" aria-label="spécimen" title="spécimen : un contenu d'exemple, en attendant les vraies données" data-pastille="specimen"
      className={cx("size-2 rounded-full bg-[var(--hive-wait)]", inline ? "shrink-0" : "absolute right-1.5 top-1.5 z-10")} />
  );
  return inline ? (
    <div data-component="Specimen" data-specimen={id ?? ""} className="flex min-w-0 items-center gap-2">
      <div className="min-w-0 flex-1">{children}</div>
      {dot}
    </div>
  ) : (
    <div data-component="Specimen" data-specimen={id ?? ""} className="relative min-w-0 shrink-0">
      {dot}
      {children}
    </div>
  );
}

/// **The page says it once**: « contenu d'exemple : spécimen », shown while the page holds at least one specimen.
export function SpecimenLegend() {
  const [shown, setShown] = useState(false);
  useEffect(() => {
    const look = () => setShown(!!document.querySelector('[data-component="Specimen"]'));
    look();
    const seen = new MutationObserver(look);
    seen.observe(document.body, { childList: true, subtree: true });
    return () => seen.disconnect();
  }, []);
  if (!shown) return null;
  return (
    <div data-specimen-legend className="mb-3 flex items-center justify-end gap-2 text-xs text-[var(--hive-text-2)]">
      <span className="size-2 rounded-full bg-[var(--hive-wait)]" aria-hidden />
      contenu d'exemple : spécimen
    </div>
  );
}

/// **The chips that filter**: each one on or off.
export function FilterChips({ chips, onToggle }: { chips: { id: string; label: string; on: boolean; attr?: Record<string, string> }[]; onToggle: (id: string) => void }) {
  return (
    <div data-component="FilterChips" className="flex flex-wrap items-center gap-2">
      {chips.map((c) => (
        <button key={c.id} type="button" aria-pressed={c.on} onClick={() => onToggle(c.id)} {...(c.attr ?? {})}
          className={cx("rounded-[8px] border px-3 py-1.5 text-[13px]", c.on ? "border-[var(--hive-lavender)] bg-[var(--hive-lavender)] text-[var(--hive-page)]" : "border-[var(--hive-border)] text-[var(--hive-text)]")}>
          {c.label}
        </button>
      ))}
    </div>
  );
}

/// **The steps of a graph, in a row**: done, current, to come.
export type Step = { label: string; state: "done" | "current" | "todo" };
export function StepStrip({ steps }: { steps: Step[] }) {
  return (
    <div data-component="StepStrip" className="flex flex-wrap items-center gap-[3px] rounded-[8px] bg-[var(--hive-page)] p-2">
      {steps.map((s, i) => (
        <span key={i} className="inline-flex items-center gap-[3px]">
          {i ? <span aria-hidden className="text-[11px] text-[var(--hive-border)]">→</span> : null}
          <span data-step={s.state}
            className={cx("rounded-[5px] px-1.5 py-0.5 font-[family-name:var(--hive-font-mono)] text-[10.5px]",
              s.state === "current" ? "bg-[var(--hive-action)] font-bold text-[var(--hive-page)]" : s.state === "done" ? "border border-[var(--hive-ready-border)] text-[var(--hive-ready)]" : "border border-[var(--hive-border)] text-[var(--hive-text-2)]")}>
            {s.label}
          </span>
        </span>
      ))}
    </div>
  );
}

/// **A line of a thread**: its time, then its text.
export function ThreadMessage({ time, children }: { time?: string; children: ReactNode }) {
  return (
    <div data-component="ThreadMessage" className="flex min-w-0 gap-2 text-xs leading-[1.4]">
      {time ? <span className="shrink-0 font-[family-name:var(--hive-font-mono)] text-[var(--hive-text-2)]">{time}</span> : null}
      <span className="min-w-0">{children}</span>
    </div>
  );
}

/// **Nothing here yet**.
export function EmptyState({ children }: { children?: ReactNode }) {
  return (
    <p data-component="EmptyState" data-empty className="rounded-[8px] border border-dashed border-[var(--hive-border)] p-2 text-[13px] text-[var(--hive-text-2)]">
      {children ?? "rien ici pour l'instant"}
    </p>
  );
}

/// **The kanban**: its columns side by side, `repeat(n, minmax(240px, 1fr))`, scrolling sideways in their own frame
/// only when the screen is too narrow.
/// The columns are as tall as the window leaves below the board's top: measured, and measured again when the window
/// changes, so that each column scrolls its own cards and the page does not scroll with the longest one.
export function Board({ columns, children }: { columns: number; children: ReactNode }) {
  const frame = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const fit = () => {
      const f = frame.current;
      if (f) f.style.setProperty("--hive-board-height", `${Math.max(320, Math.floor(window.innerHeight - f.getBoundingClientRect().top - 20))}px`);
    };
    fit();
    window.addEventListener("resize", fit);
    const seen = new ResizeObserver(fit);
    seen.observe(document.body);
    return () => {
      window.removeEventListener("resize", fit);
      seen.disconnect();
    };
  }, []);
  return (
    <div ref={frame} data-component="Board" data-board-frame className="min-w-0 overflow-x-auto pb-1">
      <div className="grid gap-2.5" style={{ gridTemplateColumns: `repeat(${Math.max(1, columns)}, minmax(240px, 1fr))` }}>{children}</div>
    </div>
  );
}

/// **A column of the kanban**: its title in its colour (a variable the page gives, the table's) and its count stay in
/// place; its cards scroll inside the column (Lucie, 29 November 2026: « un scroll par colonne, plutôt que le
/// global »). The column is as tall as the screen allows (`--hive-board-height`, which a page may set).
export function BoardColumn({ id, title, tone, count, icon, onAdd, children, ...rest }: { id: string; title: ReactNode; tone?: string; count: number; icon?: ReactNode; onAdd?: () => void; children?: ReactNode; [k: `data-${string}`]: string | undefined }) {
  return (
    <section data-component="BoardColumn" data-column={id} {...rest}
      className="flex max-h-[var(--hive-board-height,calc(100dvh-14rem))] min-h-0 min-w-0 flex-col gap-2 self-start rounded-[12px] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-2.5"
      style={tone ? ({ "--hive-column": tone } as React.CSSProperties) : undefined}>
      <div className="flex min-w-0 shrink-0 items-center gap-2">
        {icon ? <span className="shrink-0 text-[var(--hive-column,var(--hive-lavender))] [&>svg]:size-4">{icon}</span> : null}
        <span className="truncate font-[family-name:var(--hive-font-title)] text-sm font-semibold text-[var(--hive-column,var(--hive-lavender))]">{title}</span>
        <span className="font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]" data-count>{count}</span>
        {onAdd ? (
          <button type="button" data-column-add onClick={onAdd} title="Nouveau ticket dans cette colonne" className="ml-auto rounded-[6px] px-1.5 text-base leading-none text-[var(--hive-text-2)] hover:bg-[var(--hive-card)] hover:text-[var(--hive-text)]">+</button>
        ) : null}
      </div>
      <div data-column-cards className="-mr-1.5 flex min-h-0 flex-col gap-2 overflow-y-auto pr-1.5 [scrollbar-width:thin]">{children}</div>
    </section>
  );
}

/// **A side sheet** over the page, from the right (a ticket opened from the board, as in a tracker): its breadcrumb and
/// its tools on top, its body, and a column of fields on the right when `aside` is given. Escape or the veil closes
/// it; « agrandir » takes the whole width.
export function Drawer({ crumbs, tools, aside, children, onClose }: { crumbs: ReactNode; tools?: ReactNode; aside?: ReactNode; children: ReactNode; onClose: () => void }) {
  const [wide, setWide] = useState(false);
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);
  return (
    <div data-component="Drawer" className="fixed inset-0 z-50 flex justify-end">
      <button type="button" aria-label="Fermer" onClick={onClose} className="absolute inset-0 bg-[var(--hive-page)]/70 backdrop-blur-[2px]" />
      <div role="dialog" aria-modal="true" className={cx("relative flex h-full min-w-0 flex-col border-l border-[var(--hive-border)] bg-[var(--hive-panel)] shadow-2xl", wide ? "w-full" : "w-[min(1100px,100%)] min-[1400px]:w-[52vw]")}>
        <div className="flex min-w-0 items-center gap-2 border-b border-[var(--hive-border)] px-5 py-3 text-sm">
          <div className="flex min-w-0 items-center gap-2 text-[var(--hive-text-2)]">{crumbs}</div>
          <div className="ml-auto flex items-center gap-1">
            {tools}
            <button type="button" data-drawer-wide onClick={() => setWide(!wide)} title={wide ? "réduire" : "agrandir"} className="rounded-[7px] px-2 py-1 text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">{wide ? "⇲" : "⤢"}</button>
            <button type="button" data-drawer-close onClick={onClose} title="fermer (Échap)" className="rounded-[7px] px-2 py-1 text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">✕</button>
          </div>
        </div>
        <div className="flex min-h-0 flex-1">
          <div className="min-w-0 flex-1 overflow-y-auto px-7 py-6">{children}</div>
          {aside ? <aside className="hidden w-[280px] shrink-0 overflow-y-auto border-l border-[var(--hive-border)] px-5 py-6 min-[900px]:block">{aside}</aside> : null}
        </div>
      </div>
    </div>
  );
}

/// **A field of a side sheet's column**: its label, then its value.
export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div data-component="Field" className="grid grid-cols-[6.5rem_minmax(0,1fr)] items-baseline gap-2 py-1.5 text-[13px]">
      <span className="text-[var(--hive-text-2)]">{label}</span>
      <span className="min-w-0">{children}</span>
    </div>
  );
}

/// **A centred dialog** over the page (a new ticket): its breadcrumb, its body, its footer of buttons.
export function Dialog({ crumbs, footer, children, onClose }: { crumbs: ReactNode; footer: ReactNode; children: ReactNode; onClose: () => void }) {
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);
  return (
    <div data-component="Dialog" className="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto px-4 pt-[12vh]">
      <button type="button" aria-label="Fermer" onClick={onClose} className="absolute inset-0 bg-[var(--hive-page)]/70 backdrop-blur-[2px]" />
      <div role="dialog" aria-modal="true" className="relative w-[min(1000px,100%)] overflow-hidden rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] shadow-2xl">
        <div className="flex items-center gap-2 px-8 pt-6 text-sm text-[var(--hive-text-2)]">{crumbs}</div>
        <div className="px-8 py-5">{children}</div>
        <div className="flex flex-wrap items-center gap-3 border-t border-[var(--hive-border)] bg-[var(--hive-page)]/40 px-8 py-4">{footer}</div>
      </div>
    </div>
  );
}
