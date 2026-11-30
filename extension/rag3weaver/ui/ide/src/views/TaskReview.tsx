import { NoticeCard } from "@/components/NoticeCard";
import { useEffect, useRef, useState } from "react";
import { Check, X, Bot } from "lucide-react";
import { Button } from "@/components/ui/button";
import { ligneDeBoite } from "@/lib/boite";
import { TaskThread } from "@/views/TaskThread";
import { lineDiff } from "@/lib/diff";
import { GraphDiffSection, type GraphDiff } from "@/lib/graph";
import { displayName, onFlux, type FluxEvent, type HostState } from "@/lib/host";

// **La relecture d'une tâche** (page 08, vue 5) : la branche et son départ, les
// témoins de la branche, fusionner ou rejeter, les graphes changés (en texte :
// nœuds ajoutés / changés / retirés, arêtes — le dessin vient avec la vue 7), la
// différence ligne à ligne de chaque fichier, et l'équipier de la tâche (ses
// plans, sa boîte, de quoi lui écrire). Repères gardés : `#temoins`, `#fusionner`,
// `#rejeter`, `#pourquoi`, `#message`, `#tache-note`, `section.fichier-de-tache
// [data-genre][data-path] .diff .plus|.moins`, `section.graphe-propose[data-cible]`
// (ses nœuds en `li.ajoute|change|retire[data-nom]`).
type File = { genre: string; path: string; avant: string | null; apres: string | null };
type Review = { tache: { nom: string; id: string; branche: string; depart: string }; fichiers: File[]; graphes: GraphDiff[]; temoins: { chargement: boolean; refus?: string }; base_a_bouge: boolean };
type Plan = { number: number; request: string; proposal: string; state: string; reason?: string; items: { id: string; text: string; status: string; alone: boolean; question?: string; reason?: string }[]; steps?: string[] };
type Teammate = { backend?: string | null; mailbox: Record<string, unknown>[]; plans: { plans: Plan[] }; closed: Plan[]; running: boolean; waiting?: Record<string, unknown> | null };

const STATUS: Record<string, string> = { todo: "à faire", doing: "en cours", done: "fait", blocked: "bloqué", dropped: "abandonné" };

function Diff({ before, after }: { before: string; after: string }) {
  const d = lineDiff(before, after);
  if (typeof d === "string") return <div className="diff font-mono text-xs"><div>{d}</div></div>;
  return (
    <div className="diff font-mono text-xs leading-5 overflow-x-auto">
      {d.map((l, k) => (
        <div key={k} className={`${l.kind} ${l.kind === "plus" ? "bg-green-500/15" : "bg-red-500/15"} whitespace-pre px-2`}>
          {l.text}
        </div>
      ))}
    </div>
  );
}

function PlanCard({ p, label }: { p: Plan; label: string }) {
  return (
    <div className="plan rounded-lg border px-3 py-2 text-sm" data-number={p.number} data-state={p.state}>
      <h3 className="font-semibold">Plan n° {p.number} — {label}{p.reason ? ` (${p.reason})` : ""}</h3>
      <p><b>Demande :</b> {p.request}</p>
      <p><b>Proposition :</b> {p.proposal}</p>
      <ul className="list-disc pl-5">
        {p.items.map((i) => (
          <li key={i.id} data-status={i.status}>
            <code>{i.id}</code> {i.text} — {STATUS[i.status] ?? i.status}{i.alone ? "" : " · à valider"}
            {i.question ? <span className="note text-muted-foreground"> — question : {i.question}</span> : null}
            {i.reason ? <span className="note text-muted-foreground"> — {i.reason}</span> : null}
          </li>
        ))}
      </ul>
      {p.steps?.length ? <p className="note text-xs text-muted-foreground">{p.steps.length} pas</p> : null}
    </div>
  );
}

/// **Who wrote a line** (page 07 of rag3weaver-archi: `by: {kind: human | agent | host, client}`, from who calls).
function byLabel(by: unknown): string | null {
  if (!by || typeof by !== "object") return null;
  const b = by as { kind?: string; client?: string };
  const kind = b.kind === "human" ? "humain" : b.kind === "agent" ? "agent" : b.kind === "host" ? "hôte" : b.kind;
  if (!kind) return null;
  return b.client ? `${kind} (${b.client})` : kind;
}

