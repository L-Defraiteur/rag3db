import { useEffect, useState } from "react";
import { Composer, type Attached } from "@/components/hive/Composer";
import { PageGrid, Panel, Specimen, StepStrip } from "@/components/hive";
import specimens from "@/lib/specimens.json";

// **The thread of a ticket** (the mock-up « Le fil d'un ticket », 30 November 2026): the conversation of a ticket — you
// and the agents, their tool calls folded, the graph they built, a schema, an ask with its buttons —, the box to write
// in it, and on the right the ticket, what the lot touches and the linked tickets. A specimen until a ticket's thread
// is served; a real task already has its thread in its review page.
type Reply = { id: string; who: string; at: string; text: string; initiated?: string; href?: string };
type Msg = {
  id?: string; kind: "text" | "tool" | "graph" | "schema" | "ask" | "contact"; who: string; at: string; text?: string; tool?: string; sum?: string; out?: string; at2?: number;
  // A contact by a leading « @ » (30 November 2026): its author always seen, to whom, its state, the reply tied to it.
  author?: string; to?: string; state?: string; reply?: Reply;
  // In the contacted conversation: where the message was written; who initiated it.
  from?: { label: string; href: string }; initiated?: string;
};
type ThreadSpec = {
  ref: string; title: string; status: string; graph: { file: string; nodes: number; state: string }; schema_lead: string;
  rows: [string, string, string][]; script: Msg[]; steps: string[];
  aside: { team: string; agent: string; opened: string; cost: string; repos: string[]; files: { mark: string; path: string }[]; linked: { id: string; text: string }[] };
  conversations: Record<string, { title: string; messages: Msg[] }>;
};
const T = (specimens as unknown as { thread: ThreadSpec }).thread;

/// **The anchors of a thread** (`/ide/fil/<fil>#msg-<id>`): the message the address names scrolls into view and lights up
/// — the link of a notification, and later the agent's anchor of context.
export function useAnchor() {
  useEffect(() => {
    let generation = 0;
    let observer: MutationObserver | undefined;
    let expiry: number | undefined;
    let highlighted: HTMLElement | null = null;
    const stopWaiting = () => {
      observer?.disconnect();
      observer = undefined;
    };
    const clearHighlight = () => {
      if (expiry !== undefined) window.clearTimeout(expiry);
      expiry = undefined;
      highlighted?.removeAttribute("data-lit");
      highlighted = null;
    };
    const go = () => {
      const current = ++generation;
      stopWaiting();
      clearHighlight();
      const id = location.hash.slice(1);
      if (!id) return;
      let found = false;
      const find = () => {
        if (found || current !== generation) return;
        const el = document.getElementById(id);
        if (!el) return;
        found = true;
        stopWaiting();
        highlighted = el;
        el.scrollIntoView({ block: "center" });
        el.setAttribute("data-lit", "true");
        expiry = window.setTimeout(() => {
          if (current !== generation) return;
          el.removeAttribute("data-lit");
          highlighted = null;
          expiry = undefined;
        }, 2500);
      };
      find();
      if (found) return;
      // A thread's response may arrive after the hook. Observe its DOM commit,
      // including a reused node receiving its id; no delay or polling loop.
      observer = new MutationObserver(find);
      observer.observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: ["id"] });
      find();
    };
    window.addEventListener("hashchange", go);
    window.addEventListener("popstate", go);
    go();
    return () => {
      ++generation;
      stopWaiting();
      clearHighlight();
      window.removeEventListener("hashchange", go);
      window.removeEventListener("popstate", go);
    };
    // Internal navigation may reuse the component with a different thread.
    // Its effect restarts after the new DOM commit, not before React renders it.
  }, [location.pathname, location.search]);
}

