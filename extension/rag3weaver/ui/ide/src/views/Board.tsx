import { useEffect, useState } from "react";
import { FileText, GitBranch } from "lucide-react";
import type { HostState } from "@/lib/host";
import { Badge, Board as Kanban, BoardColumn, Card, EmptyState, FilterChips, Soon, Specimen, type BadgeState } from "@/components/hive";
import specimens from "@/lib/specimens.json";
import { NewTicketDialog, TicketDrawer, type OpenTicket } from "@/views/Ticket";

/// A ticket of the mock-up (`specimens.json`, home.tickets): what a column shows while it has no real card.
type SpecimenTicket = { id: number; prio?: string; project: string; repos?: string[]; col: string; title: string; team?: string; agent?: string; pill?: string; about?: string; events?: [string, string][]; actions?: string[] };
const SPECIMEN_TICKETS = (specimens as unknown as { home: { tickets: SpecimenTicket[] } }).home.tickets;
/// The badge of a mock-up's pill, by how it reads.
const pillState = (pill = ""): BadgeState =>
  /bloqué|attend/.test(pill) ? "attend" : /verte|prêt/.test(pill) ? "pret" : /prendre/.test(pill) ? "a-prendre" : "en-cours";

// **The board of the hive's home** (29 November 2026, the mock-up « L'accueil de la ruche »): the columns the host
// composes (`GET /ide/board`) from its declared table — the open tickets of the repositories it holds, the agents'
// tasks by their teammate's state —, drawn with the shared components. Nothing of a column is written here: titles,
// colours, what a column takes and how many cards it shows first come from `templates/ide/board.json` (or the user's
// copy). The scope (the whole hive, a project, a repository) comes from the left zone.
type Card = {
  kind: "ticket" | "task";
  id: string;
  project?: string;
  repo?: string;
  title?: string | null;
  state?: string | null;
  path?: string;
  family?: string | null;
  gravity?: string | null;
  reachable?: string | null;
  parent?: string;
  task?: string;
  waiting_answer?: boolean;
};
type Column = { id: string; title: string; color?: string; soon?: string; shown?: number; cards: Card[] };
export type BoardData = { columns: Column[]; misfiled: { project: string; path: string }[]; source: string; warning?: string };
export type Scope = { kind: "all" } | { kind: "project"; name: string; paths: string[] } | { kind: "repo"; name: string; path: string };

const STATE_TEXT: Record<string, string> = { running: "au travail", waiting: "attend", ended: "fini", error: "arrêté" };
/// A ticket's short reference: its file name, without the date and the extension.
const refOf = (path = "") => (path.split("/").pop() ?? path).replace(/\.md$/, "").replace(/^\d{4}-\d{2}-\d{2}-/, "");

