import { useEffect, useState } from "react";
import { FileText, GitBranch, ListFilter, PanelLeft, PanelRight, Plus, Search } from "lucide-react";
import { BoardIcon } from "@/components/hive/icons";
import { onFlux, type HostState } from "@/lib/host";
import { Badge, Board as Kanban, BoardColumn, Card, EmptyState, FilterChips, Soon, Specimen, type BadgeState } from "@/components/hive";
import specimens from "@/lib/specimens.json";
import { NewTicketDialog, TicketDrawer, type OpenTicket } from "@/views/Ticket";

/// A ticket of the mock-up (`specimens.json`, home.tickets): what a column shows while it has no real card.
type SpecimenTicket = { id: number; prio?: string; project: string; repos?: string[]; col: string; title: string; team?: string; agent?: string; pill?: string; about?: string; events?: [string, string][]; actions?: string[]; rank?: number; rank_why?: string; pinned?: boolean };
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
type Column = { id: string; title: string; color?: string; icon?: string; soon?: string; shown?: number; cards: Card[] };
export type BoardData = { columns: Column[]; misfiled: { project: string; path: string }[]; source: string; warning?: string };
/// The board's scope: everything, a project (its repositories' paths and backends), or one repository. A ticket's card
/// carries its repository's path; a task's card its repository's backend (`parent`).
export type Scope = { kind: "all" } | { kind: "project"; name: string; paths: string[]; backends: string[] } | { kind: "repo"; name: string; path: string; backend: string };

const STATE_TEXT: Record<string, string> = { running: "au travail", waiting: "attend", ended: "fini", error: "arrêté" };
/// A ticket's short reference: its file name, without the date and the extension.
const refOf = (path = "") => (path.split("/").pop() ?? path).replace(/\.md$/, "").replace(/^\d{4}-\d{2}-\d{2}-/, "");