export function Thread({ name }: { name?: string }) {
  const [text, setText] = useState("");
  const [images, setImages] = useState<Attached[]>([]);
  useAnchor();
  const conversation = name ? T.conversations[name] : undefined;
  if (conversation)
    return (
      <Specimen id={`conversation-${name}`}>
        <div className="mx-auto max-w-[1000px] space-y-4 pt-2" data-page="fil" data-conversation={name}>
          <a href="/ide/" className="text-sm text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">← La ruche</a>
          <h1 className="font-[family-name:var(--hive-font-title)] text-2xl font-bold">{conversation.title}</h1>
          <section className="flex min-w-0 flex-col gap-4 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
            {conversation.messages.map((m) => <Message key={m.id} m={m} />)}
            <Composer text={text} onText={setText} images={images} onImages={setImages} placeholder={`Répondre à ${name}`} rows={2} big />
          </section>
        </div>
      </Specimen>
    );
  return (
    <Specimen id="thread">
      <div className="space-y-4 pt-2" data-page="fil">
        <div className="flex flex-wrap items-end gap-4">
          <div className="min-w-0 space-y-1">
            <a href="/ide/" className="text-sm text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">← La ruche</a>
            <div className="font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]">{T.ref}</div>
            <h1 className="font-[family-name:var(--hive-font-title)] text-2xl font-bold">{T.title}</h1>
          </div>
          <span className="ml-auto rounded-full border border-[var(--hive-action)] px-3 py-1 text-sm text-[var(--hive-lavender)]">{T.status}</span>
        </div>
        <PageGrid
          centre={
            <section className="flex min-w-0 flex-col gap-4 rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4">
              {T.script.map((m, i) => <Message key={i} m={m} />)}
              <div className="pt-2" data-thread-composer>
                <Composer text={text} onText={setText} images={images} onImages={setImages} placeholder="Écrire dans le fil" rows={2} big footer={<span className="rounded-[8px] bg-[var(--hive-action)] px-3 py-1.5 text-sm font-semibold text-[var(--hive-page)] opacity-70" aria-disabled="true" title="Ranger les images et envoyer : bientôt (la route de l'hôte viendra avec les tickets).">Envoyer · bientôt</span>} />
              </div>
            </section>
          }
          right={
            <>
              <Panel title="Le ticket">
                <dl className="space-y-1 text-sm">
                  {[["Équipe", T.aside.team], ["Agent", T.aside.agent], ["Ouvert", T.aside.opened], ["Coût du ticket", T.aside.cost]].map(([k, v]) => (
                    <div key={k}><dt className="inline text-[var(--hive-text-2)]">{k}</dt> <dd className="inline">· {v}</dd></div>
                  ))}
                </dl>
                <div className="flex flex-wrap gap-1">{T.aside.repos.map((r) => <span key={r} className="rounded-[5px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-1.5 py-px font-[family-name:var(--hive-font-mono)] text-[10.5px] text-[var(--hive-lavender)]">{r}</span>)}</div>
              </Panel>
              <Panel title="Ce que le lot touche">
                <ul className="space-y-1 font-[family-name:var(--hive-font-mono)] text-xs">
                  {T.aside.files.map((f) => <li key={f.path} className="flex min-w-0 gap-2"><span className={f.mark === "+" ? "text-[var(--hive-ready)]" : "text-[var(--hive-wait)]"}>{f.mark}</span><span className="min-w-0 break-all">{f.path}</span></li>)}
                </ul>
              </Panel>
              <Panel title="Tickets liés">
                <ul className="space-y-1.5 text-sm">{T.aside.linked.map((l) => <li key={l.id}><span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-lavender)]">{l.id}</span> {l.text}</li>)}</ul>
              </Panel>
            </>
          }
        />
      </div>
    </Specimen>
  );
}

function Message({ m }: { m: Msg }) {
  return (
    <div id={m.id ? `msg-${m.id}` : undefined} data-msg={m.id} className="scroll-mt-24 rounded-[12px] transition-shadow data-[lit=true]:ring-2 data-[lit=true]:ring-[var(--hive-action)]">
      <MessageBody m={m} />
    </div>
  );
}