type Line = Record<string, unknown>;
type Card = { id: string; opening: Line; states: Line[]; closing: Line | null };

/// The cards of a mailbox: an `approval` line opens one; its `approval_state` lines are its stages; its first `answer`
/// closes it (page 07 of rag3weaver-archi: one card, never hidden, one closing that says who decided).
function cardsOf(mailbox: Line[]): Card[] {
  return mailbox
    .filter((l) => l.kind === "approval" && l.id)
    .map((opening) => {
      const id = String(opening.id);
      return {
        id,
        opening,
        states: mailbox.filter((l) => l.kind === "approval_state" && l.reply_to === id),
        closing: mailbox.find((l) => l.kind === "answer" && l.reply_to === id) ?? null,
      };
    });
}

/// Who closed a card, said: the user, a recalled authorization (quoted), the agent's appeal, or the verifier (its
/// reasons and its alternative).
function decision(closing: Line): string {
  const verdict = closing.approved === true ? "accordé" : "refusé";
  const from = String(closing.from ?? "");
  if (from === "recall") {
    const a = (closing.authorization ?? {}) as { quote?: string; at?: number };
    const when = a.at ? ` du ${new Date(Number(a.at)).toLocaleString("fr-FR", { dateStyle: "short", timeStyle: "short" })}` : "";
    return `${verdict} par ton autorisation${when} : « ${a.quote ?? ""} »`;
  }
  if (from === "appeal") return `${verdict} sur l'appel de l'agent`;
  if (from === "verifier") {
    const reasons = closing.reasons ? ` : ${Array.isArray(closing.reasons) ? closing.reasons.join(" ; ") : String(closing.reasons)}` : "";
    const alt = closing.alternative as { text?: string } | undefined;
    return `${verdict} par le vérificateur${closing.model ? ` (${String(closing.model)})` : ""}${reasons}${alt?.text ? ` — alternative : ${alt.text}` : ""}`;
  }
  return `${verdict} par ${from === "user" || from === "ide" ? "toi" : from}`;
}

const STAGES: Record<string, string> = { opened: "ouverte", recall: "rappel d'une autorisation", appeal: "appel de l'agent", waiting_survivor: "attente du survivant", survivor: "le survivant tranche" };

const MODES: Record<string, string> = { read: "lecture", write: "écriture", read_write: "lecture et écriture" };

/** The root a card opens, in plain words (c7, 22 November 2026): the root, its mode, and the warning of a wide root in
 * sight, or the reason of a protected one. */
function RootOfCard({ root, args }: { root: string; args: Record<string, unknown> }) {
  const mode = typeof args.mode === "string" ? MODES[args.mode] ?? args.mode : null;
  return (
    <div className="card-root-details grid gap-1">
      <p>
        Racine : <code className="card-root font-mono">{root}</code>
        {mode ? <span className="card-mode text-muted-foreground"> · en {mode}</span> : null}
      </p>
      {typeof args.warning === "string" && args.warning ? (
        <p role="alert" className="card-warning rounded-md border border-amber-500/60 bg-amber-500/10 px-2.5 py-1.5 font-medium">
          ⚠ {args.warning}
        </p>
      ) : null}
      {typeof args.reason === "string" && args.reason ? <p className="card-reason text-muted-foreground">Pourquoi : {args.reason}</p> : null}
    </div>
  );
}

/** **Why a card stops, in words** (the audit of 22 November 2026, point 8: « run_command · protected, once » on screen):
 * the class and the scope of the host's card, said as the terminal says them; an unknown class is not shown as a code. */
