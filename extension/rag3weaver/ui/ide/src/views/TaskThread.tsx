import { useEffect, useState } from "react";
import { Composer, type Attached } from "@/components/hive/Composer";
import { ThreadMessage } from "@/components/hive";
import { MagnetScroll } from "@/components/hive/MagnetScroll";
import { NoticeCard } from "@/components/NoticeCard";
import { ApprovalCards, byLabel } from "@/views/TaskReview";
import { onEtat, onFlux, type FluxEvent } from "@/lib/host";
import { ligneDeBoite } from "@/lib/boite";
import { useAnchor } from "@/views/Thread";
import { marked } from "marked";
import DOMPurify from "dompurify";
import shipped from "../../../../templates/teammate/thread.json";

// **How the thread reads** (D3b, 30 November 2026, Lucie: « trop de bruit […] pour moi, illisible »): the table the IDE
// and the terminal share (`templates/teammate/thread.json`), the host's merge of the person's copy over it when it says.
type ThreadTable = { verbosity: { default: string; values: string[] }; conversation: string[]; host_instruction: string; technical: { one: string; many: string } };
const TABLE = shipped as unknown as ThreadTable;
const md = (text: string) => DOMPurify.sanitize(marked.parse(text, { async: false, gfm: true, breaks: true }) as string, { USE_PROFILES: { html: true } });
/// The summary of a step's `step_done`: its text before « — reste », without « fait : » or « raté : ».
const summaryOf = (t: string) => t.split(/\s+—\s+reste\b/)[0].replace(/^\s*(fait|raté)\s*:\s*/i, "").trim();

type Item = { kind: "line"; l: Line } | { kind: "conclusion"; anchor: Line; head: string; failed: boolean; body: Line | null; bodyText: string };
/// The thread as a person reads it: the conversation and one conclusion per step; the rest is technical. A turn runs from
/// a person's line to the next; each report of the teammate belongs to the `step_done` before it in its turn (the
/// teammate writes its report after closing the step), else to the next one in its turn.
function readable(lines: Line[], conversation: Set<string>): { items: Item[]; technical: Line[] } {
  const items: Item[] = [];
  const technical: Line[] = [];
  const dones = lines.map((l, i) => (l.kind === "step_done" && l.from === "teammate" ? i : -1)).filter((i) => i >= 0);
  const human = lines.map((l, i) => (String(l.from) !== "host" && String(l.from) !== "teammate" && conversation.has(String(l.kind)) ? i : -1)).filter((i) => i >= 0);
  const stepOf = (i: number) => {
    const start = [...human].reverse().find((h) => h < i) ?? -1;
    const end = human.find((h) => h > i) ?? lines.length;
    const before = [...dones].reverse().find((d) => d < i && d > start);
    return before ?? dones.find((d) => d > i && d < end) ?? -1;
  };
  const reports = new Map<number, Line[]>();
  lines.forEach((l, i) => {
    if (l.kind === "report" && l.from === "teammate") {
      const s = stepOf(i);
      if (s >= 0) reports.set(s, [...(reports.get(s) ?? []), l]);
    }
  });
  const longest = (ls: Line[]) => ls.reduce<Line | null>((a, b) => (!a || String(b.text ?? "").length > String(a.text ?? "").length ? b : a), null);
  // **The teammate's reply** (`reply_to_user`, archi, 30 November 2026): a report that carries its `conclusion` is a
  // conclusion of its own — its `details` below —; its step's step_done is then a technical detail.
  const replied = new Set<number>();
  lines.forEach((l, i) => {
    if (l.kind === "report" && l.from === "teammate" && typeof l.conclusion === "string") replied.add(stepOf(i));
  });
  lines.forEach((l, i) => {
    if (l.kind === "report" && l.from === "teammate" && typeof l.conclusion === "string") {
      items.push({ kind: "conclusion", anchor: l, head: l.conclusion, failed: false, body: null, bodyText: typeof l.details === "string" ? l.details : "" });
      return;
    }
    if (l.kind === "step_done" && l.from === "teammate") {
      if (replied.has(i)) {
        technical.push(l);
        return;
      }
      const report = longest((reports.get(i) ?? []).filter((r) => typeof r.conclusion !== "string"));
      const text = String(l.text ?? "");
      items.push({ kind: "conclusion", anchor: l, head: summaryOf(text), failed: /^\s*raté\s*:/i.test(text), body: report, bodyText: String(report?.text ?? "") });
      return;
    }
    if (l.kind === "report" && l.from === "teammate" && stepOf(i) >= 0) {
      if (replied.has(stepOf(i)) || longest((reports.get(stepOf(i)) ?? []).filter((r) => typeof r.conclusion !== "string")) !== l) technical.push(l);
      return;
    }
    // A notice (an action done, a server's address: tty's ticket of 29 November 2026) is said to the person, from the
    // teammate or the host: a card of the conversation, its link clickable — never folded away.
    if (l.kind === "notice" && String(l.text ?? "").trim()) items.push({ kind: "line", l });
    else if (String(l.from) !== "host" && conversation.has(String(l.kind))) items.push({ kind: "line", l });
    else technical.push(l);
  });
  return { items, technical };
}

