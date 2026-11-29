import { useEffect, useState } from "react";
import { Badge, FilterChips, Specimen, StepStrip, type BadgeState, type Step } from "@/components/hive";
import specimens from "@/lib/specimens.json";

// **The hive's workflows** (29 November 2026, the mock-up « Les workflows de la ruche »): one card per workflow that
// runs — the instances of templates the host knows (`/ide/instances`) first, then the mock-up's cards
// (`specimens.json`, workflows), each tagged « spécimen », until the host knows them. A card opens its graph in the
// workflow editor.
type WfCard = { kind: string; title: string; about: string; steps: string[]; at?: number; where?: string; runs?: string; file?: string; badge?: string; tag?: string; href?: string };
type Instance = { id: string; backend: string; tool: string; template: { graph?: string }; values?: Record<string, unknown>; owner?: string | null; version?: { n?: number | null; date?: string | null; imprint?: string | null } };
const SPEC = (specimens as { workflows: { filters: { id: string; label: string }[]; cards: WfCard[] } }).workflows;

const badgeOf = (b = ""): BadgeState => (/attend/.test(b) ? "attend" : /propose/.test(b) ? "propose" : /bientôt/.test(b) ? "a-prendre" : "pret");
const stepsOf = (c: WfCard): Step[] => c.steps.map((label, i) => ({ label, state: c.at === undefined ? "todo" : i < c.at ? "done" : i === c.at ? "current" : "todo" }));

export function Workflows() {
  const [filter, setFilter] = useState("tous");
  const [instances, setInstances] = useState<Instance[]>([]);
  useEffect(() => {
    fetch("/ide/instances").then((r) => r.json()).then((r) => setInstances(r.ok ? (r.result as Instance[]) : [])).catch(() => setInstances([]));
  }, []);
  const real: WfCard[] = instances.map((i) => ({
    kind: "instance",
    title: i.tool,
    about: `L'instance ${i.id} du gabarit ${(i.template.graph ?? "").split("/").pop()}${i.owner ? `, à ${i.owner}` : ""}.`,
    steps: [],
    where: i.version?.n ? `v${i.version.n}${i.version.imprint ? ` · ${i.version.imprint.slice(0, 6)}` : ""}` : undefined,
    file: (i.template.graph ?? "").split("/").pop(),
    badge: "en cours",
    tag: "tous",
    href: `/ide/code/${i.backend}/workflow/tool/${encodeURIComponent(i.tool)}`,
  }));
  const shows = (c: WfCard) => filter === "tous" || c.tag === filter;
  return (
    <div className="space-y-4" data-workflows>
      <div className="flex flex-wrap items-end gap-4">
        <div className="min-w-0">
          <h1 className="font-[family-name:var(--hive-font-title)] text-[28px] font-bold">Comment travaillent tes agents</h1>
          <p className="text-sm text-[var(--hive-text-2)]">Chaque carte est un workflow qui tourne en ce moment. Ouvre-le pour le voir vivre, le régler ou le modifier, sans recompiler.</p>
        </div>
        <div className="ml-auto">
          <FilterChips chips={SPEC.filters.map((f) => ({ id: f.id, label: f.label, on: filter === f.id, attr: { "data-filter": f.id } }))} onToggle={setFilter} />
        </div>
      </div>
      <div className="grid gap-3 [grid-template-columns:repeat(auto-fill,minmax(19rem,1fr))] min-[1500px]:[grid-template-columns:repeat(4,minmax(0,1fr))]">
        {real.filter(shows).map((c) => <WorkflowCard key={c.href} card={c} />)}
        {SPEC.cards.filter(shows).map((c) => (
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

function WorkflowCard({ card }: { card: WfCard }) {
  return (
    <article data-workflow-card className="flex h-full min-w-0 flex-col gap-2.5 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
      <div className="flex min-w-0 items-center gap-2 pr-16">
        <span className="truncate font-[family-name:var(--hive-font-mono)] text-[11px] uppercase tracking-[0.1em] text-[var(--hive-text-2)]">{card.kind}</span>
        {card.badge ? <Badge state={badgeOf(card.badge)}>{card.badge}</Badge> : null}
      </div>
      <h2 className="font-[family-name:var(--hive-font-title)] text-[19px] font-semibold leading-tight">{card.title}</h2>
      <p className="text-[13px] text-[var(--hive-lavender)]">{card.about}</p>
      {card.steps.length ? <StepStrip steps={stepsOf(card)} /> : null}
      <div className="space-y-0.5 text-xs text-[var(--hive-text-2)]">
        {card.where ? <div>{card.where}</div> : null}
        {card.runs ? <div>{card.runs}</div> : null}
      </div>
      <div className="mt-auto flex flex-wrap items-center gap-2 pt-1">
        {card.href ? (
          <a href={card.href} className="rounded-[7px] bg-[var(--hive-action)] px-3.5 py-1.5 text-[13px] font-semibold text-[var(--hive-page)]">Ouvrir le graphe</a>
        ) : (
          <span className="rounded-[7px] bg-[var(--hive-action)] px-3.5 py-1.5 text-[13px] font-semibold text-[var(--hive-page)] opacity-70" aria-disabled="true" title="Le graphe de ce spécimen n'est pas encore dans le site.">Ouvrir le graphe</span>
        )}
        {card.file ? <span className="rounded-[6px] border border-[var(--hive-border)] px-2 py-1 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">{card.file}</span> : null}
      </div>
    </article>
  );
}
