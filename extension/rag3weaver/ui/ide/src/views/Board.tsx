import { useEffect, useState } from "react";
import { CircleDot, FileText, GitBranch, Rows3, Rows4 } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import type { HostState } from "@/lib/host";

// **The board of the hive's home** (29 November 2026, the mock-up « L'accueil de la ruche », lot A): the columns the
// host composes (`GET /ide/board`) from its declared table — the open tickets of the repositories it holds, the
// agents' tasks by their teammate's state. Nothing of a column is written here: titles, colours and what a column
// takes come from `templates/ide/board.json` (or the user's copy). A column that takes nothing yet says what it waits
// for, with « bientôt ». Markers of the witness: `#board [data-column]`, `[data-card][data-card-kind]`, `[data-density]`.
type Card = {
  kind: "ticket" | "task";
  id: string;
  project?: string;
  title?: string | null;
  state?: string | null;
  // a ticket
  path?: string;
  family?: string | null;
  gravity?: string | null;
  reachable?: string | null;
  // a task
  parent?: string;
  task?: string;
  waiting_answer?: boolean;
};
type Column = { id: string; title: string; color?: string; soon?: string; shown?: number; cards: Card[] };
export type BoardData = { columns: Column[]; misfiled: { project: string; path: string }[]; source: string; warning?: string };

const STATE_TEXT: Record<string, string> = { running: "au travail", waiting: "attend", ended: "fini", error: "arrêté" };

/// A ticket's short reference: its file name, without the date and the extension.
const refOf = (path = "") => (path.split("/").pop() ?? path).replace(/\.md$/, "").replace(/^\d{4}-\d{2}-\d{2}-/, "");