// **A task's thread** (D3, 30 November 2026, the demo's path): the task's real mailbox, read as the hive's thread — the
// human's requests and instructions on the right, the teammate's words on the left, the host's and the steps' lines as
// short lines between them —, each message anchored `#msg-<id>` (where the journal's and the report's links lead), the
// stream reading it again at each line, and the editor writing to the teammate: an instruction while it works, a
// request that sets it going again when it does not.

type Line = Record<string, unknown>;

/// Who speaks for the human: a line from the supervisor, the IDE or a person.
const HUMAN = new Set(["supervisor", "ide", "human", "tty"]);
/// A line that is not a word of someone but a mark of the work: drawn small.
const MARKS = new Set(["notice", "step_done", "approval_state", "gate_level", "merged", "turn_changes", "command_granted", "edit_granted", "role", "ended"]);

/// An attached image as the host takes it (`{name, mime, data_base64}`, src/daemon_host/request_images.rs).
async function forHost(i: Attached): Promise<{ name: string; mime: string; data_base64: string }> {
  const bytes = new Uint8Array(await (await fetch(i.url)).arrayBuffer());
  let s = "";
  for (let k = 0; k < bytes.length; k += 0x8000) s += String.fromCharCode(...bytes.subarray(k, k + 0x8000));
  return { name: i.name, mime: i.type, data_base64: btoa(s) };
}

