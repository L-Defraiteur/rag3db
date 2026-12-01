import { useEffect, useState } from "react";
import type { HostState } from "@/lib/host";
import { applyTheme, storedTheme, themesLivres } from "@/lib/theme";
import { Badge, Card, Field, Panel, SectionHeader, Specimen, StepStrip, ThreadMessage } from "@/components/hive";
import { CapAction } from "@/views/Agents";
import specimens from "@/lib/specimens.json";
import threadTable from "../../../../templates/teammate/thread.json";

// **The tabs' pages** (29–30 November 2026, Lucie: the mock-up in place, specimens where the data is missing): Mémoire
// (what the hive knows), Paramètres (what exists, and the rest as specimens), Depuis ta dernière visite (the mock-up
// « Le matin », renamed on 30 November 2026: the recap is relative to who reads, not to the hour). Each place shows its real data first; its specimen (`specimens.json`) otherwise, tagged.
type Spec = {
  memory: { fiches: { title: string; source?: string; project: string; at: string }[]; night: { how: string; text: string }[] };
  since: { when: string; lead: string; cost: string;
    journal: { at: string; kind: string; project: string; text: string }[];
    report: { author: string; model: string; written: string; title: string; sections: { title: string; items: string[] }[]; sources: string[] }; ask: { title: string; why: string }; teams: { name: string; color: string; text: string; items: string[]; link: string }[] };
  settings: {
    teams: { name: string; agents: string; model: string; capacity?: number }[];
    projects: { name: string; repos: string[] }[];
    rendezvous: {
      cadences: { what: string; when: string; form: string; public: string; channel: string; time?: string; on?: boolean; shipped?: boolean;
        last?: { at: string; opened: string[]; moved: { ref: string; from: string; to: string; why: string }[]; agent_moves: { ref: string; to: string; why: string }[]; urgent?: string } }[];
      deadlines: { what: string; due: string; project: string; steps: { label: string; due: string; state: "done" | "current" | "todo" }[]; risk: string; channel: string }[];
    };
  };
};
const SPEC = specimens as unknown as Spec;

function Title({ eyebrow, title, lead, right }: { eyebrow?: string; title: string; lead?: string; right?: React.ReactNode }) {
  return (
    <div className="flex flex-wrap items-end gap-4">
      <div className="min-w-0">
        {eyebrow ? <div className="font-[family-name:var(--hive-font-mono)] text-xs uppercase tracking-[0.16em] text-[var(--hive-lavender)]">{eyebrow}</div> : null}
        <h1 className="font-[family-name:var(--hive-font-title)] text-[30px] font-bold leading-tight">{title}</h1>
        {lead ? <p className="text-sm text-[var(--hive-text-2)]">{lead}</p> : null}
      </div>
      {right ? <div className="ml-auto">{right}</div> : null}
    </div>
  );
}

/// **Mémoire**: the cards the archivist wrote, the night's filing, and the archivist's graph.
export function Memory({ state }: { state: HostState }) {
  const memory = state.backends.find((b) => b.kind === "memory" && !b.tache);
  const howState = (h: string) => (/non/.test(h) ? "attend" : "pret");
  return (
    <div className="space-y-5" data-page="memoire">
      <Title eyebrow="Mémoire" title="Ce que la ruche sait" lead="L'archiviste range chaque conversation en fiches : sujets, fiches candidates, décision, écriture, liens aux sources." right={
        memory ? <a href={`/ide/code/${memory.id}/workflow/tool/archive_slice`} className="rounded-[8px] bg-[var(--hive-action)] px-3.5 py-2 text-sm font-semibold text-[var(--hive-page)]">Ouvrir le graphe de l'archiviste</a> : null
      } />
      <div className="grid gap-4 min-[1100px]:[grid-template-columns:minmax(0,1fr)_340px]">
        <Panel title="Les fiches" aside="les plus récentes">
          <Specimen id="memory-fiches">
            <div className="space-y-2">
              {SPEC.memory.fiches.map((f) => (
                <Card key={f.title}>
                  <div className="flex min-w-0 items-center gap-2 font-[family-name:var(--hive-font-mono)] text-[11px] uppercase tracking-[0.08em] text-[var(--hive-text-2)]">fiche · {f.project} · {f.at}</div>
                  <div className="mt-1 text-sm font-semibold">{f.title}</div>
                  {f.source ? <div className="mt-1 font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-lavender)]">{f.source}</div> : null}
                </Card>
              ))}
            </div>
          </Specimen>
        </Panel>
        <Panel title="Rangé cette nuit" tone="action">
          <Specimen id="memory-night">
            <ul className="space-y-1.5 text-sm">
              {SPEC.memory.night.map((n) => (
                <li key={n.text} className="flex min-w-0 items-center gap-2"><Badge state={howState(n.how)}>{n.how}</Badge><span className="min-w-0">{n.text}</span></li>
              ))}
            </ul>
          </Specimen>
        </Panel>
      </div>
    </div>
  );
}

