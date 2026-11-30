import { useEffect, useState } from "react";
import type { HostState } from "@/lib/host";
import { applyTheme, storedTheme, themesLivres } from "@/lib/theme";
import { Badge, Card, Field, Panel, SectionHeader, Specimen, StepStrip, ThreadMessage } from "@/components/hive";
import { CapAction } from "@/views/Agents";
import specimens from "@/lib/specimens.json";

// **The tabs' pages** (29–30 November 2026, Lucie: the mock-up in place, specimens where the data is missing): Mémoire
// (what the hive knows), Paramètres (what exists, and the rest as specimens), Depuis ta dernière visite (the mock-up
// « Le matin », renamed on 30 November 2026: the recap is relative to who reads, not to the hour). Each place shows its real data first; its specimen (`specimens.json`) otherwise, tagged.
type Spec = {
  memory: { fiches: { title: string; source?: string; project: string; at: string }[]; night: { how: string; text: string }[] };
  since: { when: string; lead: string; cost: string; ask: { title: string; why: string }; teams: { name: string; color: string; text: string; items: string[]; link: string }[] };
  settings: {
    teams: { name: string; agents: string; model: string }[];
    projects: { name: string; repos: string[] }[];
    rendezvous: {
      cadences: { what: string; when: string; form: string; public: string; channel: string }[];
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
            <div className="space-y-2 pr-20">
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
            <ul className="space-y-1.5 pr-16 text-sm">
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
            <ul className="space-y-1.5 pr-20 text-sm">
              {SPEC.settings.projects.map((p) => <li key={p.name}><span className="font-semibold">{p.name}</span> <span className="text-[var(--hive-text-2)]">· {p.repos.join(", ")}</span></li>)}
            </ul>
          </Specimen>
        </Panel>
        <Panel title="Rendez-vous" aside="rendezvous.json, par projet" className="[grid-column:1/-1]">
          <Specimen id="settings-rendezvous">
            <div className="grid gap-4 pr-20 min-[1100px]:grid-cols-2">
              <div className="space-y-2">
                <SectionHeader>Les cadences</SectionHeader>
                {SPEC.settings.rendezvous.cadences.map((c) => (
                  <Card key={c.what}>
                    <div className="flex min-w-0 flex-wrap items-baseline gap-x-2"><span className="font-semibold">{c.what}</span><span className="text-sm text-[var(--hive-lavender)]">{c.when}</span></div>
                    <div className="text-xs text-[var(--hive-text-2)]">{c.form} · pour {c.public} · par {c.channel}</div>
                  </Card>
                ))}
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
            <ul className="space-y-1.5 pr-20 text-sm">
              {SPEC.settings.teams.map((t) => <li key={t.name}><span className="font-semibold">{t.name}</span> <span className="text-[var(--hive-text-2)]">· {t.agents} · {t.model}</span></li>)}
            </ul>
          </Specimen>
        </Panel>
      </div>
    </div>
  );
}

/// **Depuis ta dernière visite** (the mock-up « Le matin », renamed by Lucie on 30 November 2026): what the agents did
/// since the person looked — a night, a week-end or two hours —, relative to who reads, not to the hour.
export function Since() {
  const m = SPEC.since;
  return (
    <Specimen id="since">
      <div className="mx-auto max-w-[1300px] space-y-7 px-2 pt-2" data-page="depuis">
        <Title eyebrow={m.when} title="Depuis ta dernière visite" lead={m.lead} right={
          <div className="text-right"><div className="text-xs text-[var(--hive-text-2)]">Coût depuis ta visite</div><div className="font-[family-name:var(--hive-font-title)] text-[28px] font-bold">{m.cost}</div></div>
        } />
        <Panel title="Attend ton oui" tone="wait">
          <div className="space-y-2 rounded-[10px] bg-[var(--hive-card)] p-3.5">
            <div className="font-semibold">{m.ask.title}</div>
            <div className="text-sm text-[var(--hive-text-2)]">{m.ask.why}</div>
            <div className="flex gap-2"><span className="rounded-[7px] border border-[var(--hive-border)] px-3 py-1 text-sm">Non</span><span className="rounded-[7px] bg-[var(--hive-ready)] px-3 py-1 text-sm font-semibold text-[var(--hive-page)]">Oui</span></div>
          </div>
        </Panel>
        <div className="grid gap-4 min-[1000px]:grid-cols-3">
          {m.teams.map((t) => (
            <article key={t.name} className="space-y-3 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-[18px]" style={{ "--hive-column": t.color } as React.CSSProperties}>
              <h2 className="font-[family-name:var(--hive-font-title)] text-lg font-bold text-[var(--hive-column)]">{t.name}</h2>
              <p className="text-sm">{t.text}</p>
              <ul className="space-y-1 text-[13px] text-[var(--hive-text-2)]">{t.items.map((i) => <li key={i}>{i}</li>)}</ul>
              <span className="text-sm text-[var(--hive-lavender)]">{t.link}</span>
            </article>
          ))}
        </div>
        <Panel title="Ce que l'équipe a appris depuis">
          <div className="space-y-1.5">{SPEC.memory.fiches.slice(0, 3).map((f) => <ThreadMessage key={f.title} time="fiche">{f.title}</ThreadMessage>)}</div>
        </Panel>
        <SectionHeader>Le fil complet, par heure : bientôt</SectionHeader>
      </div>
    </Specimen>
  );
}