const CLASS_WORDS: Record<string, string> = {
  protected: "dans un dossier protégé",
  open_root: "hors de ses dossiers",
  destroy_local: "supprime un fichier qui n'est sur aucun distant",
  outbound: "envoie hors de la machine ou installe des paquets",
  database: "touche une base",
  system: "touche le système",
};
const SCOPE_WORDS: Record<string, string> = { once: "pour cette fois", task: "pour cette tâche" };
function whyWords(klass: unknown, scope: unknown): string | null {
  const parts = [CLASS_WORDS[String(klass ?? "")], SCOPE_WORDS[String(scope ?? "")]].filter(Boolean);
  return parts.length ? `${parts.join(", ")}.` : null;
}
function toolWords(tool: string): string {
  return ({ run_command: "lancer une commande", edit_file: "modifier un fichier", write_file: "écrire un fichier" } as Record<string, string>)[tool] ?? "une action";
}

function ApprovalCards({ mailbox, waitingId, onAnswer }: { mailbox: Line[]; waitingId: string | null; onAnswer: (line: Line, approved: boolean) => void }) {
  const cards = cardsOf(mailbox);
  if (!cards.length) return null;
  return (
    <div className="approval-cards grid gap-2">
      {cards.map((c) => {
        const open = !c.closing;
        const current = c.states[c.states.length - 1];
        const until = current?.until ? Number(current.until) : null;
        const left = until ? Math.max(0, Math.round((until - Date.now()) / 60000)) : null;
        const args0 = (c.opening.args ?? {}) as Record<string, unknown>;
        const command = c.opening.command ? String(c.opening.command) : typeof args0.command === "string" && args0.command ? args0.command : null;
        const args = (c.opening.args ?? {}) as Record<string, unknown>;
        const root = typeof args.root === "string" ? args.root : null;
        return (
          <div
            key={c.id}
            id={open && c.id === waitingId ? "attente-equipier" : undefined}
            role="status"
            data-kind="approval"
            data-card={c.id}
            data-state={open ? "open" : "closed"}
            className={`approval-card rounded-lg border px-3.5 py-2.5 text-sm grid gap-2 ${open ? "border-primary/60" : "border-border opacity-80"}`}
          >
            <p className="card-headline font-medium">
              {command ? (
                <>
                  {open ? "L'agent veut lancer " : "L'agent voulait lancer "}
                  <code className="font-mono">{command}</code>
                </>
              ) : (
                <>{open ? "L'agent attend ton accord" : "Accord"} : {toolWords(String(c.opening.tool ?? ""))}</>
              )}
            </p>
            {whyWords(c.opening.class, c.opening.scope) ? <p className="card-why text-muted-foreground">{whyWords(c.opening.class, c.opening.scope)}</p> : null}
            {root ? <RootOfCard root={root} args={args} /> : null}
            <ol className="timeline flex flex-wrap gap-x-3 text-xs text-muted-foreground">
              <li data-stage="opened">{STAGES.opened}</li>
              {c.states.map((s, k) => (
                <li key={k} data-stage={String(s.stage)}>→ {STAGES[String(s.stage)] ?? String(s.stage)}</li>
              ))}
            </ol>
            {open ? (
              <>
                {current ? (
                  <p className="stage text-muted-foreground">
                    {String(current.text ?? "")}
                    {left !== null ? ` (encore ${left} min)` : ""}
                  </p>
                ) : null}
                <div className="flex gap-2">
                  <Button size="sm" className="accept accorder" onClick={() => onAnswer(c.opening, true)}>Accorder</Button>
                  <Button size="sm" variant="outline" className="refuse refuser" onClick={() => onAnswer(c.opening, false)}>Refuser</Button>
                </div>
              </>
            ) : (
              <p className="decision">{decision(c.closing!)}</p>
            )}
          </div>
        );
      })}
    </div>
  );
}

/** **The gate a request from the IDE asks for** (c7, 22 November 2026, after `gate-level`: « arrêtons de trop mettre de
 * sécu »): `bac` by default; « Avancé » chooses another for a project (`judge`, `cards`), kept in this browser. */
export function projectGate(backend: string): "bac" | "judge" | "cards" {
  try {
    const v = localStorage.getItem(`rag3weaver.gate.${backend}`);
    return v === "judge" || v === "cards" ? v : "bac";
  } catch {
    return "bac";
  }
}

/** One call of a tool by the agent, as the stream says it (`ToolCallStarted`, then `ToolCallFinished`). */
type Call = { id: string; tool: string; what: string; ok?: boolean; ms?: number; tail?: string };