function hour(at: unknown): string {
  const d = new Date(Number(at));
  return Number.isNaN(d.getTime()) ? "" : d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export function TaskThread({ backend, task, human = true }: { backend: string; task: string; human?: boolean }) {
  const [lines, setLines] = useState<Line[] | null>(null);
  const [running, setRunning] = useState(false);
  // What waits for the person (a question, a held command), as the host computes it for the teammate itself.
  const [waiting, setWaiting] = useState<Record<string, unknown> | null>(null);
  const [manifest, setManifest] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [text, setText] = useState("");
  const [images, setImages] = useState<Attached[]>([]);
  const [sending, setSending] = useState(false);
  // **The progress line** (D3b): composed by the host, shown as it is — the last one at load, then the stream's.
  const [progress, setProgress] = useState<{ line: string; phase: string } | null>(null);
  useEffect(() => onEtat<{ line: string; phase: string }>("teammate_progress", `${backend}/${task}`, (e) => setProgress(e)), [backend, task]);
  // The verbosity: the table's default, the person's choice in this browser over it.
  const [verbosity, setVerbosityState] = useState<string>(() => {
    try { return localStorage.getItem("fil-verbosite") ?? TABLE.verbosity.default; } catch { return TABLE.verbosity.default; }
  });
  const setVerbosity = (v: string) => { setVerbosityState(v); try { localStorage.setItem("fil-verbosite", v); } catch { /* this page only */ } };
  useAnchor();
  const load = () =>
    fetch(`/ide/teammate?${new URLSearchParams({ backend, task })}`)
      .then((r) => r.json())
      .then((r) => {
        if (!r.ok) throw new Error(r.error ?? "la tâche ne se lit pas");
        setLines(r.result.mailbox ?? []);
        setRunning(Boolean(r.result.running));
        setWaiting(r.result.waiting ?? null);
        setManifest(r.result.backend ?? null);
        if (r.result.progress) setProgress(r.result.progress);
        setError(null);
      })
      .catch((e: Error) => setError(e.message));
  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [backend, task]);
  useEffect(() => {
    if (!manifest) return;
    return onFlux((d: FluxEvent) => {
      const e = d.evenement ?? {};
      if (d.sujet === "mailbox" && e.kind === "MailboxLine" && d.backend === manifest && e.task === task) void load();
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [manifest, task]);
  // **An answer to what waits** (the terminal's o / n): `answer`, in reply to the waiting line; `approved` for an
  // approval or a held command.
  const answer = async (to: Record<string, unknown>, text: string, approved?: boolean) => {
    const body: Record<string, unknown> = { backend, task, kind: "answer", text, reply_to: to.id, from: "ide" };
    if (approved !== undefined) body.approved = approved;
    const r = await (await fetch("/ide/teammate/mailbox", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) })).json();
    if (!r.ok) setError(r.error ?? "la réponse est refusée");
    await load();
  };
  const send = async () => {
    if (!text.trim() || sending) return;
    setSending(true);
    try {
      const r = await (await fetch("/ide/teammate/mailbox", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ backend, task, kind: running ? "instruction" : "request", text: text.trim(), images: await Promise.all(images.map(forHost)) }),
      })).json();
      if (!r.ok) throw new Error(r.error ?? "le message est refusé");
      setText("");
      setImages([]);
      await load();
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setSending(false);
    }
  };
  return (
    <section data-task-thread data-running={String(running)} data-verbosity={verbosity} className="flex min-w-0 flex-col gap-3 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
      <div className="flex items-center gap-2 text-sm">
        <span className="font-semibold">Le fil</span>
        <span className="text-xs text-[var(--hive-text-2)]">{running ? "l'équipier travaille" : "l'équipier attend"}</span>
        <span className="ml-auto inline-flex rounded-[8px] border border-[var(--hive-border)] p-0.5 text-xs" role="group" aria-label="verbosité">
          {TABLE.verbosity.values.map((v) => (
            <button key={v} type="button" data-verbosity-choice={v} aria-pressed={verbosity === v} onClick={() => setVerbosity(v)}
              className={`rounded-[6px] px-2 py-0.5 ${verbosity === v ? "bg-[var(--hive-card)] text-[var(--hive-text)]" : "text-[var(--hive-text-2)]"}`}>{v === "verbose" ? "tout" : "conversation"}</button>
          ))}
        </span>
      </div>
      {(() => {
        // The gate of the task's requests, said once at the head (never as a line of the thread).
        const g = [...(lines ?? [])].reverse().find((l) => l.kind === "gate_level" && l.from === "host");
        return g ? <p className="gate-level text-xs text-[var(--hive-text-2)]">{String(g.text ?? `porte : ${String(g.level ?? "")}`)}</p> : null;
      })()}
      {error ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{error}</p> : null}
      {lines === null && !error ? <p className="text-sm text-[var(--hive-text-2)]">Chargement du fil…</p> : null}
      {lines?.length === 0 ? <p className="text-sm text-[var(--hive-text-2)]">Rien encore dans ce fil.</p> : null}
      {lines?.length ? (
        <MagnetScroll tick={`${lines.length}·${running ? progress?.line ?? "" : ""}`} className="max-h-[calc(100vh-17rem)] pr-1">
          <div className="flex flex-col gap-3">
            {verbosity === "verbose"
              ? lines.filter((l) => l.kind !== "gate_level").map((l, k) => <Line key={String(l.id ?? k)} l={l} />)
              : (() => {
                  const { items, technical } = readable(lines.filter((l) => l.kind !== "gate_level"), new Set(TABLE.conversation));
                  return (
                    <>
                      {items.map((it, k) => (it.kind === "line" ? <Line key={String(it.l.id ?? k)} l={it.l} /> : <Conclusion key={String(it.anchor.id ?? k)} it={it} />))}
                      {technical.length ? (
                        <details data-technical className="rounded-[8px] border border-dashed border-[var(--hive-border)] px-2.5 py-1.5 text-xs text-[var(--hive-text-2)]">
                          <summary className="cursor-pointer">{technical.length === 1 ? TABLE.technical.one : TABLE.technical.many.replace("{n}", String(technical.length))}</summary>
                          <div className="mt-2 flex flex-col gap-2">{technical.map((l, k) => <Line key={String(l.id ?? k)} l={l} />)}</div>
                        </details>
                      ) : null}
                    </>
                  );
                })()}
            {running && progress ? (
              <div data-progress={progress.phase} className="flex items-center gap-2 text-xs text-[var(--hive-lavender)]" role="status">
                <span className="size-1.5 animate-pulse rounded-full bg-[var(--hive-action)]" aria-hidden />
                <span>équipier · {progress.line}</span>
              </div>
            ) : null}
          </div>
        </MagnetScroll>
      ) : null}
      {lines ? <ApprovalCards mailbox={lines} waitingId={waiting?.kind === "approval" ? String(waiting.id) : null} onAnswer={(line, ok) => void answer(line, ok ? "oui" : "non", ok)} /> : null}
      {waiting && waiting.kind !== "approval" ? (
        <div id="attente-equipier" role="status" data-kind={String(waiting.kind)} className="grid gap-2 rounded-[10px] border border-[var(--hive-wait)] bg-[var(--hive-card)] px-3.5 py-2.5 text-sm">
          <p>
            {waiting.command ? "L'équipier attend ton accord" : "L'équipier attend ta réponse"}
            {waiting.command ? <> : <code className="font-[family-name:var(--hive-font-mono)]">{String(waiting.command)}</code></> : null}
          </p>
          {waiting.text && !waiting.command ? <p className="text-[var(--hive-text-2)]">{String(waiting.text)}</p> : null}
          {waiting.command ? (
            <div className="flex gap-2">
              <button type="button" className="accorder rounded-[7px] bg-[var(--hive-ready)] px-3 py-1 text-xs font-semibold text-[var(--hive-page)]" onClick={() => void answer(waiting, "oui", true)}>Oui</button>
              <button type="button" className="refuser rounded-[7px] border border-[var(--hive-border)] px-3 py-1 text-xs" onClick={() => void answer(waiting, "non", false)}>Non</button>
            </div>
          ) : (
            <form className="flex gap-2" onSubmit={(e) => { e.preventDefault(); const f = e.currentTarget.elements.namedItem("reponse") as HTMLInputElement; void answer(waiting, f.value); }}>
              <input name="reponse" aria-label="réponse à l'équipier" className="flex-1 rounded-[7px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-2 py-1.5 text-sm" />
              <button type="submit" className="rounded-[7px] bg-[var(--hive-action)] px-3 text-xs font-semibold text-[var(--hive-page)]">Répondre</button>
            </form>
          )}
        </div>
      ) : null}
      <div className="pt-1" data-thread-composer>
        <Composer text={text} onText={setText} images={images} onImages={setImages} onSend={() => void send()} rows={2}
          placeholder={running ? "Une consigne pour l'équipier, pendant qu'il travaille" : "Écrire à l'équipier : il repart sur cette tâche"}
          footer={
            <button type="button" data-thread-send disabled={sending || !text.trim()} onClick={() => void send()}
              className="rounded-[8px] bg-[var(--hive-action)] px-3 py-1 text-[13px] font-semibold text-[var(--hive-page)] disabled:opacity-60">
              {sending ? "Envoi…" : running ? "Envoyer la consigne" : "Envoyer"}
            </button>
          } />
        {human ? null : (
          <p data-not-in-her-name className="mt-1.5 text-xs text-[var(--hive-wait)]">
            Cette page n'est pas ouverte en ton nom : ce que tu écris ici est signé comme un agent, et tes « oui » ne comptent pas.
            Entre en ton nom avec <code className="font-[family-name:var(--hive-font-mono)]">rag3weaver-backend ide</code>.
          </p>
        )}
      </div>
    </section>
  );
}

