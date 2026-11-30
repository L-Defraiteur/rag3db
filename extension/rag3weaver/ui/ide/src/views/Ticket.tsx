import { useEffect, useState } from "react";
import { marked } from "marked";
import DOMPurify from "dompurify";
import { call, type HostState } from "@/lib/host";
import { Badge, Dialog, Drawer, EmptyState, Field, SectionHeader, Specimen, ThreadMessage, type BadgeState } from "@/components/hive";
import { Composer, type Attached } from "@/components/hive/Composer";

// **A ticket, opened from the board** (29 November 2026, Lucie: « quand on ouvre un ticket dans kaneo, on peut avoir ça
// aussi de notre côté ? »): a side sheet over the board — the breadcrumb, the title, the ticket's own text (its file,
// read by the host's `read_file`), its sub-tickets, links, resources and activity, a comment box; and on the right its
// fields: state, priority (its gravity), assignee, labels, dates, project. A mock-up's ticket shows its specimen content.
// And **a new ticket**: the dialog of a tracker, its title, its text, its chips.
export type OpenTicket = {
  specimen?: boolean;
  ref: string;
  title: string;
  project?: string;
  column?: string;
  path?: string;
  repo?: string;
  family?: string | null;
  gravity?: string | null;
  reachable?: string | null;
  state?: string | null;
  about?: string;
  assignee?: string;
  labels?: string[];
  events?: [string, string][];
  actions?: string[];
  pill?: string;
  /// The machine's rank (the Monday replanning) and its reason; pinned by the person.
  rank?: number;
  rankWhy?: string;
  pinned?: boolean;
};

marked.setOptions({ gfm: true, breaks: false });
const html = (md: string) => DOMPurify.sanitize(marked.parse(md, { async: false }) as string, { USE_PROFILES: { html: true } });

/// The text of a file as `read_file` gives it: the numbered lines inside its fence, without the numbers.
function fileText(out: unknown): string {
  const s = typeof out === "string" ? out : JSON.stringify(out ?? "");
  const fence = s.match(/```[^\n]*\n([\s\S]*?)```/);
  return (fence ? fence[1] : s).split("\n").map((l) => l.replace(/^\d{5}\| ?/, "")).join("\n");
}
/// A ticket's body: past its title and its header's fields.
function bodyOf(text: string): string {
  const lines = text.split("\n");
  const first = lines.findIndex((l) => l.startsWith("## "));
  return (first >= 0 ? lines.slice(first) : lines.filter((l) => !l.startsWith("# ") && !/^- \*\*/.test(l))).join("\n").trim();
}
const opened = (state?: string | null) => state?.match(/\(([^)]*\d{4}[^)]*)\)/)?.[1];
const gravityState = (g = ""): BadgeState => (/blocage|bloquant|perte|fausse|haute/i.test(g) ? "attend" : /basse|faible|confort|souhait/i.test(g) ? "a-prendre" : "en-cours");