/** The argument a person reads first: the command, the path, the query, else the first text of the call. */
function callWhat(args: string): string {
  try {
    const v = JSON.parse(args) as Record<string, unknown>;
    const first = ["command", "path", "query", "pattern", "name", "url"].map((k) => v[k]).find((x) => typeof x === "string" && x !== "");
    const any = first ?? Object.values(v).find((x) => typeof x === "string" && x !== "");
    const s = typeof any === "string" ? any : "";
    return s.length > 100 ? `${s.slice(0, 100)}…` : s;
  } catch {
    return "";
  }
}

/** The last lines of what a call gave, three at most. */
function lastLines(text: string): string {
  const lines = text.replace(/\s+$/, "").split("\n");
  return lines.slice(-3).map((l) => (l.length > 160 ? `${l.slice(0, 160)}…` : l)).join("\n");
}

/** **What the agent does, as it comes** (the trial of 23 November 2026: minutes of « en train de travailler » and
 * nothing else): each call of a tool, its argument, then ✓ or ✗, its time and the last lines it gave. The twelve last. */
function Activity({ manifest }: { manifest: string }) {
  const [calls, setCalls] = useState<Call[]>([]);
  useEffect(() => {
    return onFlux((d: FluxEvent) => {
      if (d.backend !== manifest) return;
      const e = (d.evenement ?? {}) as Record<string, unknown>;
      const tool = String(e.tool ?? "");
      if (tool === "step_done" || tool === "report") return;
      if (e.kind === "ToolCallStarted") {
        const c: Call = { id: String(e.call_id ?? ""), tool, what: callWhat(String(e.arguments ?? "")) };
        setCalls((cs) => [...cs.filter((x) => x.id !== c.id), c].slice(-12));
      } else if (e.kind === "ToolCallFinished") {
        const id = String(e.call_id ?? "");
        setCalls((cs) => {
          const known = cs.some((x) => x.id === id);
          const done = (x: Call): Call => ({ ...x, ok: !!e.ok, ms: Number(e.ms ?? 0), tail: e.result_excerpt ? lastLines(String(e.result_excerpt)) : undefined });
          return known ? cs.map((x) => (x.id === id ? done(x) : x)) : [...cs, done({ id, tool, what: "" })].slice(-12);
        });
      }
    });
  }, [manifest]);
  if (!calls.length) return null;
  return (
    <section className="activite grid gap-1 text-sm">
      <h3 className="text-sm font-semibold">Ce que l'agent fait</h3>
      <ul className="grid gap-1">
        {calls.map((c) => (
          <li key={c.id} data-tool={c.tool} data-ok={c.ok === undefined ? undefined : String(c.ok)} className="rounded-md border px-2.5 py-1.5">
            <span className="font-mono text-xs">
              {c.ok === undefined ? "…" : c.ok ? "✓" : "✗"} {c.tool}
              {c.what ? <> · {c.what}</> : null}
              {c.ms !== undefined ? <span className="text-muted-foreground"> · {c.ms < 1000 ? `${c.ms} ms` : `${(c.ms / 1000).toFixed(1)} s`}</span> : null}
            </span>
            {c.tail ? <pre className="text-xs text-muted-foreground whitespace-pre-wrap mt-1">{c.tail}</pre> : null}
          </li>
        ))}
      </ul>
    </section>
  );
}