export function Board({ state }: { state: HostState }) {
  const [board, setBoard] = useState<BoardData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [compact, setCompact] = useState(true);
  // Lucie, 29 November 2026: the chips above the board — a family, and « atteignable en service » — and the columns
  // unfolded past their first cards.
  const [family, setFamily] = useState<string | null>(null);
  const [reachable, setReachable] = useState(false);
  const [unfolded, setUnfolded] = useState<Record<string, boolean>>({});
  const families = [...new Set((board?.columns ?? []).flatMap((c) => c.cards).filter((k) => k.kind === "ticket" && k.family).map((k) => k.family as string))].sort();
  const keep = (k: Card) =>
    k.kind !== "ticket" || ((!family || k.family === family) && (!reachable || /^\s*\**\s*oui/i.test(k.reachable ?? "")));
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

  return (
    <div id="board" className="min-w-0 space-y-3" data-density={compact ? "compact" : "normal"}>
      <div className="flex flex-wrap items-baseline gap-3">
        <h2 className="text-lg font-semibold">Vue globale</h2>
        <span className="text-sm text-muted-foreground">tous les dépôts, toutes les tâches</span>
        <div className="ml-auto inline-flex rounded-md border text-xs" role="group" aria-label="Densité des cartes">
          <button type="button" data-density-choice="compact" aria-pressed={compact} onClick={() => setCompact(true)} className={`inline-flex items-center gap-1 px-2 py-1 ${compact ? "bg-muted" : ""}`}>
            <Rows4 className="size-3" /> Compactes
          </button>
          <button type="button" data-density-choice="normal" aria-pressed={!compact} onClick={() => setCompact(false)} className={`inline-flex items-center gap-1 px-2 py-1 ${!compact ? "bg-muted" : ""}`}>
            <Rows3 className="size-3" /> Normales
          </button>
        </div>
      </div>
      {error ? <p className="text-sm text-destructive" role="alert">{error}</p> : null}
      {board?.warning ? <p className="text-sm text-destructive" role="alert" data-board-warning>{board.warning}</p> : null}
      {board && board.misfiled.length ? (
        <p className="text-xs text-muted-foreground" data-misfiled={board.misfiled.length} title={board.misfiled.map((m) => `${m.project} : ${m.path}`).join("\n")}>
          {board.misfiled.length} ticket(s) fermé(s) par leur État mais pas rangé(s) dans closed/ : hors du board.
        </p>
      ) : null}
      {families.length || board ? (
        <div className="flex flex-wrap items-center gap-2 text-xs" data-filters>
          {families.map((f) => (
            <button key={f} type="button" data-filter-family={f} aria-pressed={family === f} onClick={() => setFamily(family === f ? null : f)} className={`rounded-full border px-2 py-0.5 ${family === f ? "bg-primary text-primary-foreground" : ""}`}>
              {f}
            </button>
          ))}
          <button type="button" data-filter-reachable aria-pressed={reachable} onClick={() => setReachable(!reachable)} className={`rounded-full border px-2 py-0.5 ${reachable ? "bg-primary text-primary-foreground" : ""}`}>
            atteignable en service
          </button>
        </div>
      ) : null}
      {/* The columns side by side, always shown even empty; past the width, they scroll inside the board. */}
      <div className="overflow-x-auto pb-1">
        <div className="grid grid-flow-col auto-cols-[minmax(15rem,1fr)] gap-3">
          {(board?.columns ?? []).map((c) => {
            const cards = c.cards.filter(keep);
            const first = c.shown ?? 12;
            const visible = unfolded[c.id] ? cards : cards.slice(0, first);
            const rest = cards.length - visible.length;
            return (
              <div key={c.id} className="min-w-0 rounded-lg border bg-muted/30 p-2 self-start" data-column={c.id}>
                <div className="mb-2 flex items-center gap-2 text-sm font-medium">
                  <span className="size-2.5 rounded-full" style={{ background: c.color ?? "currentColor" }} aria-hidden />
                  <span>{c.title}</span>
                  <span className="ml-auto text-xs text-muted-foreground" data-count>{cards.length}</span>
                </div>
                <ul className="space-y-2">
                  {visible.map((k) => <CardView key={k.id} card={k} compact={compact} />)}
                </ul>
                {rest > 0 ? (
                  <button type="button" data-more className="mt-2 w-full rounded-md border border-dashed px-2 py-1 text-xs text-muted-foreground hover:text-foreground" onClick={() => setUnfolded({ ...unfolded, [c.id]: true })}>
                    voir les {rest} autres
                  </button>
                ) : null}
                {!cards.length && c.soon ? (
                  <p className="rounded-md border border-dashed p-2 text-xs text-muted-foreground" data-soon={`column-${c.id}`}>
                    <span className="mr-1 rounded bg-muted px-1 py-0.5 text-[10px] uppercase tracking-wide">bientôt</span>
                    {c.soon}
                  </p>
                ) : !cards.length ? (
                  <p className="rounded-md border border-dashed p-2 text-xs text-muted-foreground" data-empty>rien ici pour l'instant</p>
                ) : null}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function CardView({ card, compact }: { card: Card; compact: boolean }) {
  const isTask = card.kind === "task";
  const href = isTask && card.parent && card.task ? `/ide/code/${card.parent}/taches/${encodeURIComponent(card.task)}` : undefined;
  const title = card.title || (isTask ? card.task : refOf(card.path)) || card.id;
  const body = (
    <>
      <div className="flex items-center gap-1 text-[11px] text-muted-foreground">
        {isTask ? <GitBranch className="size-3" /> : <FileText className="size-3" />}
        <span className="truncate">{isTask ? card.task : refOf(card.path)}</span>
        {isTask && card.state ? (
          <Badge variant={card.state === "error" ? "destructive" : "secondary"} className="ml-auto" data-card-state={card.state}>
            {card.waiting_answer ? "attend ton oui" : STATE_TEXT[card.state] ?? card.state}
          </Badge>
        ) : null}
        {!isTask && card.family ? <Badge variant="outline" className="ml-auto">{card.family}</Badge> : null}
      </div>
      <div className="text-sm leading-snug" data-card-title>{title}</div>
      {!compact ? (
        <div className="space-y-0.5 text-xs text-muted-foreground" data-card-meta>
          {card.project ? <div className="flex items-center gap-1"><CircleDot className="size-3" /> {card.project}</div> : null}
          {!isTask && card.gravity ? <div title="Gravité">{card.gravity}</div> : null}
          {!isTask && card.reachable ? <div title="Atteignable en service">en service : {card.reachable}</div> : null}
          {!isTask && card.path ? <div className="truncate font-mono" title={card.path}>{card.path}</div> : null}
        </div>
      ) : null}
    </>
  );
  return (
    <li className="rounded-md border bg-background p-2 shadow-sm" data-card={card.id} data-card-kind={card.kind}>
      {href ? <a href={href} className="block space-y-1 hover:opacity-90">{body}</a> : <div className="space-y-1">{body}</div>}
    </li>
  );
}