function MessageBody({ m }: { m: Msg }) {
  const mine = m.who === "toi";
  if (m.kind === "contact") return <Contact m={m} />;
  const label = <div className={`font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)] ${mine ? "text-right" : ""}`}>{m.who} · {m.at}</div>;
  if (m.kind === "tool") return <ToolCall m={m} label={label} />;
  if (m.kind === "graph")
    return (
      <div className="space-y-1">
        {label}
        <div className="max-w-[78%] space-y-2 rounded-[12px] border border-[var(--hive-border)] bg-[var(--hive-card)] p-3">
          <div className="flex items-center gap-2 text-xs"><span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-lavender)]">{T.graph.file} · {T.graph.nodes} nœuds · {T.graph.state}</span><a href="/ide/workflows" className="ml-auto text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">Voir le graphe</a></div>
          <StepStrip steps={T.steps.map((label, i) => ({ label, state: i < (m.at2 ?? 0) ? "done" : i === (m.at2 ?? 0) ? "current" : "todo" }))} />
        </div>
      </div>
    );
  if (m.kind === "schema")
    return (
      <div className="space-y-1">
        {label}
        <div className="max-w-[78%] space-y-2 rounded-[12px] border border-[var(--hive-border)] bg-[var(--hive-card)] p-3 text-sm">
          <div>{T.schema_lead}</div>
          <table className="w-full text-left text-xs">
            <tbody>{T.rows.map(([n, t, note]) => <tr key={n} className="border-t border-[var(--hive-border)]"><td className="py-1 pr-2 font-semibold">{n}</td><td className="py-1 pr-2 font-[family-name:var(--hive-font-mono)] text-[var(--hive-lavender)]">{t}</td><td className="py-1 text-[var(--hive-text-2)]">{note}</td></tr>)}</tbody>
          </table>
        </div>
      </div>
    );
  if (m.kind === "ask")
    return (
      <div className="space-y-1">
        {label}
        <div className="max-w-[78%] space-y-2 rounded-[12px] border border-[var(--hive-wait)] bg-[var(--hive-card)] p-3 text-sm">
          <div>{m.text}</div>
          <div className="flex gap-2"><span className="rounded-[7px] border border-[var(--hive-border)] px-3 py-1">Corriger</span><span className="rounded-[7px] bg-[var(--hive-ready)] px-3 py-1 font-semibold text-[var(--hive-page)]">Oui, ingère</span></div>
        </div>
      </div>
    );
  return (
    <div className={`space-y-1 ${mine ? "flex flex-col items-end" : ""}`}>
      {label}
      <div className={`max-w-[78%] px-3.5 py-2.5 text-sm leading-[1.45] ${mine ? "max-w-[70%] rounded-[12px_12px_2px_12px] border border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "rounded-[12px_12px_12px_2px] border border-[var(--hive-border)] bg-[var(--hive-card)]"}`}>{m.text}</div>
      {m.from ? <a href={m.from.href} className="text-xs text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">{m.from.label} →</a> : null}
      {m.initiated ? <span className="text-xs text-[var(--hive-text-2)]">initié par {m.initiated}</span> : null}
    </div>
  );
}

/// **A contact** (a message that began with « @ »): « → @name » ahead, its author always seen, its state; the reply
/// tied to it, « initié par » its author, with the way to the turn of the contacted conversation where it was written.
function Contact({ m }: { m: Msg }) {
  return (
    <div className="flex flex-col items-end gap-1" data-contact={m.to}>
      <div className="font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">{m.author ?? m.who} · {m.at}</div>
      <div className="max-w-[70%] space-y-1.5 rounded-[12px_12px_2px_12px] border border-[var(--hive-action)] bg-[var(--hive-card-open)] px-3.5 py-2.5 text-sm">
        <div className="flex items-center gap-2 text-xs"><span className="font-semibold text-[var(--hive-lavender)]">→ @{m.to}</span><span className="ml-auto rounded-full border border-[var(--hive-border)] px-2 text-[var(--hive-text-2)]" data-contact-state>{m.state}</span></div>
        <div>{m.text}</div>
      </div>
      {m.reply ? (
        <div id={`msg-${m.reply.id}`} className="mr-6 max-w-[70%] space-y-1 self-end rounded-[12px] border border-[var(--hive-border)] bg-[var(--hive-card)] px-3.5 py-2.5 text-sm" data-contact-reply>
          <div className="flex flex-wrap items-center gap-2 font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">
            <span>{m.reply.who} · {m.reply.at}</span>
            {m.reply.initiated ? <span className="rounded-full border border-[var(--hive-wait)] px-1.5 text-[var(--hive-wait)]">initié par {m.reply.initiated}</span> : null}
          </div>
          <div>{m.reply.text}</div>
          {m.reply.href ? <a href={m.reply.href} className="text-xs text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">dans sa conversation →</a> : null}
        </div>
      ) : null}
    </div>
  );
}

function ToolCall({ m, label }: { m: Msg; label: React.ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="space-y-1">
      {label}
      <div className="max-w-[78%] rounded-[10px] border border-[var(--hive-border)] bg-[var(--hive-page)]">
        <button type="button" onClick={() => setOpen(!open)} className="flex w-full items-center gap-2 px-3 py-2 text-left text-xs">
          <span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-ready)]">{m.tool}</span>
          <span className="min-w-0 truncate text-[var(--hive-text-2)]">{m.sum}</span>
          <span className="ml-auto text-[var(--hive-text-2)]">{open ? "▾" : "▸"}</span>
        </button>
        {open ? <pre className="overflow-x-auto border-t border-[var(--hive-border)] px-3 py-2 font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-lavender)]">{m.out}</pre> : null}
      </div>
    </div>
  );
}