/// **Paramètres**: the theme and the month's spending (real), the projects and teams (specimens).
export function Settings({ state }: { state: HostState }) {
  const [themes, setThemes] = useState<string[]>([]);
  const [theme, setTheme] = useState(storedTheme());
  useEffect(() => { themesLivres().then(setThemes).catch(() => setThemes([])); }, []);
  return (
    <div className="space-y-5" data-page="parametres">
      <Title eyebrow="Paramètres" title="Régler la ruche" lead="Le thème, les dépenses, les projets et leurs dépôts, les équipes et leurs modèles." />
      <div className="grid gap-4 [grid-template-columns:repeat(auto-fill,minmax(22rem,1fr))]">
        <Panel title="Apparence">
          <Field label="Thème">
            <select value={theme} onChange={(e) => { setTheme(e.target.value); applyTheme(e.target.value); }} className="rounded-[7px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-2 py-1 text-sm">
              {["system", "light", "dark", ...themes].map((t) => <option key={t} value={t}>{t === "system" ? "le système" : t === "light" ? "clair" : t === "dark" ? "sombre" : t}</option>)}
            </select>
          </Field>
        </Panel>
        <Panel title="Les dépenses">
          <p className="text-sm">{state.spending?.line ?? "le registre des dépenses ne dit rien ce mois-ci"}</p>
          {state.spending?.alert ? <p className="text-sm text-[var(--hive-wait)]">{state.spending.alert.text}</p> : null}
          <CapAction />
        </Panel>
        <Panel title="Les projets" aside="projects.json">
          <Specimen id="settings-projects">
            <ul className="space-y-1.5 text-sm">
              {SPEC.settings.projects.map((p) => <li key={p.name}><span className="font-semibold">{p.name}</span> <span className="text-[var(--hive-text-2)]">· {p.repos.join(", ")}</span></li>)}
            </ul>
          </Specimen>
        </Panel>
        <Panel title="Rendez-vous" aside="rendezvous.json, par projet" className="[grid-column:1/-1]">
          <Specimen id="settings-rendezvous">
            <div className="grid gap-4 min-[1100px]:grid-cols-2">
              <div className="space-y-2">
                <SectionHeader>Les cadences</SectionHeader>
                <Cadences />
              </div>
              <div className="space-y-2">
                <SectionHeader>Les échéances</SectionHeader>
                {SPEC.settings.rendezvous.deadlines.map((d) => (
                  <Card key={d.what}>
                    <div className="flex min-w-0 flex-wrap items-baseline gap-x-2"><span className="font-semibold">{d.what}</span><span className="text-sm text-[var(--hive-lavender)]">pour {d.due}</span><span className="text-xs text-[var(--hive-text-2)]">· {d.project}</span></div>
                    <div className="mt-2"><StepStrip steps={d.steps.map((s) => ({ label: `${s.label} · ${s.due}`, state: s.state }))} /></div>
                    <div className="mt-2 flex min-w-0 items-center gap-2 text-xs"><Badge state="attend">menacée</Badge><span className="min-w-0 text-[var(--hive-text-2)]">{d.risk}</span></div>
                    <div className="mt-1 text-xs text-[var(--hive-text-2)]">par {d.channel}</div>
                  </Card>
                ))}
              </div>
            </div>
          </Specimen>
        </Panel>
        <Panel title="Les équipes" aside="leurs agents et leur modèle">
          <Specimen id="settings-teams">
            <ul className="space-y-1.5 text-sm">
              {SPEC.settings.teams.map((t) => <TeamRow key={t.name} team={t} />)}
            </ul>
          </Specimen>
        </Panel>
      </div>
    </div>
  );
}