export function Board({ state, scope = { kind: "all" }, tick = 0, leftOpen = true, rightOpen = true, onLeft, onRight }: { state: HostState; scope?: Scope; tick?: number; leftOpen?: boolean; rightOpen?: boolean; onLeft?: () => void; onRight?: () => void }) {
  const [board, setBoard] = useState<BoardData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [compact, setCompact] = useState(true);
  const [family, setFamily] = useState<string | null>(null);
  const [reachable, setReachable] = useState(false);
  const [unfolded, setUnfolded] = useState<Record<string, boolean>>({});
  // A ticket opened in the side sheet; the new ticket's dialog.
  const [open, setOpen] = useState<OpenTicket | null>(null);
  const [creating, setCreating] = useState<string | null>(null);
  // The toolbar's search and filters, shown on demand.
  const [search, setSearch] = useState("");
  const [searching, setSearching] = useState(false);
  const [filtering, setFiltering] = useState(false);
  const [view, setView] = useState<"board" | "backlog">("board");
  // The order of a column (Lucie, 30 November 2026): the gravity (the human's priority) or the machine's rank, which the
  // Monday replanning sets.
  const [sortBy, setSortBy] = useState<"gravity" | "rank">("gravity");
  // **The board is live** (D2b, 30 November 2026): a line in a task's mailbox (a task opened, a step, an end — from
  // this page, another tab, the terminal or an agent) or a ticket's file that changes makes the board read again, the
  // events of one burst grouped into one read.
  const [live, setLive] = useState(0);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const off = onFlux((d) => {
      const ev = d.evenement ?? {};
      const moves = d.sujet === "mailbox" || (d.sujet === "files" && /(^|\/)tickets\//.test(String(ev.path ?? "")));
      if (!moves) return;
      clearTimeout(timer);
      timer = setTimeout(() => setLive((n) => n + 1), 300);
    });
    return () => {
      clearTimeout(timer);
      off();
    };
  }, []);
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
  }, [state, tick, live]);

  const inScope = (k: Card) =>
    scope.kind === "all" ||
    (scope.kind === "repo" && (k.repo === scope.path || k.project === scope.name || (!!k.parent && k.parent === scope.backend))) ||
    (scope.kind === "project" && (scope.paths.includes(k.repo ?? "") || scope.paths.some((p) => p.split("/").pop() === k.project) || (!!k.parent && scope.backends.includes(k.parent))));
  const needle = search.trim().toLowerCase();
  const keep = (k: Card) =>
    inScope(k) &&
    (!needle || [k.title, k.path, k.task, k.project].some((s) => (s ?? "").toLowerCase().includes(needle))) &&
    (k.kind !== "ticket" || ((!family || k.family === family) && (!reachable || /^\s*\**\s*oui/i.test(k.reachable ?? ""))));
  const families = [...new Set((board?.columns ?? []).flatMap((c) => c.cards).filter((k) => k.kind === "ticket" && k.family).map((k) => k.family as string))].sort();
  const scopeText = scope.kind === "all" ? "Vue globale" : scope.kind === "project" ? `${scope.name} · tous ses dépôts` : scope.name;
  const columns = board?.columns ?? [];

  return (
    <div id="board" className="min-w-0 space-y-3" data-density={compact ? "compact" : "normal"}>
      {/* The toolbar (Lucie, 29 November 2026, after a tracker): fold the left zone, where we are, the views and the
          count; then search, filter, display, and fold the right zone. */}
      <div className="flex min-w-0 flex-wrap items-center gap-2 border-b border-[var(--hive-border)] pb-2.5">
        <ToolButton label={leftOpen ? "replier la colonne de gauche" : "déplier la colonne de gauche"} on={!leftOpen} onClick={onLeft} attr="fold-left"><PanelLeft className="size-4" /></ToolButton>
        <span className="h-5 w-px bg-[var(--hive-border)]" aria-hidden />
        <span className="text-sm text-[var(--hive-text-2)]">Ruche</span>
        <span className="text-sm text-[var(--hive-text-2)]" aria-hidden>/</span>
        <h2 className="truncate font-[family-name:var(--hive-font-title)] text-base font-semibold" data-board-scope>{scopeText}</h2>
        <div className="ml-auto flex items-center gap-1">
          <ToolButton label="rechercher" on={searching} onClick={() => { setSearching(!searching); if (searching) setSearch(""); }} attr="search"><Search className="size-4" /></ToolButton>
          <ToolButton label="filtrer" on={filtering || !!family || reachable} onClick={() => setFiltering(!filtering)} attr="filter"><ListFilter className="size-4" /></ToolButton>
          <span className="h-5 w-px bg-[var(--hive-border)]" aria-hidden />
          <ToolButton label={rightOpen ? "replier la colonne de droite" : "déplier la colonne de droite"} on={!rightOpen} onClick={onRight} attr="fold-right"><PanelRight className="size-4" /></ToolButton>
        </div>
      </div>
      <div className="flex min-w-0 flex-wrap items-center gap-3">
        <div className="inline-flex rounded-[9px] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-0.5 text-[13px]" role="group" aria-label="Vue">
          {(["board", "backlog"] as const).map((v) => (
            <button key={v} type="button" aria-pressed={view === v} onClick={() => setView(v)} data-view-choice={v}
              className={`rounded-[7px] px-3 py-1 ${view === v ? "bg-[var(--hive-card)] font-semibold" : "text-[var(--hive-text-2)]"}`}>{v === "board" ? "Tickets" : "Backlog"}</button>
          ))}
        </div>
        <button type="button" data-new-ticket-open onClick={() => setCreating("À faire")} className="inline-flex items-center gap-1 rounded-[8px] bg-[var(--hive-action)] px-2.5 py-1 text-[13px] font-semibold text-[var(--hive-page)]"><Plus className="size-3.5" /> Nouveau ticket</button>
        <label className="flex items-center gap-1.5 text-[13px] text-[var(--hive-text-2)]">trier par
          <select data-sort value={sortBy} onChange={(e) => setSortBy(e.target.value as "gravity" | "rank")} className="rounded-[7px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-1.5 py-0.5 text-[13px] text-[var(--hive-text)]">
            <option value="gravity">gravité</option>
            <option value="rank">rang machine</option>
          </select>
        </label>
        <span className="text-[13px] text-[var(--hive-text-2)]" data-total>{columns.flatMap((c) => c.cards.filter(keep)).length} tickets</span>
        {searching ? (
          <input autoFocus data-board-search value={search} onChange={(e) => setSearch(e.target.value)} placeholder="Rechercher un ticket, un dépôt, un chemin…"
            className="ml-auto w-[min(26rem,100%)] min-w-0 rounded-[8px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-3 py-1.5 text-sm placeholder:text-[var(--hive-text-2)]" />
        ) : null}
        <div className="inline-flex overflow-hidden rounded-[8px] border border-[var(--hive-border)] text-[13px] [&:not(:only-child)]:ml-0" role="group" aria-label="Densité des cartes">
          {(["compact", "normal"] as const).map((d) => (
            <button key={d} type="button" data-density-choice={d} aria-pressed={compact === (d === "compact")} onClick={() => setCompact(d === "compact")}
              className={`px-3 py-1.5 ${compact === (d === "compact") ? "bg-[var(--hive-lavender)] font-semibold text-[var(--hive-page)]" : "text-[var(--hive-text)]"}`}>
              {d === "compact" ? "Compactes" : "Normales"}
            </button>
          ))}
        </div>
      </div>
      {board && (filtering || family || reachable) ? (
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
            <BoardColumn key={c.id} id={c.id} title={c.title} tone={c.color} count={cards.length} icon={<BoardIcon name={c.icon} />} onAdd={() => setCreating(c.title)}>
              {visible.map((k) => <CardView key={k.id} card={k} compact={compact} onOpen={() => setOpen({ ref: refOf(k.path), title: k.title || refOf(k.path), project: k.project, column: c.title, path: k.path, repo: k.repo, family: k.family, gravity: k.gravity, reachable: k.reachable, state: k.state })} />)}
              {rest > 0 ? (
                <button type="button" data-more onClick={() => setUnfolded({ ...unfolded, [c.id]: true })}
                  className="rounded-[8px] border border-dashed border-[var(--hive-border)] px-2 py-1.5 text-xs text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">
                  voir les {rest} autres
                </button>
              ) : null}
              {/* A column the host does not fill yet says so, even when the mock-up's specimens show what it will hold. */}
              {!cards.length && c.soon ? <Soon id={`column-${c.id}`} label="bientôt dans cette colonne" what={c.soon} /> : null}
              {!cards.length ? <ColumnSpecimens column={c.id} columnTitle={c.title} onOpen={setOpen} compact={compact} sortBy={sortBy} fallback={c.soon ? null : <EmptyState />} /> : null}
            </BoardColumn>
          );
        })}
      </Kanban>
      {open ? <TicketDrawer ticket={open} state={state} onClose={() => setOpen(null)} /> : null}
      {creating !== null ? <NewTicketDialog column={creating} project={scope.kind === "all" ? (board?.columns.flatMap((c) => c.cards)[0]?.project ?? "la ruche") : scope.name} onClose={() => setCreating(null)} /> : null}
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
      {/* The only difference of the normal density: the rows of more information, drawn when the card has them. */}
      {!compact && !isTask && (card.gravity || card.reachable || card.path) ? (
        <div className="space-y-0.5 text-xs text-[var(--hive-text-2)]" data-card-meta>
          {!isTask && card.gravity ? <div title="Gravité">{card.gravity}</div> : null}
          {!isTask && card.reachable ? <div title="Atteignable en service">en service : {card.reachable}</div> : null}
          {!isTask && card.path ? <div className="truncate font-[family-name:var(--hive-font-mono)]" title={card.path}>{card.path}</div> : null}
        </div>
      ) : null}
    </div>
  );
  return (
    <Card compact={compact} data-card={card.id} data-card-kind={card.kind} thread={href}>
      {href ? <a href={href} className="block hover:opacity-90">{body}</a> : <button type="button" onClick={onOpen} className="block w-full text-left hover:opacity-90">{body}</button>}
    </Card>
  );
}