export function Board({ state, scope = { kind: "all" } }: { state: HostState; scope?: Scope }) {
  const [board, setBoard] = useState<BoardData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [compact, setCompact] = useState(true);
  const [family, setFamily] = useState<string | null>(null);
  const [reachable, setReachable] = useState(false);
  const [unfolded, setUnfolded] = useState<Record<string, boolean>>({});
  // A ticket opened in the side sheet; the new ticket's dialog.
  const [open, setOpen] = useState<OpenTicket | null>(null);
  const [creating, setCreating] = useState(false);
  // The host pushes its state when something moves: the board is read again then.
  useEffect(() => {
    fetch("/ide/board")
      .then((r) => r.json())
      .then((r) => {
        if (!r.ok) throw new Error(r.error ?? "board refusé");
        setBoard(r.result as BoardData);
        setError(null);
      })
      .catch((e: Error) => setError(e.message));
  }, [state]);

  const inScope = (k: Card) =>
    scope.kind === "all" ||
    (scope.kind === "repo" && (k.repo === scope.path || k.project === scope.name)) ||
    (scope.kind === "project" && (scope.paths.includes(k.repo ?? "") || scope.paths.some((p) => p.split("/").pop() === k.project)));
  const keep = (k: Card) =>
    inScope(k) && (k.kind !== "ticket" || ((!family || k.family === family) && (!reachable || /^\s*\**\s*oui/i.test(k.reachable ?? ""))));
  const families = [...new Set((board?.columns ?? []).flatMap((c) => c.cards).filter((k) => k.kind === "ticket" && k.family).map((k) => k.family as string))].sort();
  const scopeText = scope.kind === "all" ? "Vue globale" : scope.kind === "project" ? `${scope.name} · tous ses dépôts` : scope.name;
  const columns = board?.columns ?? [];

  return (
    <div id="board" className="min-w-0 space-y-3" data-density={compact ? "compact" : "normal"}>
      <div className="flex min-w-0 flex-wrap items-center gap-3">
        <h2 className="font-[family-name:var(--hive-font-title)] text-xl font-bold" data-board-scope>{scopeText}</h2>
        <button type="button" data-new-ticket-open onClick={() => setCreating(true)} className="ml-auto rounded-[8px] bg-[var(--hive-action)] px-3 py-1.5 text-[13px] font-semibold text-[var(--hive-page)]">＋ Nouveau ticket</button>
        <div className="inline-flex overflow-hidden rounded-[8px] border border-[var(--hive-border)] text-[13px]" role="group" aria-label="Densité des cartes">
          {(["compact", "normal"] as const).map((d) => (
            <button key={d} type="button" data-density-choice={d} aria-pressed={compact === (d === "compact")} onClick={() => setCompact(d === "compact")}
              className={`px-3 py-1.5 ${compact === (d === "compact") ? "bg-[var(--hive-lavender)] font-semibold text-[var(--hive-page)]" : "text-[var(--hive-text)]"}`}>
              {d === "compact" ? "Compactes" : "Normales"}
            </button>
          ))}
        </div>
      </div>
      {board ? (
        <div data-filters>
          <FilterChips
            chips={[
              ...families.map((f) => ({ id: f, label: f, on: family === f, attr: { "data-filter-family": f } })),
              { id: "__reachable", label: "atteignable en service", on: reachable, attr: { "data-filter-reachable": "" } },
            ]}
            onToggle={(id) => (id === "__reachable" ? setReachable(!reachable) : setFamily(family === id ? null : id))}
          />
        </div>
      ) : null}
      {error ? <p className="text-sm text-destructive" role="alert">{error}</p> : null}
      {board?.warning ? <p className="text-sm text-destructive" role="alert" data-board-warning>{board.warning}</p> : null}
      {board && board.misfiled.length ? (
        <p className="text-xs text-[var(--hive-text-2)]" data-misfiled={board.misfiled.length} title={board.misfiled.map((m) => `${m.project} : ${m.path}`).join("\n")}>
          {board.misfiled.length} ticket(s) fermé(s) par leur État mais pas rangé(s) dans closed/ : hors du board.
        </p>
      ) : null}
      <Kanban columns={columns.length}>
        {columns.map((c) => {
          const cards = c.cards.filter(keep);
          const visible = unfolded[c.id] ? cards : cards.slice(0, c.shown ?? 12);
          const rest = cards.length - visible.length;
          return (
            <BoardColumn key={c.id} id={c.id} title={c.title} tone={c.color} count={cards.length}>
              {visible.map((k) => <CardView key={k.id} card={k} compact={compact} onOpen={() => setOpen({ ref: refOf(k.path), title: k.title || refOf(k.path), project: k.project, column: c.title, path: k.path, repo: k.repo, family: k.family, gravity: k.gravity, reachable: k.reachable, state: k.state })} />)}
              {rest > 0 ? (
                <button type="button" data-more onClick={() => setUnfolded({ ...unfolded, [c.id]: true })}
                  className="rounded-[8px] border border-dashed border-[var(--hive-border)] px-2 py-1.5 text-xs text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">
                  voir les {rest} autres
                </button>
              ) : null}
              {!cards.length ? <ColumnSpecimens column={c.id} columnTitle={c.title} onOpen={setOpen} compact={compact} fallback={c.soon ? <Soon id={`column-${c.id}`} label="bientôt dans cette colonne" what={c.soon} /> : <EmptyState />} /> : null}
            </BoardColumn>
          );
        })}
      </Kanban>
      {open ? <TicketDrawer ticket={open} state={state} onClose={() => setOpen(null)} /> : null}
      {creating ? <NewTicketDialog project={scope.kind === "all" ? (board?.columns.flatMap((c) => c.cards)[0]?.project ?? "la ruche") : scope.name} onClose={() => setCreating(false)} /> : null}
    </div>
  );
}