export function TicketDrawer({ ticket, state, onClose }: { ticket: OpenTicket; state: HostState; onClose: () => void }) {
  const [text, setText] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [comment, setComment] = useState("");
  const [images, setImages] = useState<Attached[]>([]);
  useEffect(() => {
    if (ticket.specimen || !ticket.path) return;
    const b = state.backends.find((x) => !x.tache && (x.root === ticket.repo || x.repo === ticket.repo));
    if (!b) return setError("le dépôt de ce ticket n'est pas tenu par l'hôte");
    call(b.manifest, "read_file", { path: ticket.path }).then((o) => setText(bodyOf(fileText(o)))).catch((e: Error) => setError(e.message));
  }, [ticket.path]);
  const copy = () => navigator.clipboard?.writeText(ticket.path ?? ticket.ref).catch(() => {});
  const content = (
    <div className="space-y-7">
      <h1 className="font-[family-name:var(--hive-font-title)] text-[26px] font-bold leading-tight" data-ticket-title>{ticket.title}</h1>
      {ticket.specimen ? (
        <p className="text-[15px] leading-relaxed text-[var(--hive-text)]">{ticket.about}</p>
      ) : text !== null ? (
        <div className="markdown text-[15px] leading-relaxed" data-ticket-body dangerouslySetInnerHTML={{ __html: html(text) }} />
      ) : error ? <p className="text-sm text-destructive" role="alert">{error}</p> : <p className="text-sm text-[var(--hive-text-2)]">le ticket se lit…</p>}
      <Section title="Sous-tickets"><EmptyState>Aucun sous-ticket pour le moment</EmptyState></Section>
      <Section title="Liens"><EmptyState>Aucun ticket lié</EmptyState></Section>
      <Section title="Ressources"><EmptyState>Aucune ressource liée à ce ticket</EmptyState></Section>
      <div className="space-y-3 border-t border-[var(--hive-border)] pt-6">
        <SectionHeader>Activité</SectionHeader>
        {ticket.events?.length ? (
          <div className="space-y-1.5">{ticket.events.map(([at, what], i) => <ThreadMessage key={i} time={at}>{what}</ThreadMessage>)}</div>
        ) : (
          <Specimen id="ticket-activity">
            <div className="space-y-1.5">
              {opened(ticket.state) ? <ThreadMessage time={opened(ticket.state)}>ouvert</ThreadMessage> : null}
              <ThreadMessage time="09:12">l'orchestrateur l'a rangé en « À faire »</ThreadMessage>
            </div>
          </Specimen>
        )}
        <div data-comment-composer>
          <Composer text={comment} onText={setComment} images={images} onImages={setImages} placeholder="Laisser un commentaire…" footer={<span className="rounded-[8px] bg-[var(--hive-action)] px-3 py-1.5 text-sm font-semibold text-[var(--hive-page)] opacity-70" aria-disabled="true" title="Ranger les images et envoyer : bientôt (la route de l'hôte viendra avec les tickets).">Envoyer · bientôt</span>} />
        </div>
      </div>
      {ticket.actions?.length ? (
        <div className="flex flex-wrap gap-2">{ticket.actions.map((a, i) => {
          const cls = `rounded-[7px] px-3 py-1.5 text-[13px] ${i === 0 ? "bg-[var(--hive-action)] font-semibold text-[var(--hive-page)]" : "border border-[var(--hive-border)]"}`;
          // « Ouvrir le fil » leads to the ticket's thread (a specimen for now); the other actions are to come.
          return a === "Ouvrir le fil" ? <a key={a} href="/ide/fil" className={cls}>{a}</a> : <span key={a} className={cls}>{a}</span>;
        })}</div>
      ) : null}
    </div>
  );
  const aside = (
    <div className="divide-y divide-[var(--hive-border)]">
      <div className="pb-2">
        <Field label="Statut">{ticket.column ?? "À faire"}</Field>
        <Field label="Priorité">{ticket.gravity ? <Badge state={gravityState(ticket.gravity)}>{ticket.gravity.split(/[.—:;]/)[0].trim()}</Badge> : "—"}</Field>
        <Field label="Rang machine">{ticket.rank ? <span><span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-lavender)]">n° {ticket.rank}</span> <span className="text-[var(--hive-text-2)]">· {ticket.rankWhy}</span>{ticket.pinned ? <span className="block text-xs text-[var(--hive-wait)]">épinglé : ton choix, gardé au prochain plan</span> : null}</span> : <span className="text-[var(--hive-text-2)]">au prochain plan</span>}</Field>
        <Field label="Assigné">{ticket.assignee || <span className="text-[var(--hive-text-2)]">non assigné</span>}</Field>
        <Field label="Étiquettes">
          <span className="flex flex-wrap gap-1">
            {[ticket.family, ...(ticket.labels ?? []), /^\s*\**\s*oui/i.test(ticket.reachable ?? "") ? "en service" : null].filter(Boolean).map((l) => <Badge key={l!} state="a-prendre">{l}</Badge>)}
          </span>
        </Field>
        <Field label="Ouvert le">{opened(ticket.state) ?? "—"}</Field>
        <Field label="Projet">{ticket.project ?? "—"}</Field>
      </div>
      {ticket.path ? <div className="pt-3"><Field label="Fichier"><span className="break-all font-[family-name:var(--hive-font-mono)] text-[11px] text-[var(--hive-text-2)]">{ticket.path}</span></Field></div> : null}
    </div>
  );
  return (
    <div data-ticket-drawer={ticket.ref}>
      <Drawer
        onClose={onClose}
        crumbs={<>{ticket.project ? <span>{ticket.project}</span> : null}<span aria-hidden>›</span><span className="font-[family-name:var(--hive-font-mono)] text-[var(--hive-text)]">{ticket.ref}</span>{ticket.specimen ? <Badge state="attend">spécimen</Badge> : null}</>}
        tools={<button type="button" onClick={copy} title="copier le chemin du ticket" className="rounded-[7px] px-2 py-1 text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">⧉</button>}
        aside={aside}
      >
        {content}
      </Drawer>
    </div>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="space-y-2">
      <div className="flex items-center"><span className="text-sm font-semibold">{title}</span><span className="ml-auto text-[var(--hive-text-2)]" title="bientôt" aria-disabled="true">＋</span></div>
      {children}
    </div>
  );
}

/// **A new ticket**: the tracker's dialog — the project, a big title, the text, the chips (state, priority, assignee,
/// labels). Writing the ticket's file is to come: « Créer » says so.
export function NewTicketDialog({ project, column = "À faire", onClose }: { project: string; column?: string; onClose: () => void }) {
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [images, setImages] = useState<Attached[]>([]);
  const chip = (label: string) => <span key={label} className="rounded-[8px] border border-[var(--hive-border)] px-2.5 py-1.5 text-[13px] text-[var(--hive-text-2)]">{label}</span>;
  return (
    <div data-new-ticket>
      <Dialog
        onClose={onClose}
        crumbs={<><span>{project}</span><span aria-hidden>›</span><span className="text-[var(--hive-text)]">Nouveau ticket</span></>}
        footer={
          <>
            <label className="flex items-center gap-2 text-sm text-[var(--hive-text-2)]"><input type="checkbox" disabled /> En créer d'autres</label>
            <button type="button" onClick={onClose} className="ml-auto rounded-[8px] border border-[var(--hive-border)] px-3.5 py-2 text-sm">Annuler</button>
            <span className="rounded-[8px] bg-[var(--hive-action)] px-3.5 py-2 text-sm font-semibold text-[var(--hive-page)] opacity-70" aria-disabled="true" title="Écrire le fichier du ticket dans docs/tickets : bientôt.">Créer le ticket · bientôt</span>
          </>
        }
      >
        <input autoFocus value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Titre du ticket"
          className="w-full bg-transparent font-[family-name:var(--hive-font-title)] text-[28px] font-bold placeholder:text-[var(--hive-text-2)] focus:outline-none" />
        <div className="mt-4" data-new-ticket-composer>
          <Composer mode="full" text={body} onText={setBody} images={images} onImages={setImages} rows={8} big placeholder="Ajoute ce qu'il faut savoir : ce que c'est, comment le voir, ce qu'il faudrait… Colle une capture ici." />
        </div>
        <div className="mt-2 flex flex-wrap gap-2">{[`○ ${column}`, "— Gravité", "Famille", "Atteignable en service", "Assigner", "Étiquettes"].map(chip)}</div>
      </Dialog>
    </div>
  );
}