/// **A step's conclusion**: its summary first, in a sentence or two; its full report, rendered, to unfold below.
function Conclusion({ it }: { it: Extract<Item, { kind: "conclusion" }> }) {
  const lit = "scroll-mt-24 rounded-[12px] transition-shadow data-[lit=true]:ring-2 data-[lit=true]:ring-[var(--hive-action)]";
  const { anchor, head, failed, body, bodyText } = it;
  return (
    <div id={anchor.id ? `msg-${String(anchor.id)}` : undefined} data-conclusion data-line-kind={String(anchor.kind)} className={`${lit} space-y-1`}>
      <div className="font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">équipier · {failed ? "pas raté" : "conclusion"} · {hour(anchor.at)}</div>
      <div className={`max-w-[85%] space-y-2 rounded-[12px_12px_12px_2px] border bg-[var(--hive-card)] px-3.5 py-2.5 text-sm leading-[1.45] ${failed ? "border-[var(--hive-wait)]" : "border-[var(--hive-ready)]"}`}>
        <div data-conclusion-head className="font-semibold">{head}</div>
        {anchor.kind === "step_done" ? <span className="sr-only">{String(anchor.text ?? "")}</span> : null}
        {bodyText.trim() ? (
          <details id={body?.id ? `msg-${String(body.id)}` : undefined} className={lit}>
            <summary className="cursor-pointer text-xs text-[var(--hive-text-2)]">le compte rendu</summary>
            <div className="hive-prose mt-1.5" dangerouslySetInnerHTML={{ __html: md(bodyText) }} />
          </details>
        ) : null}
      </div>
    </div>
  );
}

