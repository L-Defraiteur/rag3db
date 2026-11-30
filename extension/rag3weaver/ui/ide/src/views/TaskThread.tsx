import { useEffect, useState } from "react";
import { Composer, type Attached } from "@/components/hive/Composer";
import { ThreadMessage } from "@/components/hive";
import { MagnetScroll } from "@/components/hive/MagnetScroll";
import { onFlux, type FluxEvent } from "@/lib/host";
import { ligneDeBoite } from "@/lib/boite";
import { useAnchor } from "@/views/Thread";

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

export function TaskThread({ backend, task }: { backend: string; task: string }) {
  const [lines, setLines] = useState<Line[] | null>(null);
  const [running, setRunning] = useState(false);
  const [manifest, setManifest] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [text, setText] = useState("");
  const [images, setImages] = useState<Attached[]>([]);
  const [sending, setSending] = useState(false);
  useAnchor();
  const load = () =>
    fetch(`/ide/teammate?${new URLSearchParams({ backend, task })}`)
      .then((r) => r.json())
      .then((r) => {
        if (!r.ok) throw new Error(r.error ?? "la tâche ne se lit pas");
        setLines(r.result.mailbox ?? []);
        setRunning(Boolean(r.result.running));
        setManifest(r.result.backend ?? null);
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
    <section data-task-thread data-running={String(running)} className="flex min-w-0 flex-col gap-3 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
      <div className="flex items-center gap-2 text-sm">
        <span className="font-semibold">Le fil</span>
        <span className="text-xs text-[var(--hive-text-2)]">{running ? "l'équipier travaille" : "l'équipier attend"}</span>
      </div>
      {error ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{error}</p> : null}
      {lines === null && !error ? <p className="text-sm text-[var(--hive-text-2)]">Chargement du fil…</p> : null}
      {lines?.length === 0 ? <p className="text-sm text-[var(--hive-text-2)]">Rien encore dans ce fil.</p> : null}
      {lines?.length ? (
        <MagnetScroll tick={lines.length} className="max-h-[60vh] pr-1">
          <div className="flex flex-col gap-3">{lines.map((l, k) => <Line key={String(l.id ?? k)} l={l} />)}</div>
        </MagnetScroll>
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
      </div>
    </section>
  );
}

function Line({ l }: { l: Line }) {
  const v = ligneDeBoite(l);
  const id = l.id ? `msg-${String(l.id)}` : undefined;
  const lit = "scroll-mt-24 rounded-[12px] transition-shadow data-[lit=true]:ring-2 data-[lit=true]:ring-[var(--hive-action)]";
  const from = String(l.from ?? "");
  if (MARKS.has(String(l.kind)) || from === "host")
    return (
      <div id={id} data-line-kind={String(l.kind)} className={lit}>
        <ThreadMessage time={hour(l.at)}>
          <span className="text-[var(--hive-text-2)]">{v.qui} · {v.genre}</span> {v.texte}
        </ThreadMessage>
      </div>
    );
  const mine = HUMAN.has(from);
  return (
    <div id={id} data-line-kind={String(l.kind)} data-mine={mine ? "true" : undefined} className={`${lit} space-y-1 ${mine ? "flex flex-col items-end" : ""}`}>
      <div className={`font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)] ${mine ? "text-right" : ""}`}>
        {mine ? "toi" : v.qui}{v.vers ? ` → ${v.vers}` : ""} · {v.genre} · {hour(l.at)}
      </div>
      <div className={`whitespace-pre-wrap px-3.5 py-2.5 text-sm leading-[1.45] ${mine ? "max-w-[70%] rounded-[12px_12px_2px_12px] border border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "max-w-[78%] rounded-[12px_12px_12px_2px] border border-[var(--hive-border)] bg-[var(--hive-card)]"}`}>
        {v.texte}
      </div>
    </div>
  );
}