function CardView({ card, compact, onOpen }: { card: Card; compact: boolean; onOpen: () => void }) {
  const isTask = card.kind === "task";
  const href = isTask && card.parent && card.task ? `/ide/code/${card.parent}/taches/${encodeURIComponent(card.task)}` : undefined;
  const title = card.title || (isTask ? card.task : refOf(card.path)) || card.id;
  const body = (
    <div className="space-y-1.5">
      <div className="flex min-w-0 items-center gap-1.5 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">
        {isTask ? <GitBranch className="size-3 shrink-0" /> : <FileText className="size-3 shrink-0" />}
        <span className="min-w-0 truncate">{isTask ? card.task : refOf(card.path)}{card.project ? ` · ${card.project}` : ""}</span>
        <span className="ml-auto flex shrink-0 items-center gap-1">
          {isTask && card.state ? (
            <span data-card-state={card.state}>
              <Badge state={card.waiting_answer ? "attend" : card.state === "running" ? "en-cours" : card.state === "ended" ? "pret" : card.state === "error" ? "attend" : "a-prendre"}>
                {card.waiting_answer ? "t'attend" : STATE_TEXT[card.state] ?? card.state}
              </Badge>
            </span>
          ) : null}
          {!isTask && card.family ? <Badge state="a-prendre">{card.family}</Badge> : null}
        </span>
      </div>
      <div className="text-sm font-semibold leading-[1.3]" data-card-title>{title}</div>
      {!compact ? (
        <div className="space-y-0.5 text-xs text-[var(--hive-text-2)]" data-card-meta>
          {!isTask && card.gravity ? <div title="Gravité">{card.gravity}</div> : null}
          {!isTask && card.reachable ? <div title="Atteignable en service">en service : {card.reachable}</div> : null}
          {!isTask && card.path ? <div className="truncate font-[family-name:var(--hive-font-mono)]" title={card.path}>{card.path}</div> : null}
        </div>
      ) : null}
    </div>
  );
  return (
    <Card compact={compact} data-card={card.id} data-card-kind={card.kind}>
      {href ? <a href={href} className="block hover:opacity-90">{body}</a> : <button type="button" onClick={onOpen} className="block w-full text-left hover:opacity-90">{body}</button>}
    </Card>
  );
}

/// **A column's specimens**: the mock-up's cards of this column, each tagged « spécimen », while it has no real card;
/// a column the mock-up leaves empty keeps its empty state.
function ColumnSpecimens({ column, columnTitle, compact, fallback, onOpen }: { column: string; columnTitle: string; compact: boolean; fallback: React.ReactNode; onOpen: (t: OpenTicket) => void }) {
  const mine = SPECIMEN_TICKETS.filter((t) => t.col === column);
  if (!mine.length) return <>{fallback}</>;
  return (
    <>
      {mine.map((t) => (
        <Specimen key={t.id} id={`ticket-${t.id}`}>
          <Card compact={compact} data-card-specimen={String(t.id)}>
            <button type="button" className="block w-full space-y-1.5 text-left hover:opacity-90"
              onClick={() => onOpen({ specimen: true, ref: `#${t.id}`, title: t.title, project: t.project, column: columnTitle, about: t.about, events: t.events, actions: t.actions, assignee: [t.team, t.agent].filter(Boolean).join(" · "), labels: t.repos, gravity: t.prio === "urgent" ? "urgent" : t.prio === "bas" ? "basse" : "normale", pill: t.pill })}>
              <div className="flex min-w-0 items-center gap-1.5 pr-16 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">
                <span className="truncate">#{t.id} · {t.project}</span>
                {t.prio === "urgent" ? <Badge state="urgent">urgent</Badge> : t.prio === "bas" ? <span>bas</span> : null}
                {t.pill ? <Badge state={pillState(t.pill)}>{t.pill}</Badge> : null}
              </div>
              <div className="text-sm font-semibold leading-[1.3]">{t.title}</div>
              <div className="flex flex-wrap gap-1">
                {(t.repos ?? []).map((r) => (
                  <span key={r} className="rounded-[5px] border border-[var(--hive-border)] bg-[var(--hive-panel)] px-1.5 py-px font-[family-name:var(--hive-font-mono)] text-[10.5px] text-[var(--hive-lavender)]">{r}</span>
                ))}
              </div>
              {!compact || t.agent ? <div className="text-xs text-[var(--hive-text-2)]">{[t.team, t.agent].filter(Boolean).join(" · ")}</div> : null}
            </button>
          </Card>
        </Specimen>
      ))}
    </>
  );
}