function TeammateSection({ backend, task }: { backend: string; task: string }) {
  const [t, setT] = useState<Teammate | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const kind = useRef<HTMLSelectElement>(null);
  const item = useRef<HTMLInputElement>(null);
  const text = useRef<HTMLInputElement>(null);
  const [note, setNote] = useState("");
  const load = () =>
    fetch(`/ide/teammate?${new URLSearchParams({ backend, task })}`)
      .then((r) => r.json())
      .then((r) => (r.ok ? setT(r.result) : setErr(r.error)));
  useEffect(() => {
    load();
  }, [backend, task]);
  // **The task's teammate, followed by the stream** (c7, 20 Nov. 2026: a run of the terminal seen and reachable in the
  // IDE): each line of its mailbox (`MailboxLine`, the task's manifest) reads the teammate again — its mailbox, its
  // plans, what waits for the supervisor. Nothing while idle.
  const manifeste = t?.backend ?? null;
  useEffect(() => {
    if (!manifeste) return;
    return onFlux((d: FluxEvent) => {
      const e = d.evenement ?? {};
      if (d.sujet === "mailbox" && e.kind === "MailboxLine" && d.backend === manifeste && e.task === task) load();
    });
  }, [manifeste, task]);
  // **An answer to what waits** (the terminal's o / n): `answer`, in reply to the waiting line; `approved` for an approval.
  const repondre = async (attente: Record<string, unknown>, texte: string, accord?: boolean) => {
    setNote("envoi…");
    const corps: Record<string, unknown> = { backend, task, kind: "answer", text: texte, reply_to: attente.id, from: "ide" };
    if (accord !== undefined) corps.approved = accord;
    const r = await (await fetch("/ide/teammate/mailbox", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(corps) })).json();
    setNote(r.ok ? (accord === undefined ? "répondu" : accord ? "accordé" : "refusé") : r.error);
    await load();
  };
  const send = async () => {
    setNote("envoi…");
    const r = await (await fetch("/ide/teammate/mailbox", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ backend, task, kind: kind.current?.value ?? "request", item: item.current?.value || undefined, text: text.current?.value ?? "", from: "ide", gate: (kind.current?.value ?? "request") === "request" ? projectGate(backend) : undefined }) })).json();
    if (!r.ok) {
      setNote(r.error);
      return;
    }
    setNote(r.result.started ? "envoyé ; l'équipier part" : "envoyé");
    if (text.current) text.current.value = "";
    await load();
  };
  if (err) return <section className="equipier mt-6"><h2 className="text-base font-semibold">Équipier</h2><p className="refus text-destructive text-sm">{err}</p></section>;
  if (!t) return null;
  const active = t.plans.plans.filter((p) => p.state === "active");
  const paused = t.plans.plans.filter((p) => p.state === "paused");
  return (
    <section className="equipier mt-6 grid gap-3" data-running={String(t.running)}>
      <h2 className="text-base font-semibold inline-flex items-center gap-2"><Bot className="size-4" /> Équipier{t.running ? " — en train de travailler" : ""}</h2>
      {active.length || paused.length || t.closed.length ? null : <p className="note text-sm text-muted-foreground">Pas de plan : une petite demande se fait sans.</p>}
      {active.map((p) => <PlanCard key={p.number} p={p} label="actif" />)}
      {paused.map((p) => <PlanCard key={p.number} p={p} label="en pause" />)}
      {t.closed.length ? (
        <details>
          <summary className="cursor-pointer text-sm">{t.closed.length} plan(s) clos</summary>
          <div className="grid gap-2 mt-2">{t.closed.map((p) => <PlanCard key={p.number} p={p} label={p.state === "accomplished" ? "accompli" : "obsolète"} />)}</div>
        </details>
      ) : null}
      <ApprovalCards mailbox={t.mailbox} waitingId={t.waiting?.kind === "approval" ? String(t.waiting.id) : null} onAnswer={(line, approved) => repondre(line, approved ? "oui" : "non", approved)} />
      {t.waiting && t.waiting.kind !== "approval" ? (
        <div id="attente-equipier" role="status" data-kind={String(t.waiting.kind)} className="rounded-lg border border-primary/60 px-3.5 py-2.5 text-sm grid gap-2">
          <p>
            {t.waiting.kind === "approval" ? "L'équipier attend ton accord" : "L'équipier attend ta réponse"}
            {t.waiting.command ? <> : <code className="font-mono">{String(t.waiting.command)}</code></> : null}
          </p>
          {t.waiting.text && !t.waiting.command ? <p className="text-muted-foreground">{String(t.waiting.text)}</p> : null}
          {t.waiting.kind === "approval" ? (
            <div className="flex gap-2">
              <Button size="sm" className="accorder" onClick={() => repondre(t.waiting!, "oui", true)}>Oui</Button>
              <Button size="sm" variant="outline" className="refuser" onClick={() => repondre(t.waiting!, "non", false)}>Non</Button>
            </div>
          ) : (
            <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); const champ = (e.currentTarget.elements.namedItem("reponse") as HTMLInputElement); repondre(t.waiting!, champ.value); }}>
              <input name="reponse" aria-label="réponse à l'équipier" className="flex-1 rounded-md border bg-input/30 px-2 py-1.5 text-sm" />
              <Button size="sm" type="submit">Répondre</Button>
            </form>
          )}
        </div>
      ) : null}
      {manifeste ? <Activity manifest={manifeste} /> : null}
      <h3 className="text-sm font-semibold">Boîte aux lettres</h3>
      {(() => {
        const g = [...t.mailbox].reverse().find((l) => l.kind === "gate_level" && l.from === "host");
        return g ? <p className="gate-level text-xs text-muted-foreground">{String(g.text ?? `porte : ${String(g.level ?? "")}`)}</p> : null;
      })()}
      {t.mailbox.length ? (
        <ul className="boite grid gap-1 text-sm">
          {t.mailbox.filter((l) => l.kind !== "gate_level").map((l, k) => {
            const v = ligneDeBoite(l);
            return (
              l.kind === "notice" ? (
                <li key={k} data-kind="notice" data-from={String(l.from)}>
                  <NoticeCard notice={{ from: String(l.from ?? ""), text: String(l.text ?? ""), link: (l.link as string | null | undefined) ?? null, at: l.at as number | string | undefined }} />
                </li>
              ) : (
              <li key={k} data-kind={String(l.kind)} data-from={String(l.from)} data-session={v.session ? "1" : undefined}>
                <span className="meta text-xs text-muted-foreground">
                  {new Date(Number(l.at)).toLocaleTimeString()} · {v.qui}
                  {v.vers ? ` → ${v.vers}` : ""} · {v.genre}
                  {v.session ? " · session" : ""}
                  {l.item ? ` [${String(l.item)}]` : ""}{" "}
                  {byLabel(l.by) ? <span className="by"> · {byLabel(l.by)}</span> : null}
                </span>
                {v.texte}
              </li>
              )
            );
          })}
        </ul>
      ) : (
        <p className="note text-sm text-muted-foreground">Rien encore.</p>
      )}
      <div className="actions flex flex-wrap items-center gap-2">
        <select id="equipier-kind" aria-label="genre du message" ref={kind} defaultValue="request" className="rounded-md border bg-input/30 px-2 py-1.5 text-sm">
          <option value="request">demande</option>
          <option value="instruction">consigne</option>
          <option value="answer">réponse à un bloquant</option>
          <option value="stop">arrêt</option>
        </select>
        <input id="equipier-item" ref={item} placeholder="élément (pour une réponse)" aria-label="élément" className="rounded-md border bg-input/30 px-2 py-1.5 text-sm" />
        <input id="equipier-text" ref={text} placeholder="écrire à l'équipier" aria-label="message à l'équipier" className="flex-1 min-w-48 rounded-md border bg-input/30 px-2 py-1.5 text-sm" />
        <Button id="equipier-envoyer" size="sm" onClick={send}>Écrire</Button>
        <span className="note text-xs text-muted-foreground" id="equipier-note">{note}</span>
      </div>
    </section>
  );
}