/// **Depuis ta dernière visite** (the mock-up « Le matin », renamed by Lucie on 30 November 2026): what the agents did
/// since the person looked — a night, a week-end or two hours —, relative to who reads, not to the hour.
/// **Since your last visit, for real** (D5 and D6 on the IDE's side, 1 December 2026): the host's journal
/// (`GET /ide/journal`, archi's D5) — its dated lines, each linked to its message in the task's thread —, the cost since
/// then, « Marquer comme vu » (`POST /ide/journal/visite`), and « Générer un rapport » (`POST /ide/rapport`, D6): a
/// meeting's report written by the host's reporter, its four sections and its sources. The person is the thread
/// table's (`names.person`); `?instant=` reads from an instant instead of the last visit.
type JournalLine = { at: number; kind: string; project?: string; text: string; link?: { backend: string; task: string; line: string } | null };
type Journal = { since?: number; until?: number; last_visit?: { person: string; at: number } | null; cost?: { amount?: number; currency?: string }; lines: JournalLine[]; asks?: unknown[] };
type Report = { author?: string; model?: string; title?: string; sections: { title: string; items: string[] }[]; sources?: { text: string; at?: number; kind?: string; project?: string; link?: JournalLine["link"] }[] };

const person = () => String((threadTable as { names?: { person?: string } }).names?.person ?? "toi").toLowerCase();
const lineHref = (l: JournalLine["link"]) => (l ? `/ide/code/${l.backend}/taches/${encodeURIComponent(l.task)}#msg-${l.line}` : null);
const when = (ms?: number) => (ms ? new Date(ms).toLocaleString([], { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) : "");

export function Since() {
  const [journal, setJournal] = useState<Journal | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<Report | null>(null);
  const [reportError, setReportError] = useState<string | null>(null);
  const [writing, setWriting] = useState(false);
  const instant = new URLSearchParams(location.search).get("instant");
  const load = () => {
    const q = new URLSearchParams({ person: person() });
    if (instant) q.set("instant", instant);
    return fetch(`/ide/journal?${q}`)
      .then((r) => r.json())
      .then((r) => (r.ok ? (setJournal(r.result as Journal), setError(null)) : setError(r.error ?? "le journal ne se lit pas")))
      .catch((e: Error) => setError(e.message));
  };
  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const markSeen = async () => {
    const r = await (await fetch("/ide/journal/visite", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ person: person() }) })).json();
    if (!r.ok) return setError(r.error ?? "la visite n'est pas notée");
    if (instant) history.replaceState(history.state, "", location.pathname);
    const q = new URLSearchParams({ person: person() });
    const j = await (await fetch(`/ide/journal?${q}`)).json();
    if (j.ok) setJournal(j.result as Journal);
  };
  const generate = async () => {
    setWriting(true);
    setReportError(null);
    try {
      const body: Record<string, unknown> = { person: person() };
      if (instant) body.instant = Number(instant);
      const r = await (await fetch("/ide/rapport", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) })).json();
      if (!r.ok) throw new Error(r.error ?? "le rapport n'a pas été écrit");
      setReport(r.result as Report);
    } catch (e) {
      setReportError((e as Error).message);
    } finally {
      setWriting(false);
    }
  };
  const kindState = (k: string) => (k === "accord" ? "attend" : k === "tâche" ? "pret" : k === "dépense" ? "propose" : k === "pas" ? "en-cours" : "a-prendre");
  const lines = journal?.lines ?? [];
  const cost = journal?.cost;
  return (
    <div className="mx-auto max-w-[1300px] space-y-6 px-2 pt-2" data-page="depuis">
      <Title eyebrow={journal ? `depuis ${when(journal.since)}` : undefined} title="Depuis ta dernière visite" lead="Ce qui a changé depuis que tu as regardé, ligne par ligne." right={
        <div className="flex items-end gap-5">
          <div className="text-right">
            <div className="text-xs text-[var(--hive-text-2)]">Coût depuis ta visite</div>
            <div className="font-[family-name:var(--hive-font-title)] text-xl font-bold" data-cost>{cost?.amount != null ? `${cost.amount.toFixed(2)} ${cost.currency ?? ""}` : "—"}</div>
          </div>
          <button type="button" data-mark-seen onClick={() => void markSeen()} className="rounded-[8px] border border-[var(--hive-border)] px-3.5 py-2 text-sm">Marquer comme vu</button>
          <button type="button" data-generate-report disabled={writing} onClick={() => void generate()} className="rounded-[8px] bg-[var(--hive-action)] px-3.5 py-2 text-sm font-semibold text-[var(--hive-page)] disabled:opacity-60">{writing ? "Le rapporteur écrit…" : "Générer un rapport"}</button>
        </div>
      } />
      {error ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{error}</p> : null}
      {/* The raw: what changed, dated lines one goes through — no prose (Lucie, 30 November 2026). */}
      <Panel title="Le journal" aside={journal ? `${lines.length} ligne${lines.length > 1 ? "s" : ""}` : "…"}>
        {journal && !lines.length ? <p data-journal-empty className="text-sm text-[var(--hive-text-2)]">Rien depuis ta dernière visite.</p> : null}
        <ul className="divide-y divide-[var(--hive-border)]" data-journal>
          {lines.map((l, i) => {
            const href = lineHref(l.link);
            return (
              <li key={i} data-line={l.kind} className="flex min-w-0 flex-wrap items-baseline gap-x-3 gap-y-1 py-2 text-sm">
                <span className="w-32 shrink-0 font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]">{when(l.at)}</span>
                <Badge state={kindState(l.kind)}>{l.kind}</Badge>
                {href ? <a href={href} className="min-w-0 flex-1 hover:text-[var(--hive-lavender)]">{l.text}</a> : <span className="min-w-0 flex-1">{l.text}</span>}
                <span className="text-xs text-[var(--hive-text-2)]">{l.project}</span>
              </li>
            );
          })}
        </ul>
      </Panel>
      {reportError ? <p data-report-error role="alert" className="text-sm text-[var(--hive-wait)]">Le rapport n'a pas été écrit : {reportError}</p> : null}
      {/* « Générer un rapport »: the host's reporter writes a meeting's report of the journal, with its sources. */}
      {report ? (
        <article data-report data-real className="space-y-5 rounded-[var(--hive-radius)] border border-[var(--hive-action)] bg-[var(--hive-panel)] p-6">
          <div className="flex flex-wrap items-baseline gap-3">
            <h2 className="font-[family-name:var(--hive-font-title)] text-2xl font-bold">{report.title ?? "Le rapport"}</h2>
            <span className="ml-auto text-xs text-[var(--hive-text-2)]">écrit par <span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-lavender)]">{report.author ?? "le rapporteur"}</span>{report.model ? ` · ${report.model}` : ""}</span>
          </div>
          <div className="grid gap-5 min-[1000px]:grid-cols-2">
            {report.sections.map((s) => (
              <section key={s.title} className="space-y-2">
                <SectionHeader>{s.title}</SectionHeader>
                {s.items.length ? <ul className="list-disc space-y-1 pl-5 text-[15px] leading-relaxed">{s.items.map((it, k) => <li key={k}>{it}</li>)}</ul> : <p className="text-sm text-[var(--hive-text-2)]">rien à dire ici</p>}
              </section>
            ))}
          </div>
          {report.sources?.length ? (
            <div className="space-y-1 border-t border-[var(--hive-border)] pt-3 text-xs text-[var(--hive-text-2)]">
              <div>Sources :</div>
              <ul className="space-y-0.5">{report.sources.map((s, k) => {
                const href = lineHref(s.link);
                return <li key={k}>{when(s.at)} · {href ? <a href={href} className="hover:text-[var(--hive-lavender)]">{s.text}</a> : s.text}</li>;
              })}</ul>
            </div>
          ) : null}
        </article>
      ) : null}
    </div>
  );
}

