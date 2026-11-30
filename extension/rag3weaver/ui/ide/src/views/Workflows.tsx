import { useEffect, useState } from "react";
import { Badge, FilterChips, Specimen, StepStrip, type BadgeState, type Step } from "@/components/hive";
import { displayName, fetchState, type Backend } from "@/lib/host";
import { isPlumbing, type WfNode } from "@/lib/workflow";
import specimens from "@/lib/specimens.json";

// **The hive's workflows on the real graphs** (30 November 2026, Lucie: « quand verrai-je nos vrais workflows ? »): for
// each repository or backend the host holds (the memory included, the tasks and the workshop left out), its tools
// that are graphs — the tools `/ide/describe` names, each read by `/ide/graphe` — one card each: the repository and
// its kind, the tool's name and description, its steps (the nodes the editor's Simple view shows, the plumbing left
// out), its `.mmd` file, and « Ouvrir le graphe » to the editor on that graph. A tool the host serves itself has no
// graph and no card. A filter by repository; the mock-up's cards (`specimens.json`) stay below, under « À venir »,
// tagged « spécimen ».
type WfCard = { kind: string; title: string; about: string; steps: string[]; at?: number; where?: string; runs?: string; file?: string; badge?: string; tag?: string; href?: string; real?: string };
const SPEC = (specimens as { workflows: { cards: WfCard[] } }).workflows;

const badgeOf = (b = ""): BadgeState => (/attend/.test(b) ? "attend" : /propose/.test(b) ? "propose" : /bientôt/.test(b) ? "a-prendre" : "pret");
const stepsOf = (c: WfCard): Step[] => c.steps.map((label, i) => ({ label, state: c.at === undefined ? "todo" : i < c.at ? "done" : i === c.at ? "current" : "todo" }));
const KIND: Record<string, string> = { code: "dépôt de code", memory: "mémoire", project: "projet" };

/// The backends whose tools are shown: no task (its tools are its repository's), not the workshop.
const shown = (b: Backend) => !b.tache && !/\/backends\/atelier\//.test(b.manifest);

async function toolCards(b: Backend): Promise<WfCard[]> {
  const r = await fetch("/ide/describe", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ manifest: b.manifest }) }).then((x) => x.json());
  if (r.ok === false) return [];
  const tools = (((r.result ?? r).tools ?? []) as { name: string; description?: string }[]).slice().sort((x, y) => x.name.localeCompare(y.name));
  const cards = await Promise.all(
    tools.map(async (t) => {
      const g = await fetch(`/ide/graphe?${new URLSearchParams({ backend: b.id, tool: t.name })}`).then((x) => (x.ok ? x.json() : null)).catch(() => null);
      const graph = g?.result ?? g;
      if (!graph || graph.ok === false || graph.sans_graphe || !Array.isArray(graph.nodes)) return null;
      const card: WfCard = {
        kind: KIND[b.kind ?? ""] ?? b.kind ?? "dépôt",
        title: t.name,
        about: t.description ?? "",
        steps: (graph.nodes as WfNode[]).filter((n) => !isPlumbing(n)).map((n) => n.name),
        where: displayName(b),
        file: (graph.source ?? `${t.name}.mmd`).split("/").pop(),
        tag: b.id,
        href: `/ide/code/${b.id}/workflow/tool/${encodeURIComponent(t.name)}`,
        real: t.name,
      };
      return card;
    }),
  );
  return cards.filter((c): c is WfCard => c !== null);
}