export function TaskReview({ id, name, state }: { id: string; name: string; state: HostState }) {
  const backend = state.backends.find((b) => b.id === id);
  const [r, setR] = useState<Review | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const why = useRef<HTMLInputElement>(null);
  const message = useRef<HTMLInputElement>(null);
  // **The task's mode** (23 November 2026): a task in the user's folder has nothing to merge.
  const [workspace, setWorkspace] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    fetch(`/ide/teammate?${new URLSearchParams({ backend: id, task: name })}`)
      .then((x) => x.json())
      .then((x) => setWorkspace(x.ok ? x.result.workspace ?? null : null))
      .catch(() => setWorkspace(null));
  }, [id, name]);
  useEffect(() => {
    fetch(`/ide/taches?${new URLSearchParams({ backend: id, nom: name })}`)
      .then((x) => x.json())
      .then((x) => (x.ok ? setR(x.result) : setError(x.error)))
      .catch((e: Error) => setError(e.message));
  }, [id, name]);
  const act = async (route: "fusionner" | "rejeter", body: Record<string, string>) => {
    setNote(route === "fusionner" ? "fusion…" : "rejet…");
    const x = await (await fetch(`/ide/taches/${route}`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ backend: id, nom: name, ...body }) })).json();
    if (!x.ok) {
      setNote(x.error);
      return;
    }
    // La tâche est fermée : la liste la montre parmi les fermées.
    location.assign(`/ide/code/${id}/taches/`);
  };
  if (!backend) return <p className="text-destructive">dépôt inconnu : {id}</p>;
  return (
    <>
      <p id="fil" className="text-xs text-muted-foreground mb-3">
        <a href="/ide/" className="hover:underline">dépôts</a> · <a href={`/ide/code/${id}/taches/`} className="hover:underline">{displayName(backend)}</a> · tâche {name}
      </p>
      {/* The task's thread, first and always: it reads the mailbox, which a task has from its first request on. */}
      <div className="mb-4"><TaskThread backend={id} task={name} /></div>
      {error ? <p className="text-destructive" role="alert">{error}</p> : null}
      {r ? (
        <div className="proposition grid gap-3">
          <h1 className="text-xl font-semibold">Tâche {r.tache.nom}</h1>
          <p className="note text-sm text-muted-foreground">
            {r.tache.branche}, partie de {r.tache.depart.slice(0, 9)}{r.base_a_bouge ? " — la base du dépôt a bougé depuis : la fusion rebasera" : ""}. <a href={`/ide/code/${r.tache.id}/arbre/`} className="underline">ses vues</a> · <a href={`/ide/code/${r.tache.id}/chat`} className="underline">son chat</a>
          </p>
          {workspace === "in_place" ? <p className="note text-sm text-muted-foreground">L'agent travaille directement dans ton dossier : chaque tour y est commité sur ta branche courante.</p> : null}
          {workspace !== undefined && workspace !== "in_place" ? <>
          <p id="temoins" className="text-sm">{r.temoins.chargement ? "Témoins : la branche se charge entière." : "Témoins : la branche ne se charge pas."}</p>
          {r.temoins.refus ? <pre className="refus text-destructive text-xs whitespace-pre-wrap">{r.temoins.refus}</pre> : null}
          <div className="actions flex flex-wrap items-center gap-2">
            <input id="message" ref={message} placeholder={`message (la tâche ${name})`} aria-label="message de la fusion" className="rounded-md border bg-input/30 px-2 py-1.5 text-sm" />
            <Button id="fusionner" size="sm" onClick={() => act("fusionner", { message: message.current?.value ?? "" })}><Check className="size-3.5" /> Fusionner</Button>
            <input id="pourquoi" ref={why} placeholder="pourquoi rejeter" aria-label="pourquoi rejeter" className="rounded-md border bg-input/30 px-2 py-1.5 text-sm" />
            <Button id="rejeter" size="sm" variant="outline" onClick={() => act("rejeter", { why: why.current?.value || "rejetée dans l'IDE" })}><X className="size-3.5" /> Rejeter</Button>
            <span className="note text-xs text-muted-foreground" id="tache-note">{note}</span>
          </div>
          {r.fichiers.length ? null : <p className="note text-sm text-muted-foreground">La branche ne change encore rien.</p>}
          </> : null}
          {r.graphes.map((g, k) => <GraphDiffSection key={k} g={g} />)}
          {r.fichiers.map((f) => (
            <section key={f.path} className="fichier-de-tache rounded-lg border overflow-hidden" data-genre={f.genre} data-path={f.path}>
              <h2 className="text-sm font-semibold px-3 py-2 border-b bg-muted/40">{(f.genre === "code" ? "code · " : f.genre === "depot" ? "dépôt · " : "") + f.path + (f.avant == null ? " (neuf)" : f.apres == null ? " (retiré)" : "")}</h2>
              <Diff before={f.avant ?? ""} after={f.apres ?? ""} />
            </section>
          ))}
          <TeammateSection backend={id} task={name} />
        </div>
      ) : error ? null : (
        <p className="note text-muted-foreground">Chargement…</p>
      )}
    </>
  );
}