/// **A column's specimens**: the mock-up's cards of this column, each tagged « spécimen », while it has no real card;
/// a column the mock-up leaves empty keeps its empty state.
function ColumnSpecimens({ column, columnTitle, compact, fallback, onOpen, sortBy }: { column: string; columnTitle: string; compact: boolean; fallback: React.ReactNode; onOpen: (t: OpenTicket) => void; sortBy: "gravity" | "rank" }) {
  const mine = SPECIMEN_TICKETS.filter((t) => t.col === column).sort((a, b) => (sortBy === "rank" ? (a.rank ?? 99) - (b.rank ?? 99) : 0));
  if (!mine.length) return <>{fallback}</>;
  return (
    <>
      {mine.map((t) => (
        <Specimen key={t.id} id={`ticket-${t.id}`} bare>
          <Card compact={compact} data-card-specimen={String(t.id)} corner={t.pinned ? ["specimen", "pinned"] : ["specimen"]} thread={t.actions?.includes("Ouvrir le fil") ? "/ide/fil" : undefined}>
            <button type="button" className="block w-full space-y-1.5 text-left hover:opacity-90"
              onClick={() => onOpen({ specimen: true, ref: `#${t.id}`, title: t.title, project: t.project, column: columnTitle, about: t.about, events: t.events, actions: t.actions, assignee: [t.team, t.agent].filter(Boolean).join(" · "), labels: t.repos, gravity: t.prio === "urgent" ? "urgent" : t.prio === "bas" ? "basse" : "normale", pill: t.pill, rank: t.rank, rankWhy: t.rank_why, pinned: t.pinned })}>
              <div className="flex min-w-0 flex-wrap items-center gap-1.5 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">
                <span className="min-w-0 break-words">#{t.id} · {t.project}</span>
                {t.prio === "urgent" ? <Badge state="urgent">urgent</Badge> : t.prio === "bas" ? <span>bas</span> : null}
                {t.pill ? <Badge state={pillState(t.pill)}>{t.pill}</Badge> : null}
                {t.rank ? <span data-rank={t.rank} title={`rang machine : ${t.rank_why ?? ""}`} className="shrink-0 rounded-[5px] border border-[var(--hive-border)] px-1 text-[10.5px] text-[var(--hive-lavender)]">n° {t.rank}</span> : null}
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

/// A button of the toolbar: an icon, its label as its title, pressed when its state is on.
function ToolButton({ label, on, onClick, attr, children }: { label: string; on?: boolean; onClick?: () => void; attr: string; children: React.ReactNode }) {
  return (
    <button type="button" title={label} aria-label={label} aria-pressed={on} onClick={onClick} data-tool={attr}
      className={`rounded-[7px] p-1.5 ${on ? "bg-[var(--hive-card)] text-[var(--hive-text)]" : "text-[var(--hive-text-2)] hover:bg-[var(--hive-card)] hover:text-[var(--hive-text)]"}`}>
      {children}
    </button>
  );
}