export function Workflows() {
  const [filter, setFilter] = useState("tous");
  const [backends, setBackends] = useState<Backend[]>([]);
  const [real, setReal] = useState<WfCard[] | null>(null);
  useEffect(() => {
    let alive = true;
    fetchState()
      .then(async (s) => {
        const bs = s.backends.filter(shown);
        if (alive) setBackends(bs);
        const all = (await Promise.all(bs.map((b) => toolCards(b).catch(() => [] as WfCard[])))).flat();
        if (alive) setReal(all);
      })
      .catch(() => alive && setReal([]));
    return () => {
      alive = false;
    };
  }, []);
  const chips = [{ id: "tous", label: "Tous" }, ...backends.map((b) => ({ id: b.id, label: displayName(b) }))];
  const cards = (real ?? []).filter((c) => filter === "tous" || c.tag === filter);
  return (
    <div className="space-y-4" data-workflows>
      <div className="flex flex-wrap items-end gap-4">
        <div className="min-w-0">
          <h1 className="font-[family-name:var(--hive-font-title)] text-[28px] font-bold">Comment travaillent tes agents</h1>
          <p className="text-sm text-[var(--hive-text-2)]">Chaque carte est un vrai graphe d'outil d'un de tes dépôts. Ouvre-le pour le voir vivre, le régler ou le modifier, sans recompiler.</p>
        </div>
        <div className="ml-auto">
          <FilterChips chips={chips.map((f) => ({ id: f.id, label: f.label, on: filter === f.id, attr: { "data-filter": f.id } }))} onToggle={setFilter} />
        </div>
      </div>
      {real === null ? <p className="text-sm text-[var(--hive-text-2)]" data-workflows-loading>Lecture des graphes…</p> : null}
      {real !== null && !cards.length ? <p className="text-sm text-[var(--hive-text-2)]">Aucun graphe d'outil dans ce dépôt.</p> : null}
      <div className="grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(19rem,1fr))] min-[1500px]:[grid-template-columns:repeat(4,minmax(0,1fr))]">
        {cards.map((c) => <WorkflowCard key={c.href} card={c} />)}
      </div>
      <h2 className="pt-2 font-[family-name:var(--hive-font-title)] text-lg font-semibold" data-workflows-soon>À venir</h2>
      <div className="grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(19rem,1fr))] min-[1500px]:[grid-template-columns:repeat(4,minmax(0,1fr))]">
        {SPEC.cards.map((c) => (
          <Specimen key={c.title} id={`workflow-${c.file}`}>
            <WorkflowCard card={c} />
          </Specimen>
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-3 rounded-[var(--hive-radius)] border border-dashed border-[var(--hive-border)] p-4">
        <div className="min-w-0">
          <div className="font-[family-name:var(--hive-font-title)] text-base font-semibold">Un workflow à toi ?</div>
          <div className="text-[13px] text-[var(--hive-text-2)]">Pars d'un gabarit ou d'une page vide : l'éditeur écrit le .mmd, et ton graphe devient aussitôt un outil pour tes agents.</div>
        </div>
        <span className="ml-auto rounded-[8px] border border-[var(--hive-border)] px-3 py-1.5 text-sm text-[var(--hive-text-2)]" aria-disabled="true">Nouveau workflow · bientôt</span>
      </div>
    </div>
  );
}

/// A description longer than this many characters may pass three lines: the card offers « plus » to unfold it.
const LONG = 140;

function WorkflowCard({ card }: { card: WfCard }) {
  // **Three lines, then a click** (30 November 2026): a long description is cut at three lines so a row of cards no
  // longer stretches around one of them; « plus » unfolds it, by a click (touch and keyboard), not hover only.
  const [open, setOpen] = useState(false);
  const long = card.about.length > LONG;
  return (
    <article data-workflow-card {...(card.real ? { "data-workflow-real": card.real } : {})} className="flex h-full min-w-0 flex-col gap-2.5 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
      <div className="flex min-w-0 items-center gap-2">
        <span className="truncate font-[family-name:var(--hive-font-mono)] text-[11px] uppercase tracking-[0.1em] text-[var(--hive-text-2)]">{card.kind}</span>
        {card.badge ? <Badge state={badgeOf(card.badge)}>{card.badge}</Badge> : null}
      </div>
      <h2 className="font-[family-name:var(--hive-font-title)] text-[19px] font-semibold leading-tight">{card.title}</h2>
      <p data-description className={`whitespace-pre-line text-[13px] text-[var(--hive-lavender)] ${open ? "" : "line-clamp-3"}`}>{card.about}</p>
      {long ? (
        <button type="button" data-expand aria-expanded={open} onClick={() => setOpen((o) => !o)} className="self-start text-xs text-[var(--hive-text-2)] underline underline-offset-2">
          {open ? "moins" : "plus"}
        </button>
      ) : null}
      {card.steps.length ? <StepStrip steps={stepsOf(card)} /> : null}
      <div className="space-y-0.5 text-xs text-[var(--hive-text-2)]">
        {card.where ? <div>{card.where}</div> : null}
        {card.runs ? <div>{card.runs}</div> : null}
      </div>
      <div className="mt-auto flex flex-wrap items-center gap-2 pt-1">
        {card.href ? (
          <a href={card.href} data-open-graph className="rounded-[7px] bg-[var(--hive-action)] px-3.5 py-1.5 text-[13px] font-semibold text-[var(--hive-page)]">Ouvrir le graphe</a>
        ) : (
          <span className="rounded-[7px] bg-[var(--hive-action)] px-3.5 py-1.5 text-[13px] font-semibold text-[var(--hive-page)] opacity-70" aria-disabled="true" title="Le graphe de ce spécimen n'est pas encore dans le site.">Ouvrir le graphe</span>
        )}
        {card.file ? <span className="rounded-[6px] border border-[var(--hive-border)] px-2 py-1 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">{card.file}</span> : null}
      </div>
    </article>
  );
}