function Line({ l }: { l: Line }) {
  const v = ligneDeBoite(l);
  const id = l.id ? `msg-${String(l.id)}` : undefined;
  const lit = "scroll-mt-24 rounded-[12px] transition-shadow data-[lit=true]:ring-2 data-[lit=true]:ring-[var(--hive-action)]";
  const from = String(l.from ?? "");
  if (l.kind === "notice")
    return (
      <div id={id} data-line-kind="notice" className={lit}>
        <NoticeCard notice={{ from, text: String(l.text ?? ""), link: (l.link as string | null | undefined) ?? null, at: l.at as number | string | undefined }} />
      </div>
    );
  if (MARKS.has(String(l.kind)) || from === "host")
    return (
      <div id={id} data-line-kind={String(l.kind)} className={lit}>
        <ThreadMessage time={hour(l.at)}>
          <span className="text-[var(--hive-text-2)]">{v.qui} · {v.genre}</span> {v.texte}
          {byLabel(l.by) ? <span className="by sr-only"> · {byLabel(l.by)}</span> : null}
        </ThreadMessage>
      </div>
    );
  const mine = HUMAN.has(from);
  return (
    <div id={id} data-line-kind={String(l.kind)} data-mine={mine ? "true" : undefined} className={`${lit} space-y-1 ${mine ? "flex flex-col items-end" : ""}`}>
      <div className={`font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)] ${mine ? "text-right" : ""}`}>
        {mine ? "toi" : v.qui}{v.vers ? ` → ${v.vers}` : ""} · {v.genre} · {hour(l.at)}
        {byLabel(l.by) ? <span className="by sr-only"> · {byLabel(l.by)}</span> : null}
      </div>
      <div className={`px-3.5 py-2.5 text-sm leading-[1.45] ${mine ? "max-w-[70%] rounded-[12px_12px_2px_12px] border border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "max-w-[78%] rounded-[12px_12px_12px_2px] border border-[var(--hive-border)] bg-[var(--hive-card)]"}`}>
        <div className="hive-prose" dangerouslySetInnerHTML={{ __html: md(v.texte) }} />
      </div>
    </div>
  );
}