/// **The cadences, adjustable** (Lucie, 30 November 2026): shipped events — the morning point, the Friday review, the
/// release notes — that one turns on or off, whose time, public and channel change, and « + Ajouter un rendez-vous ».
/// A specimen: the changes stay in the page until `rendezvous.json` is written.
function Cadences() {
  type C = Spec["settings"]["rendezvous"]["cadences"][number];
  const [rows, setRows] = useState<C[]>(SPEC.settings.rendezvous.cadences);
  const set = (i: number, patch: Partial<C>) => setRows(rows.map((r, k) => (k === i ? { ...r, ...patch } : r)));
  const field = "rounded-[7px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-2 py-1 text-xs";
  return (
    <div className="space-y-2" data-cadences>
      {rows.map((c, i) => (
        <Card key={i} className={c.on === false ? "opacity-60" : ""}>
          <div className="flex min-w-0 flex-wrap items-center gap-2">
            <label className="flex items-center gap-2"><input type="checkbox" checked={c.on !== false} onChange={(e) => set(i, { on: e.target.checked })} className="accent-[var(--hive-action)]" /></label>
            <input value={c.what} onChange={(e) => set(i, { what: e.target.value })} placeholder="Le nom du rendez-vous" className="min-w-0 flex-1 bg-transparent font-semibold focus:outline-none" />
            {c.shipped ? <Badge state="a-prendre">livré</Badge> : <Badge state="propose">neuf</Badge>}
          </div>
          <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-[var(--hive-text-2)]">
            <input value={c.when} onChange={(e) => set(i, { when: e.target.value })} className={`${field} min-w-0 w-52`} />
            {c.time !== undefined ? <input type="time" value={c.time} onChange={(e) => set(i, { time: e.target.value })} className={field} /> : null}
            <span>pour</span>
            <select value={c.public} onChange={(e) => set(i, { public: e.target.value })} className={field}>{["toi", "l'équipe", "les clients", c.public].filter((v, k, a) => a.indexOf(v) === k).map((v) => <option key={v}>{v}</option>)}</select>
            <span>par</span>
            <select value={c.channel} onChange={(e) => set(i, { channel: e.target.value })} className={field}>{["l'IDE", "un mail", "le salon #tisserande", c.channel].filter((v, k, a) => a.indexOf(v) === k).map((v) => <option key={v}>{v}</option>)}</select>
          </div>
          {c.last ? (
            <details className="mt-2 text-xs" data-replan-last>
              <summary className="cursor-pointer text-[var(--hive-lavender)]">son dernier plan · {c.last.at}</summary>
              <div className="mt-2 space-y-2">
                <div><span className="text-[var(--hive-text-2)]">Ouverts depuis le backlog :</span><ul className="list-disc pl-5">{c.last.opened.map((o) => <li key={o}>{o}</li>)}</ul></div>
                <div><span className="text-[var(--hive-text-2)]">Les rangs qui ont bougé :</span><ul className="list-disc pl-5">{c.last.moved.map((m) => <li key={m.ref}><span className="font-[family-name:var(--hive-font-mono)]">{m.ref}</span> {m.from} → {m.to} : {m.why}</li>)}</ul></div>
                <div><span className="text-[var(--hive-text-2)]">Ce que l'agent a déplacé :</span><ul className="list-disc pl-5">{c.last.agent_moves.map((m) => <li key={m.ref}><span className="font-[family-name:var(--hive-font-mono)]">{m.ref}</span> vers {m.to} : {m.why}</li>)}</ul></div>
                {c.last.urgent ? <div className="flex items-center gap-2"><Badge state="urgent">urgent</Badge><span>{c.last.urgent}</span></div> : null}
              </div>
            </details>
          ) : null}
        </Card>
      ))}
      <button type="button" data-add-rendezvous onClick={() => setRows([...rows, { what: "", when: "chaque lundi", form: "récapitulatif", public: "toi", channel: "l'IDE", time: "09:00", on: true }])}
        className="w-full rounded-[10px] border border-dashed border-[var(--hive-border)] px-3 py-2 text-left text-sm text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">+ Ajouter un rendez-vous</button>
    </div>
  );
}

/// A team with its capacity: how many tickets it holds open at once, adjustable (the Monday replanning respects it).
function TeamRow({ team }: { team: Spec["settings"]["teams"][number] }) {
  const [capacity, setCapacity] = useState(team.capacity ?? 2);
  return (
    <li className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
      <span className="font-semibold">{team.name}</span>
      <span className="min-w-0 text-[var(--hive-text-2)]">· {team.agents} · {team.model}</span>
      <label className="ml-auto flex items-center gap-1.5 text-xs text-[var(--hive-text-2)]">capacité
        <input type="number" min={1} max={20} value={capacity} onChange={(e) => setCapacity(Number(e.target.value))} data-capacity={team.name}
          className="w-14 rounded-[7px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-1.5 py-0.5 text-[var(--hive-text)]" /> tickets ouverts
      </label>
    </li>
  );
}
