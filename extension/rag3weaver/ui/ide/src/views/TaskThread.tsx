import { useEffect, useRef, useState } from "react";
import { Composer, type Attached } from "@/components/hive/Composer";
import { ThreadMessage } from "@/components/hive";
import { MagnetScroll } from "@/components/hive/MagnetScroll";
import { NoticeCard } from "@/components/NoticeCard";
import { ApprovalCards, byLabel, projectGate } from "@/views/TaskReview";
import { onEtat, onFlux, onReconnecte, type FluxEvent } from "@/lib/host";
import { useAnchor } from "@/views/Thread";
import { marked } from "marked";
import DOMPurify from "dompurify";
import shipped from "../../../../templates/teammate/thread.json";

// **How the thread reads** (D3b, 30 November 2026, Lucie: « trop de bruit […] pour moi, illisible »): the table the IDE
// and the terminal share (`templates/teammate/thread.json`), the host's merge of the person's copy over it when it says.
type ThreadTable = { verbosity: { default: string; values: string[] }; conversation: string[]; host_instruction: string; technical: { one: string; many: string } };
const TABLE = shipped as unknown as ThreadTable;
const md = (text: string) => DOMPurify.sanitize(marked.parse(text, { async: false, gfm: true, breaks: true }) as string, { USE_PROFILES: { html: true } });

type Line = Record<string, unknown>;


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
  const [progress, setProgress] = useState<Progress | null>(null);
  useEffect(() => onEtat<Progress>("teammate_progress", `${backend}/${task}`, (e) => setProgress(e)), [backend, task]);
  // The verbosity: the table's default, the person's choice in this browser over it.
  // The verbosity: the page's address (?verbosite=tout), else the person's choice in this browser, else the table's.
  const [verbosity, setVerbosityState] = useState<string>(() => {
    const asked = new URLSearchParams(location.search).get("verbosite");
    if (asked) return asked === "tout" || asked === "verbose" ? "verbose" : "conversation";
    try { return localStorage.getItem("fil-verbosite") ?? TABLE.verbosity.default; } catch { return TABLE.verbosity.default; }
  });
  const setVerbosity = (v: string) => {
    setVerbosityState(v);
    try { localStorage.setItem("fil-verbosite", v); } catch { /* this page only */ }
    const u = new URL(location.href);
    u.searchParams.set("verbosite", v === "verbose" ? "tout" : "conversation");
    history.replaceState(history.state, "", u);
  };
  // **The thread as the host composes it** (GET /ide/teammate/thread): shown as it is.
  const [items, setItems] = useState<ThreadItem[] | null>(null);
  const [terminal, setTerminal] = useState<ThreadItem | null>(null);
  const [activityLimited, setActivityLimited] = useState(false);
  // A host too old for this route answers a page (or 404), not JSON: said plainly, never a parser's error, and read
  // again by itself every few seconds until the host serves it (Lucie, 30 November 2026).
  const TOO_OLD = "L'hôte ne sert pas encore le fil de tâche (version trop ancienne) ; il se relira seul quand il sera à jour.";
  const [tooOld, setTooOld] = useState(false);
  // The same freshness boundary as the task's mailbox: an old page or an older initial
  // snapshot must never restore its terminal reason over the current task's projection.
  const threadRead = useRef(0);
  const threadContext = useRef("");
  threadContext.current = JSON.stringify([backend, task, verbosity]);
  const loadThread = () => {
    const context = JSON.stringify([backend, task, verbosity]);
    if (context !== threadContext.current) return Promise.resolve();
    const generation = ++threadRead.current;
    const current = () => generation === threadRead.current && context === threadContext.current;
    return fetch(`/ide/teammate/thread?${new URLSearchParams({ backend, task, verbosity })}`)
      .then(async (r) => {
        if (!current()) return;
        const json = (r.headers.get("Content-Type") ?? "").includes("json");
        if (!r.ok || !json) {
          setTooOld(true);
          return;
        }
        const v = await r.json();
        if (!current()) return;
        setTooOld(false);
        if (v.ok) {
          setItems(v.result.items ?? []);
          setTerminal(v.result.terminal ?? null);
          setActivityLimited(v.result.activity_limited === true);
          setError(null);
        } else setError(v.error ?? "le fil ne se lit pas");
      })
      .catch(() => { if (current()) setTooOld(true); });
  };
  useEffect(() => {
    void loadThread();
    return () => { threadRead.current += 1; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [backend, task, verbosity]);
  useEffect(() => {
    if (!tooOld) return;
    const t = setInterval(() => void loadThread(), 5000);
    return () => clearInterval(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tooOld, backend, task, verbosity]);
  useAnchor();
  // A read started before an answer may arrive after the read that closed its card.
  // As with the chat's turn epoch, only the current read may replace the page's state.
  const mailboxRead = useRef(0);
  const mailboxPage = useRef(0);
  const load = () => {
    const generation = ++mailboxRead.current;
    return fetch(`/ide/teammate?${new URLSearchParams({ backend, task })}`)
      .then((r) => r.json())
      .then((r) => {
        if (generation !== mailboxRead.current) return;
        if (!r.ok) throw new Error(r.error ?? "la tâche ne se lit pas");
        setLines(r.result.mailbox ?? []);
        setRunning(Boolean(r.result.running));
        setWaiting(r.result.waiting ?? null);
        setManifest(r.result.backend ?? null);
        if (r.result.progress) setProgress(r.result.progress);
        setError(null);
        void loadThread();
      })
      .catch((e: Error) => {
        if (generation === mailboxRead.current) setError(e.message);
      });
  };
  useEffect(() => {
    mailboxPage.current += 1;
    void load();
    return () => { mailboxPage.current += 1; mailboxRead.current += 1; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [backend, task]);
  // **The stream opened again after a silence** (2 December 2026): the task is read again, and the page says it once.
  const [reconnected, setReconnected] = useState(false);
  useEffect(
    () =>
      onReconnecte(() => {
        setReconnected(true);
        void load();
        setTimeout(() => setReconnected(false), 8_000);
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [backend, task],
  );
  useEffect(() => {
    if (!manifest) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const off = onFlux((d: FluxEvent) => {
      const e = d.evenement ?? {};
      if (d.sujet === "mailbox" && e.kind === "MailboxLine" && d.backend === manifest && e.task === task) void load();
      // The task's turn (its tool calls, its answers): the thread read again, a burst grouped into one read.
      else if (d.backend === manifest && d.sujet !== "tokens") {
        clearTimeout(timer);
        timer = setTimeout(() => void loadThread(), 400);
      }
    });
    return () => {
      clearTimeout(timer);
      off();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [manifest, backend, task, verbosity]);
  // **An answer to what waits** (the terminal's o / n): `answer`, in reply to the waiting line; `approved` for an
  // approval or a held command.
  const answer = async (to: Record<string, unknown>, text: string, approved?: boolean) => {
    const page = mailboxPage.current;
    const body: Record<string, unknown> = { backend, task, kind: "answer", text, reply_to: to.id, from: "ide" };
    if (approved !== undefined) body.approved = approved;
    const r = await (await fetch("/ide/teammate/mailbox", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) })).json();
    if (page !== mailboxPage.current) return;
    if (!r.ok) { setError(r.error ?? "la réponse est refusée"); return; }
    // The host's accepted line is already a fact, even while the next mailbox GET is in flight.
    // Keep its author and identity; close only the question it answers, never a newer one.
    const accepted: Line | undefined = r.result?.line;
    if (accepted?.kind === "answer" && accepted.reply_to === to.id && typeof accepted.id === "string") {
      mailboxRead.current += 1;
      setLines((current) => current && !current.some((line) => line.id === accepted.id) ? [...current, accepted] : current);
      setWaiting((current) => current?.id === to.id ? null : current);
      setError(null);
    }
    await load();
  };
  const send = async () => {
    if (!text.trim() || sending) return;
    setSending(true);
    try {
      const r = await (await fetch("/ide/teammate/mailbox", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        // A request says the gate the person's project asks for (bac by default), as the former sending did.
        body: JSON.stringify({ backend, task, kind: running ? "instruction" : "request", text: text.trim(), from: "ide", gate: running ? undefined : projectGate(backend), images: await Promise.all(images.map(forHost)) }),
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
  const ended = !running && !waiting && terminal !== null;
  return (
    <section data-task-thread data-terminal={String(ended)} data-running={String(running)} data-verbosity={verbosity} className="flex min-w-0 flex-col gap-3 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
      <div className="flex items-center gap-2 text-sm">
        <span className="font-semibold">Le fil</span>
        <span className="text-xs text-[var(--hive-text-2)]">{running ? "l'équipier travaille" : ended ? String(terminal?.label ?? "tour terminé") : "l'équipier attend"}</span>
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
      {tooOld ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{TOO_OLD}</p> : error ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{error}</p> : null}
      {items === null && !error && !tooOld ? <p className="text-sm text-[var(--hive-text-2)]">Chargement du fil…</p> : null}
      {items?.length === 0 ? <p className="text-sm text-[var(--hive-text-2)]">Rien encore dans ce fil.</p> : null}
      {items?.length ? (
        <MagnetScroll tick={`${items.length}·${running ? progress?.line ?? "" : ""}`} className="max-h-[calc(100vh-17rem)] pr-1">
          <div className="flex flex-col gap-3">
            {items.map((it, k) => <Item key={String(it.id ?? `${it.kind}-${it.at}-${k}`)} it={it} />)}
            {activityLimited ? <p role="status" className="text-xs text-[var(--hive-text-2)]">L’activité affichée est limitée aux appels récents ; les journaux conservent le détail.</p> : null}
            {reconnected ? (
              <div data-reconnected className="text-xs text-[var(--hive-text-2)]" role="status">
                reconnecté : le fil est relu
              </div>
            ) : null}
            {running && progress ? (
              <div data-progress={progress.phase} className="flex items-center gap-2 text-xs text-[var(--hive-lavender)]" role="status">
                <span className="size-1.5 animate-pulse rounded-full bg-[var(--hive-action)]" aria-hidden />
                <span>équipier · {progress.line}{progress.phase === "waiting" ? <WaitedFor progress={progress} /> : null}</span>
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
/// **An item of the host's thread** (`GET /ide/teammate/thread`, `src/daemon_host/thread_view.rs`), shown as it is.
type ThreadItem = Record<string, unknown> & { kind: string; at?: number; id?: string };

const LIT = "scroll-mt-24 rounded-[12px] transition-shadow data-[lit=true]:ring-2 data-[lit=true]:ring-[var(--hive-action)]";
const anchor = (it: ThreadItem) => (it.id ? `msg-${String(it.id)}` : undefined);
/// What a line says of itself, at hand on hover: its kind, its client, its exact time.
const said = (it: ThreadItem) => [String(it.line_kind ?? it.kind), byLabel(it.by), it.at ? new Date(Number(it.at)).toLocaleString() : null].filter(Boolean).join(" · ");

function Item({ it }: { it: ThreadItem }) {
  switch (it.kind) {
    case "message":
    case "text":
      return <Bubble it={it} />;
    case "tool":
      return <ToolLine it={it} />;
    case "tools":
      return <ToolGroup it={it} />;
    case "conclusion":
      return <Conclusion it={it} />;
    case "terminal":
      return (
        <div id={anchor(it)} data-item="terminal" data-line-kind="ended" className={LIT} role="status" title={said(it)}>
          <div className="text-xs text-[var(--hive-text-2)]">{String(it.label ?? "tour terminé")}</div>
          <div data-terminal-reason><NoticeCard notice={{ from: String(it.who ?? "host"), text: String(it.text ?? ""), link: null, at: it.at }} /></div>
        </div>
      );
    case "notice":
      return (
        <div id={anchor(it)} data-item="notice" data-line-kind="notice" className={LIT}>
          <NoticeCard notice={{ from: String(it.who ?? ""), text: String(it.text ?? ""), link: (it.link as string | null | undefined) ?? null, at: it.at }} />
        </div>
      );
    default:
      return (
        <div id={anchor(it)} data-item="detail" data-line-kind={String(it.line_kind ?? "")} className={LIT} title={said(it)}>
          <ThreadMessage time={hour(it.at)}>
            <span className="text-[var(--hive-text-2)]">{String(it.label ?? it.line_kind ?? "")}</span> {String(it.text ?? "")}
            {byLabel(it.by) ? <span className="by sr-only"> · {byLabel(it.by)}</span> : null}
          </ThreadMessage>
        </div>
      );
  }
}

/// **A message or a phrase**: the name, then the words, rendered as the editor writes them; the rest on hover.
function Bubble({ it }: { it: ThreadItem }) {
  const mine = it.role === "person";
  return (
    <div id={anchor(it)} data-item={it.kind} data-line-kind={String(it.line_kind ?? it.kind)} data-mine={mine ? "true" : undefined} title={said(it)} className={`${LIT} space-y-1 ${mine ? "flex flex-col items-end" : ""}`}>
      <div className={`text-[11px] text-[var(--hive-text-2)] ${mine ? "text-right" : ""}`}><span data-who className="font-semibold">{String(it.who ?? "")}</span></div>
      <div className={`px-3.5 py-2.5 text-sm leading-[1.45] ${mine ? "max-w-[70%] rounded-[12px_12px_2px_12px] border border-[var(--hive-action)] bg-[var(--hive-card-open)]" : it.kind === "text" ? "max-w-[78%] text-[var(--hive-text)]" : "max-w-[78%] rounded-[12px_12px_12px_2px] border border-[var(--hive-border)] bg-[var(--hive-card)]"}`}>
        <div className="hive-prose" dangerouslySetInnerHTML={{ __html: md(String(it.text ?? "")) }} />
      </div>
      {byLabel(it.by) ? <span className="by sr-only">{byLabel(it.by)}</span> : null}
    </div>
  );
}

/// **A tool call on one line**: the tool, its target, its outcome, its duration; a click unfolds its arguments and output.
function ToolLine({ it }: { it: ThreadItem }) {
  const outcome = String(it.outcome ?? "");
  const mark = outcome === "error" ? "text-[var(--hive-wait)]" : outcome === "running" ? "text-[var(--hive-lavender)]" : "text-[var(--hive-ready)]";
  return (
    <details data-item="tool" data-actor={it.actor ? String(it.actor) : undefined} data-run={it.run ? String(it.run) : undefined} data-call-id={it.call_id ? String(it.call_id) : undefined} data-tool={String(it.tool ?? "")} data-outcome={outcome} className="max-w-[85%] rounded-[8px] border border-[var(--hive-border)] bg-[var(--hive-page)] text-xs">
      <summary className="flex cursor-pointer items-center gap-2 px-2.5 py-1.5">
        {it.actor ? <span data-who className="font-semibold">{String(it.actor)}</span> : null}
        <span className={`font-[family-name:var(--hive-font-mono)] ${mark}`}>{String(it.tool ?? "")}</span>
        <span className="min-w-0 truncate text-[var(--hive-text-2)]">{String(it.target ?? "")}</span>
        {/* The summary line its tool declares (2 December 2026): what it found, or why it failed, folded or not. */}
        {it.summary ? <span data-tool-summary className={`min-w-0 truncate ${outcome === "error" ? "text-[var(--hive-wait)]" : "text-[var(--hive-text)]"}`}>{String(it.summary).replace(/`/g, "")}</span> : null}
        <span className="ml-auto shrink-0 text-[var(--hive-text-2)]">{outcome === "ok" ? "✓" : outcome === "error" ? "✗" : "…"}{typeof it.ms === "number" ? ` ${it.ms} ms` : ""}</span>
      </summary>
      <pre className="max-h-64 overflow-auto border-t border-[var(--hive-border)] px-2.5 py-2 font-[family-name:var(--hive-font-mono)] text-[11px] whitespace-pre-wrap">{JSON.stringify(it.args, null, 2)}</pre>
      {it.output ? <pre className="max-h-64 overflow-auto border-t border-[var(--hive-border)] px-2.5 py-2 font-[family-name:var(--hive-font-mono)] text-[11px] whitespace-pre-wrap">{String(it.output)}</pre> : null}
    </details>
  );
}

/// **Consecutive calls, more than the table shows one by one**: « 6 appels d'outils », a click unfolds them, each in turn.
function ToolGroup({ it }: { it: ThreadItem }) {
  const calls = (it.calls as ThreadItem[] | undefined) ?? [];
  return (
    <details data-item="tools" data-count={String(it.count ?? calls.length)} className="max-w-[85%] text-xs">
      <summary className="cursor-pointer rounded-[8px] border border-dashed border-[var(--hive-border)] px-2.5 py-1.5 text-[var(--hive-text-2)]">{String(it.label ?? `${calls.length} appels d'outils`)}</summary>
      <div className="mt-1.5 flex flex-col gap-1.5 pl-3">{calls.map((c, k) => <ToolLine key={k} it={c} />)}</div>
    </details>
  );
}

/// **A step's conclusion**: its summary first, in a sentence or two; its full report, rendered, to unfold below.
function Conclusion({ it }: { it: ThreadItem }) {
  const failed = it.failed === true;
  const body = String(it.body ?? "");
  return (
    <div id={anchor(it)} data-item="conclusion" data-conclusion data-line-kind="conclusion" title={said(it)} className={`${LIT} space-y-1`}>
      <div className="text-[11px] text-[var(--hive-text-2)]"><span data-who className="font-semibold">{String(it.who ?? "")}</span>{failed ? " · pas raté" : ""}</div>
      <div className={`max-w-[85%] space-y-2 rounded-[12px_12px_12px_2px] border bg-[var(--hive-card)] px-3.5 py-2.5 text-sm leading-[1.45] ${failed ? "border-[var(--hive-wait)]" : "border-[var(--hive-ready)]"}`}>
        <div data-conclusion-head className="font-semibold">{String(it.head ?? "")}</div>
        <span className="sr-only">{String(it.text ?? "")}</span>
        {body.trim() ? (
          <details id={it.body_id ? `msg-${String(it.body_id)}` : undefined} className={LIT}>
            <summary className="cursor-pointer text-xs text-[var(--hive-text-2)]">le compte rendu</summary>
            <div className="hive-prose mt-1.5" dangerouslySetInnerHTML={{ __html: md(body) }} />
          </details>
        ) : null}
      </div>
    </div>
  );
}

/// **The progress line, as the host composes it** (D3b); `waiting` while a call to the model has not answered (2 December
/// 2026), with the instant it started, the threshold past which the provider is slow and the words that say it.
type Progress = { line: string; phase: string; since_ms?: number; slow_after_s?: number; slow?: string };

/// « depuis n s », counted every second from the call's start; past the declared threshold, the slow provider's words.
function WaitedFor({ progress }: { progress: Progress }) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);
  const s = progress.since_ms ? Math.max(0, Math.floor((now - progress.since_ms) / 1000)) : 0;
  const slow = progress.slow_after_s != null && s >= progress.slow_after_s;
  return (
    <span data-waited={s}>
      {` depuis ${s} s`}
      {slow && progress.slow ? <span data-slow> · {progress.slow}</span> : null}
    </span>
  );
}
