import { Fragment, useEffect, useLayoutEffect, useRef, useState } from "react";
import { Square, SendHorizontal, MessageSquare, FileDiff, Scale, ChevronDown, ChevronRight, ExternalLink } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useMagnet } from "@/components/hive/MagnetScroll";
import THREAD from "../../../../templates/teammate/thread.json";
import { marked } from "marked";
import { forgetSymbols, highlightBlock, inlineCodeHtml, onHostHighlight, withInlineCode } from "@/lib/code";
import { ToolResultView, toolContext } from "@/lib/toolview";
import { RagDesDepots, UiDuTour } from "@/components/UiDuTour";
import { PriceCard } from "@/components/PriceCard";
import { NoticeCard, type Notice } from "@/components/NoticeCard";
import { Breadcrumb, ChatSidebar } from "@/views/ChatSidebar";
import DOMPurify from "dompurify";
import { fileTheme, imageDe, type ThemeAnimation } from "@/lib/theme";
import { displayName, etatPartage, fenetres, fetchChat, onEtat, onFlux, sendChat, stopRun, tourEnVol, type Backend, type ChatContext, type ChatPousse, type ChatState, type ChatTurn, type ChatUsage, type FluxEvent, type UiComposant, type Rag, type HostState, type MemoryWrite, type TurnResult } from "@/lib/host";

// **Le chat de la tâche et de l'atelier** (page 08, vue 2) : la forme de ui/chat —
// la colonne des conversations, l'en-tête nom / modèle / état, le fil, la saisie
// en bas (Entrée envoie, Maj + Entrée saute une ligne), la reprise après
// rechargement — branchée sur le flux du chat de l'hôte ; plus les outils
// dépliés sous la réponse pendant le flux, le lien vers la relecture quand un
// tour a écrit, et le lien « bilans ». Un seul composant pour les deux chats.

// **Le Markdown des réponses** (c7, 25 octobre 2026) : `marked` le rend, `dompurify`
// l'assainit — le texte vient d'un modèle, un `<script>` ou un gestionnaire
// d'événement y sont neutralisés. Le message de la personne reste du texte.
marked.setOptions({ gfm: true, breaks: true });
// Le dépôt de la conversation rendue : le code en ligne d'une réponse y cherche ses
// chemins (posé par `renderMarkdown`, un rendu à la fois).
let renderBackend: string | null = "";
marked.use({
  renderer: {
    code({ text, lang }) {
      return highlightBlock(text, lang);
    },
    codespan({ text }) {
      // `text` arrive échappé par marked : on le rend brut au module, qui échappe.
      const brut = text.replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, "&");
      return renderBackend === null ? `<code>${text}</code>` : inlineCodeHtml(brut, renderBackend);
    },
  },
});
function renderMarkdown(text: string, backendId: string | null = ""): string {
  renderBackend = backendId;
  // Rogné : marked finit par un retour à la ligne, qui ferait un nœud texte de plus
  // dans `.body` (un témoin compare son texte à l'égal).
  return DOMPurify.sanitize(marked.parse(text, { async: false }) as string, { USE_PROFILES: { html: true }, ...(backendId === null ? { FORBID_TAGS: ["a"] } : {}) }).trim();
}

// Un appel d'outil dans une bulle : son départ (`at`) et son retour (`end`) en ms
// epoch, quand on les sait ; `result` est l'extrait du flux (`truncated`) puis le
// résultat entier relu dans la session à la fin du tour.
type ToolBlock = { id: string; name: string; args: string; result?: string; ok?: boolean; truncated?: boolean; at?: number; end?: number; ui?: UiComposant[]; metadata?: unknown };
// **Une bulle d'agent = ses parties dans l'ordre d'arrivée** (ticket « les outils
// changent de place quand la réponse arrive ») : mots, appel, mots, appel… la
// réponse à la fin ; le flux et la relecture rendent la même suite.
type Part = { kind: "text"; text: string } | ({ kind: "tool" } & ToolBlock);
// `during`: a message of the person received while a turn ran (28 November 2026), shown « reçu pendant le tour ».
type Message = { kind: "message"; role: "user" | "assistant" | "error"; parts: Part[]; run?: string; live?: boolean; during?: boolean; propositions: TurnResult["propositions"]; task?: { tache: NonNullable<TurnResult["tache"]>; fichiers: string[] } };
type Item = Message | { kind: "info"; text: string; cls?: string } | { kind: "price"; slug: string; resend: string } | { kind: "host_instruction"; text: string };
type TokenLog = { received: Record<string, number[]>; applied: Record<string, number[]>; missed: { sujet: string; count: number }[] };

const textOf = (m: Message) => m.parts.filter((p) => p.kind === "text").map((p) => (p as { text: string }).text).join("");
const message = (role: Message["role"], text: string, extra: Partial<Message> = {}): Message => ({ kind: "message", role, parts: text ? [{ kind: "text", text }] : [], propositions: [], ...extra });

/// Un jeton prolonge la dernière partie texte, ou en ouvre une après un outil.
function appendText(parts: Part[], text: string): Part[] {
  if (!text) return parts;
  const last = parts[parts.length - 1];
  if (last?.kind === "text") return [...parts.slice(0, -1), { kind: "text", text: last.text + text }];
  return [...parts, { kind: "text", text }];
}

/// **La relecture rend la suite du flux** : les tours d'assistant consécutifs
/// d'une même réponse (ceux qu'aucun message de la personne ne sépare) se fondent
/// dans une bulle, chacun son texte puis ses appels ; un tour `tool` rattache son
/// résultat et son heure à l'appel qu'il clôt.
function fromTurns(turns: ChatTurn[]): Item[] {
  const items: Item[] = [];
  const byCall = new Map<string, { kind: "tool" } & ToolBlock>();
  let current: Message | null = null;
  for (const t of turns) {
    if (t.role === "tool") {
      const b = byCall.get(t.tool_call_id ?? "");
      if (b) {
        b.result = t.content ?? "";
        b.end = t.at_ms;
        b.metadata = t.metadata;
        if (t.ui?.length) b.ui = t.ui;
      }
      // **The notes received during the turn** (28 November 2026): the host delivered them at the head of this result;
      // the thread shows them here, and the answer goes on below them.
      const notes = (t.metadata as { received_during_turn?: { text?: string }[] } | undefined)?.received_during_turn;
      if (Array.isArray(notes) && notes.length) {
        for (const n of notes) items.push(message("user", String(n.text ?? ""), { during: true }));
        current = null;
      }
      continue;
    }
    // **The host's instruction of a teammate's step** (D3b, 30 November 2026): the host says it wrote it (`origin`);
    // folded under its own name, never shown as the person's message.
    if (t.role === "user" && (t.metadata as { origin?: string } | undefined)?.origin === "host_instruction") {
      current = null;
      items.push({ kind: "host_instruction", text: t.content ?? "" });
      continue;
    }
    if (t.role === "user") {
      current = null;
      const during = (t.metadata as { received_during_turn?: unknown } | undefined)?.received_during_turn === true;
      items.push(message("user", t.content ?? "", during ? { during: true } : {}));
      continue;
    }
    if (t.role !== "assistant") continue;
    if (!current) {
      current = message("assistant", "");
      items.push(current);
    }
    current.parts = appendText(current.parts, t.content ?? "");
    for (const c of t.tool_calls ?? []) {
      const b = { kind: "tool" as const, id: c.id, name: c.name, args: c.arguments, at: c.at_ms };
      byCall.set(c.id, b);
      current.parts.push(b);
    }
  }
  return items.filter((i) => i.kind !== "message" || i.parts.length);
}

/// L'heure d'un appel et sa durée, quand on les sait.
/// **An index not ready, said in clear under its tool** (c7's night task, 20 November 2026): the answer's `index`
/// (recherche's field), carried by the receipt's `metadata`. The text's and the vectors' estimates, the files behind,
/// the vectors due, or why the vectors are not there; the tool itself is not refused.
type EtatIndex = { ready?: boolean; eta_s?: number | null; text_eta_s?: number | null; vectors_eta_s?: number | null; pending_files?: number; vectors_due?: number; vectors_unavailable?: string; indexing?: boolean };
function IndexPasPret({ metadata }: { metadata: unknown }) {
  const index = (metadata as { index?: EtatIndex } | undefined)?.index;
  if (!index || index.ready !== false) return null;
  const duree = (s: number | null | undefined) => (typeof s === "number" ? `environ ${s} s` : "durée inconnue");
  const parts: string[] = [];
  if (index.indexing) parts.push("l'index s'écrit en ce moment");
  else if ("text_eta_s" in index || "vectors_eta_s" in index) {
    parts.push(`texte : ${index.text_eta_s === 0 ? "prêt" : duree(index.text_eta_s)}`);
    if (index.vectors_unavailable) parts.push(`vecteurs indisponibles : ${index.vectors_unavailable}`);
    else parts.push(`vecteurs : ${duree(index.vectors_eta_s)}${typeof index.vectors_due === "number" ? ` (${index.vectors_due} morceaux dus)` : ""}`);
  } else parts.push(duree(index.eta_s));
  if (typeof index.pending_files === "number" && index.pending_files > 0) parts.push(`${index.pending_files} fichier${index.pending_files > 1 ? "s" : ""} en retard`);
  if (index.vectors_unavailable && !parts.some((p) => p.startsWith("vecteurs indisponibles"))) parts.push(`vecteurs indisponibles : ${index.vectors_unavailable}`);
  return (
    <p className="index-pas-pret text-xs text-muted-foreground -mt-2 mb-3" role="status">
      index pas prêt — {parts.join(" · ")}.
    </p>
  );
}

function when(t: ToolBlock): string {
  if (t.at === undefined) return "";
  const at = new Date(t.at).toLocaleTimeString();
  return t.end !== undefined ? `${at} · ${t.end - t.at} ms` : at;
}

/// Les jetons lisibles : 12 345 → « 12,3 k ».
const tokens = (n: number | null | undefined) =>
  n == null ? "?" : n >= 1_000_000 ? `${(n / 1_000_000).toFixed(1).replace(/\.0$/, "")} M` : n >= 1000 ? `${(n / 1000).toFixed(1).replace(/\.0$/, "")} k` : String(n);
/// Un nombre entier, ses milliers séparés par une espace (le survol de la jauge).
const entier = (n: number) => String(Math.round(n)).replace(/\B(?=(\d{3})+(?!\d))/g, " ");
/// **Le pourcentage de la jauge** (Lucie, 8 novembre 2026 : « ni le pourcentage ») : une
/// décimale sous 10 %, aucune au-delà, et « < 0,1 % » plutôt qu'un zéro qui mentirait.
const pourcent = (r: number) => {
  const p = r * 100;
  if (p > 0 && p < 0.1) return "< 0,1 %";
  return `${(p < 10 ? p.toFixed(1) : p.toFixed(0)).replace(".", ",")} %`;
};

/// Une ligne de la barre des runs à rôle : l'archiviste, la compaction…
type RoleRun = { run: string; role: string; what: string; at?: number; state: "en cours" | "fini" | "en erreur" | "inconnu" };
/// Ce qu'une conversation de la barre montre sous son nom.
type Recap = { context?: ChatContext; model?: string | null; writes?: MemoryWrite[]; writesWhy?: string | null; usage?: ChatUsage };

/// **L'usage du modèle** sous la jauge (liste de Lucie, 8 novembre 2026) : les
/// jetons du dernier tour et de la conversation, lus au journal de l'hôte.
function Usage({ usage }: { usage?: ChatUsage }) {
  if (!usage || !usage.tours) return null;
  const t = usage.tour ?? {};
  const s = usage.session ?? {};
  const n = (m: Record<string, number>, k: string) => m[k] ?? 0;
  const ligne = (m: Record<string, number>) =>
    `${tokens(n(m, "input_tokens") + n(m, "cached_input_tokens"))} entrée${n(m, "cached_input_tokens") ? ` (${tokens(n(m, "cached_input_tokens"))} cache)` : ""} · ${tokens(n(m, "output_tokens"))} sortie${n(m, "reasoning_tokens") ? ` (${tokens(n(m, "reasoning_tokens"))} réflexion)` : ""}`;
  return (
    <div
      className="usage-jetons pl-6 pr-1 mb-1 text-[11px] text-muted-foreground flex flex-col"
      data-tour-input={n(t, "input_tokens")}
      data-tour-output={n(t, "output_tokens")}
      data-session-input={n(s, "input_tokens")}
      data-session-output={n(s, "output_tokens")}
    >
      <span className="tour">tour : {ligne(t)}</span>
      {/* « récents » : les tours lus au journal (au plus `lus_max`), la conversation
          n'ayant ni début ni remise à zéro enregistrés (relecture d'everything declarative). */}
      <span className="session">
        récents ({usage.tours} tour{usage.tours > 1 ? "s" : ""}) : {ligne(s)}
      </span>
    </div>
  );
}

/// **Le récapitulatif d'une conversation** : ses tours, ses jetons, ses fiches
/// écrites ; le bouton déplie les fiches — déplié d'emblée pour la conversation
/// ouverte, comme l'étaient ses fiches.
function Recapitulatif({ recap, memory, courante }: { recap?: Recap; memory: boolean; courante: boolean }) {
  const [ouvert, setOuvert] = useState(courante);
  const fiches = recap?.writes?.length ?? 0;
  const tours = recap?.usage?.tours ?? 0;
  const s = recap?.usage?.session ?? {};
  const jetons = (s["input_tokens"] ?? 0) + (s["cached_input_tokens"] ?? 0) + (s["output_tokens"] ?? 0);
  return (
    <div className="recap pl-6 pr-1 mb-2 text-[11px] text-muted-foreground" data-ouvert={ouvert ? "oui" : "non"}>
      <button type="button" className="flex items-center gap-1 hover:text-foreground" onClick={() => setOuvert((o) => !o)} aria-expanded={ouvert}>
        {ouvert ? <ChevronDown className="size-3" /> : <ChevronRight className="size-3" />}
        <span>
          {tours} tour{tours > 1 ? "s" : ""} · {tokens(jetons)} jetons{memory ? "" : ` · ${fiches} fiche${fiches > 1 ? "s" : ""} écrite${fiches > 1 ? "s" : ""}`}
        </span>
      </button>
      {ouvert && !memory ? <Writes writes={recap?.writes} why={recap?.writesWhy} open={true} /> : null}
    </div>
  );
}

/// Le thème de la page, suivi sur `<html data-theme>` (les boutons de l'en-tête le changent).
function useThemeDeLaPage(): string {
  const [t, setT] = useState(() => document.documentElement.dataset.theme ?? "");
  useEffect(() => {
    const o = new MutationObserver(() => setT(document.documentElement.dataset.theme ?? ""));
    o.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => o.disconnect();
  }, []);
  return t;
}

/// **L'invocation** (le « Daemon Code Summoning » du terminal, Lucie, 7 novembre 2026) :
/// sous un thème du dossier commun seulement (daemon, forêt…), son animation « réfléchit »
/// tourne pendant que le modèle réfléchit (du départ d'un appel au premier jeton ou au premier
/// outil) ; ailleurs la page reste sobre. Sous `prefers-reduced-motion`, l'image reste fixe.
function Invocation({ actif }: { actif: boolean }) {
  const theme = useThemeDeLaPage();
  const [lue, setLue] = useState<{ theme: string; anim: ThemeAnimation | null } | null>(null);
  const [n, setN] = useState(0);
  const montre = actif && theme !== "" && theme !== "light" && theme !== "dark";
  const anim = lue?.theme === theme ? lue.anim : null;
  useEffect(() => {
    if (!montre || lue?.theme === theme) return;
    fileTheme(theme)
      .then((t) => setLue({ theme, anim: t.animations.reflechit ?? null }))
      .catch((e: Error) => console.warn(`[thème] ${e.message}`));
  }, [montre, theme, lue]);
  useEffect(() => {
    if (!montre || !anim || window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
    const h = window.setInterval(() => setN((k) => k + 1), Math.max(anim.ms, 50));
    return () => window.clearInterval(h);
  }, [montre, anim]);
  if (!montre || !anim) return null;
  return (
    <div className="px-6 py-1 text-sm">
      <span id="invocation" data-anim="reflechit" aria-hidden>
        {imageDe(anim, n)}
      </span>
      <span className="sr-only">le modèle réfléchit</span>
    </div>
  );
}

/// **La jauge du contexte** : le dernier appel au modèle sur le maximum du modèle
/// déclaré ; « inconnu » quand l'un manque, jamais une valeur codée en dur. L'échelle est
/// linéaire, sans plafond inventé ; sous un modèle d'un million de jetons, quelques lectures
/// font moins de 1 % : le pourcentage l'écrit, et la barre garde quelques pixels dès qu'il y a
/// un compte. Elle suit chaque appel au modèle du tour (`LlmCall` sur le flux).
function Gauge({ context, model, counters }: { context?: ChatContext; model?: string | null; counters?: string }) {
  const used = context?.used ?? null;
  const max = context?.max ?? null;
  const ratio = used != null && max ? Math.min(1, used / max) : null;
  const survol =
    used == null
      ? "aucun appel au modèle encore"
      : `${entier(used)} jetons au dernier appel au modèle${max ? ` sur ${entier(max)} (plafond du modèle)` : " (plafond du modèle inconnu)"}${context?.at ? ` · ${new Date(context.at).toLocaleTimeString()}` : ""}`;
  // **Ce qui pèse** (le lot de la jauge, 9 et 14 novembre 2026) : la part de chaque sorte dans le
  // total, estimée par l'hôte ; le survol le dit, plus gros d'abord.
  const parts = context?.parts ?? null;
  const detail = parts && used
    ? ([["instructions", parts.instructions], ["outils", parts.outils], ["historique", parts.historique], ["résultats d'outils", parts.resultats]] as const)
        .slice()
        .sort((a, b) => b[1] - a[1])
        .map(([nom, n]) => `${nom} ${entier(n)} (${pourcent(n / used)})`)
        .join(" · ")
    : null;
  const titre = detail ? `${survol}\nce qui pèse, estimé au prorata des caractères : ${detail}` : survol;
  return (
    <div className="usage mt-1 mb-2 pl-6 pr-1 text-[11px] text-muted-foreground" data-used={used ?? ""} data-max={max ?? ""} data-parts={parts ? JSON.stringify(parts) : undefined} title={titre}>
      <div className="h-1.5 rounded bg-sidebar-accent overflow-hidden" role="meter" aria-label="contexte utilisé" aria-valuemin={0} aria-valuemax={max ?? undefined} aria-valuenow={used ?? undefined}>
        <div className="h-full bg-primary" style={{ width: ratio ? `max(3px, ${(ratio * 100).toFixed(2)}%)` : "0" }} />
      </div>
      <div className="flex justify-between gap-2 mt-0.5">
        <span className="contexte">
          {used == null ? "contexte : pas encore de tour" : `contexte ${tokens(used)} / ${max ? tokens(max) : "inconnu"}${ratio != null ? ` · ${pourcent(ratio)}` : ""}`}
        </span>
        {model ? <span className="truncate">{model}</span> : null}
      </div>
      {counters ? <div id="chat-conso" className="break-words">{counters}</div> : null}
    </div>
  );
}

/// **Les fiches écrites pendant la conversation**, repliées sauf pour la
/// conversation de la page : le nom (que `get_fiche` lit), ce qui a été écrit,
/// l'heure.
function Writes({ writes, why, open }: { writes?: MemoryWrite[]; why?: string | null; open: boolean }) {
  const list = writes ?? [];
  return (
    <details className="fiches-ecrites pl-6 mb-2 text-[11px] text-muted-foreground" open={open || undefined}>
      <summary className="cursor-pointer">fiches écrites ({list.length})</summary>
      {list.length ? (
        <ul className="mt-1 flex flex-col gap-0.5">
          {list.map((w, k) => (
            <li key={k} className="fiche-ecrite flex justify-between gap-2" data-fiche={w.fiche} data-run={w.run}>
              <span className="truncate font-mono" title={`get_fiche « ${w.fiche} »`}>
                {w.fiche}
              </span>
              <span className="shrink-0">
                {w.kind === "apport" ? (w.section ? w.section : "apport") : "fiche"}
                {w.at_ms ? ` · ${new Date(w.at_ms).toLocaleTimeString()}` : ""}
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="mt-1 pourquoi">{why ?? "aucune pour l'instant"}</p>
      )}
      {list.length && why ? <p className="mt-1 pourquoi">{why}</p> : null}
      <p className="mt-1 italic">les écritures de l'agent lui-même arrivent avec M7 de la mémoire longue</p>
    </details>
  );
}

/** What the host says a turn waits for (`Waiting {cause, what, since_ms, wait_ms?}`), until `Resumed`. */
type Attente = { cause: string; what: string; depuis: number; fenetre?: number };

/** The status while a turn waits: the tool and the time it has waited, or the model and when it resumes. */
function texteDAttente(a: Attente, maintenant: number): string {
  const ecoule = Math.max(0, maintenant - a.depuis);
  if (a.cause === "model") {
    return a.fenetre !== undefined
      ? `${a.what} attend le fournisseur… (reprise dans ${Math.ceil(Math.max(0, a.fenetre - ecoule) / 1000)} s)`
      : `${a.what} attend le fournisseur… (${Math.floor(ecoule / 1000)} s)`;
  }
  return `${a.what} attend… (${Math.floor(ecoule / 1000)} s)`;
}

/** **Where the task is, read from its mailbox** (the trial of 23 November 2026: the chat stopped on « le travail s'y
 * poursuit », the end lived only in the task). Running, waiting for an answer, or over with the agent's last report. */
type TaskEnd = { state: "running" | "waiting" | "over" | "unknown"; report: string | null; notices: Notice[] };
function taskEnd(mailbox: { from?: string; kind?: string; text?: string; link?: string | null; at?: number | string }[], running: boolean, waiting: unknown): TaskEnd {
  // The notices of the task, in their order: an action done for the user, shown apart from the report.
  const notices = mailbox.filter((l) => l.kind === "notice" && (l.text ?? "").trim() !== "");
  const ended = mailbox.some((l) => l.kind === "ended");
  const reports = mailbox.filter((l) => l.from === "teammate" && l.kind === "report" && (l.text ?? "").trim() !== "");
  const report = reports.length ? reports[reports.length - 1].text ?? null : null;
  if (waiting) return { state: "waiting", report, notices };
  if (ended && !running) return { state: "over", report, notices };
  return { state: running || !ended ? "running" : "unknown", report, notices };
}

/** The task's state under the line that sends the request there, followed until it is over. */
function TaskProgress({ chatId, m }: { chatId: string; m: MovedToTask }) {
  const [end, setEnd] = useState<TaskEnd | null>(null);
  useEffect(() => {
    let stop = false;
    let timer: number | undefined;
    const read = async () => {
      try {
        const r = await (await fetch(`/ide/teammate?${new URLSearchParams({ backend: chatId, task: m.task })}`)).json();
        if (stop) return;
        if (r.ok) {
          const e = taskEnd(r.result.mailbox ?? [], !!r.result.running, r.result.waiting);
          setEnd(e);
          if (e.state === "over") return;
        }
      } catch {
        /* the next read says it */
      }
      if (!stop) timer = window.setTimeout(read, 3000);
    };
    read();
    return () => {
      stop = true;
      if (timer) window.clearTimeout(timer);
    };
  }, [chatId, m.task]);
  if (!end) return null;
  return (
    <div className="task-report my-2 text-sm" data-state={end.state}>
      {end.notices.map((n, k) => (
        <NoticeCard key={k} notice={n} />
      ))}
      {end.state === "running" ? (
        <p className="text-muted-foreground">L'agent y travaille…</p>
      ) : end.state === "waiting" ? (
        <p>
          L'agent attend ta réponse : <a href={m.link} className="underline">ouvrir la tâche</a>.
        </p>
      ) : end.state === "over" ? (
        <>
          <p className="font-medium">C'est fini.</p>
          {end.report ? <div className="body markdown hive-prose break-words" dangerouslySetInnerHTML={{ __html: renderMarkdown(end.report, chatId) }} /> : null}
        </>
      ) : null}
    </div>
  );
}

/** **A request for code moved to its task** (`open_code_task`, 22 November 2026): the tool's result, read. */
type MovedToTask = { kind: "moved_to_task"; task: string; backend?: string; branch?: string; link: string; request?: string };
function movedToTask(p: Part): MovedToTask | null {
  if (p.kind !== "tool" || p.name !== "open_code_task" || !p.result) return null;
  try {
    const v = JSON.parse(p.result) as MovedToTask;
    return v?.kind === "moved_to_task" && typeof v.link === "string" && typeof v.task === "string" ? v : null;
  } catch {
    return null;
  }
}

/** **The welcome of an empty chat** (Lucie, 22 November 2026, « ça me sert à quoi ? »): in a project, what was opened
 * (`?ouvert=cree|dossier|git`, set by « Ouvrir un dossier ») and what the agent can do here. */
function Welcome({ id, state }: { id: string; state: HostState }) {
  const b = state.backends.find((x) => x.id === id);
  if (!b?.repo) return <p className="empty text-muted-foreground mt-[12vh]">Une question, une recherche, une idée à explorer.</p>;
  const name = displayName(b);
  const ouvert = new URLSearchParams(location.search).get("ouvert");
  const what =
    ouvert === "cree"
      ? `${name} : dossier créé, git init fait (aucun distant, rien de poussé), ouvert.`
      : ouvert === "dossier"
        ? `${name} : dossier ouvert.`
        : ouvert === "git"
          ? `${name} : dépôt git ouvert.`
          : `${name} est ouvert.`;
  return (
    <div className="empty chat-accueil text-muted-foreground mt-[12vh] space-y-2">
      <p className="text-foreground font-medium">{what}</p>
      <p>Je suis prêt. Ici, je peux lire et chercher dans le projet, t'expliquer le code, modifier des fichiers et lancer des commandes ; je te demande ton accord avant ce qui sort du dossier.</p>
    </div>
  );
}

export function Chat({ id, state }: { id: string; state: HostState }) {
  const backend = state.backends.find((b) => b.id === id);
  // Le rag de chaque dépôt, tel que l'état de l'hôte le tient (les cartes relues s'en servent).
  const ragDesDepots = new Map<string, Rag>();
  for (const s of [...(state.chat_sessions ?? []).flatMap((c) => c.spaces), ...(state.tasks ?? []).flatMap((t) => t.spaces), ...(state.available_repos ?? [])]) ragDesDepots.set(s.backend, s.rag);
  const [chat, setChat] = useState<ChatState | null>(null);
  // **The agent ready** (22 November 2026): the input takes the focus as soon as the chat is on.
  useEffect(() => {
    if (chat?.on) input.current?.focus();
  }, [chat?.on]);
  const [items, setItems] = useState<Item[]>([]);
  // **The page follows the request to its task** (22 November 2026): a `moved_to_task` that arrives while the page is
  // open (not one read back from the history) takes the page to the task, once.
  const seenMoves = useRef<Set<string> | null>(null);
  useEffect(() => {
    const moves = items.flatMap((it) => (it.kind === "message" ? it.parts.flatMap((p) => (p.kind === "tool" && movedToTask(p) ? [{ id: p.id, m: movedToTask(p)! }] : [])) : []));
    if (seenMoves.current === null) {
      if (items.length) seenMoves.current = new Set(moves.map((x) => x.id));
      return;
    }
    const fresh = moves.find((x) => !seenMoves.current!.has(x.id));
    if (fresh) {
      seenMoves.current.add(fresh.id);
      location.assign(fresh.m.link);
    }
  }, [items]);
  const [status, setStatus] = useState("Prêt");
  const [busy, setBusy] = useState(false);
  // Les runs de réaction du dépôt en cours (la réindexation d'une montre) : à leur fin, les
  // symboles cités se redemandent sur l'index à jour.
  const reactionsEnCours = useRef(new Set<string>());
  // Le modèle réfléchit : de l'envoi (ou d'un résultat d'outil) au premier jeton ou outil.
  const [pense, setPense] = useState(false);
  const [run, setRun] = useState<string | null>(null);
  const [consumed, setConsumed] = useState("");
  const [recaps, setRecaps] = useState<Record<string, Recap>>({});
  // Une coloration de l'hôte arrivée (coloration B) : les blocs se rendent de nouveau.
  const [, setColoriage] = useState(0);
  useEffect(() => onHostHighlight(() => setColoriage((n) => n + 1)), []);
  const [roleRuns, setRoleRuns] = useState<RoleRun[]>([]);
  // La saisie n'est pas contrôlée par React : un témoin (ou une saisie
  // automatique du navigateur) pose la valeur par le DOM, et `send` la lit là.
  const input = useRef<HTMLTextAreaElement>(null);
  const messages = useRef<HTMLElement>(null);
  // The sentences this page sent during a turn (their `NoteReceived` is not shown twice), and whether the page's own
  // turn received one (its end then rereads the whole thread, the notes in their place).
  const notesSent = useRef(new Set<string>());
  const notesInTheTurn = useRef(false);
  const runRef = useRef<string | null>(null);
  // **What the turn waits for, as the host says it** (`Waiting` then `Resumed`, 19 Nov. 2026): the
  // status names it, counted by a local timer — the page asks the host nothing for it.
  const [attente, setAttente] = useState<Attente | null>(null);
  const [maintenant, setMaintenant] = useState(() => Date.now());
  useEffect(() => {
    if (!attente) return;
    setMaintenant(Date.now());
    const t = setInterval(() => setMaintenant(Date.now()), 1000);
    return () => clearInterval(t);
  }, [attente]);
  // Un tour envoyé par cette page ; un tour venu d'ailleurs (relancé par la carte d'accord,
  // lot 7 de l'atelier) se suit par le flux et se relit à sa fin.
  const envoiDeLaPage = useRef(false);
  // **The epoch of the turns** (ticket of 7 November 2026): it moves when the page sends a turn and when that turn
  // ends. A read of the chat applies its state only if no turn moved since it left: a read that left before a turn
  // and lands after it would put back a screen without that turn.
  const epoqueDesTours = useRef(0);
  // **The text a window joined in flight** (the IDE in several windows, 19 Nov. 2026): the run and the last token the
  // worker had counted; a token at or below it is already in the bubble.
  const dejaRepris = useRef<{ run: string; seq: number } | null>(null);
  // The tokens this window received of a run before the worker's answer: those past the worker's text follow it.
  const recus = useRef<{ run: string; jetons: { seq: number; text: string }[] } | null>(null);
  // **Les runs que la page sait finis** (la bulle fantôme, relevée par everything declarative le
  // 13 novembre 2026) : sous charge, le RunStarted d'un tour envoyé d'ici peut arriver après la
  // réponse de son POST ; pris pour un tour venu d'ailleurs, il ouvrait une bulle que rien ne
  // fermait. Un RunStarted d'un run fini est ignoré.
  const runsFinis = useRef(new Set<string>());
  runRef.current = run;
  // **Le défilement** (tickets « le chat saute au scroll », « déplier un outil
  // déplace le scroll ») : c'est l'état du dernier défilement de la personne qui
  // décide. Collée en bas (à moins de 40 px), la liste suit le flux, sans
  // animation ; remontée, elle ne bouge plus. Seul un événement du flux ou un
  // envoi demande de suivre (`follow`) ; déplier un outil ne recolle jamais.
  // The magnet (30 November 2026, Lucie): the same as a task's thread's — 80 px, and the « nouveaux messages » pill.
  const magnet = useMagnet(messages, false);
  const stuck = magnet.near;
  const follow = useRef(false);

  // **Toutes les conversations de l'hôte** (Lucie, 7 novembre 2026) : chaque
  // backend ouvert, et celui de la page même s'il ne l'est pas encore.
  const backendsHere: Backend[] = state.backends.filter((b) => b.open || b.id === id);

  /// Le récapitulatif d'une conversation, et ses tâches à rôle fusionnées.
  const lireRecap = (bid: string) =>
    fetchChat(bid)
      .then((c) => {
        // Les tâches à rôle finies, lues à l'état : un rechargement les retrouve.
        const lues: RoleRun[] = (c.role_runs ?? []).map((r) => ({ run: r.run, role: r.role, what: r.tool ?? r.reaction ?? "", at: r.at_ms ?? undefined, state: r.state === "échec" ? "en erreur" : r.state === "inconnu" ? "inconnu" : "fini" }));
        if (lues.length)
          setRoleRuns((cur) => {
            const vus = new Set(cur.map((x) => x.run));
            return [...cur, ...lues.filter((x) => !vus.has(x.run))].sort((a, b) => (b.at ?? 0) - (a.at ?? 0)).slice(0, 12);
          });
        return [bid, { context: c.context, model: c.model, writes: c.memory_writes, writesWhy: c.memory_writes_why, usage: c.usage }] as const;
      })
      .catch(() => [bid, {} as Recap] as const);
  // La jauge de chaque conversation de la barre : son propre état du chat.
  const reloadRecaps = () =>
    Promise.all(backendsHere.map((b) => lireRecap(b.id))).then((all) => {
      const m: Record<string, Recap> = Object.fromEntries(all);
      setRecaps(m);
      return m;
    });

  // L'état du chat, à l'ouverture et à chaque réouverture du flux : un tour parti
  // avant (page rechargée, flux coupé puis repris) a publié son run.
  const reload = async () => {
    const depart = epoqueDesTours.current;
    const s = await fetchChat(id);
    // **A witness's gate** (ticket of 7 November 2026, « le témoin du chat dans la page rougit à la première
    // exécution après un bâti »): the state read, then held until the witness lets it go, as a cold page under load
    // answers late. Set by the witnesses only, through `window.__ide.relectureRetenue` (a promise).
    const retenue = (window as unknown as { __ide?: { relectureRetenue?: Promise<unknown> } }).__ide?.relectureRetenue;
    if (retenue) await retenue;
    // The witnesses' count of reads that landed, applied or set aside (ED's review: an order, not a delay).
    const compter = () => {
      const w = window as unknown as { __ide?: { relecturesAppliquees?: number } };
      if (w.__ide) w.__ide.relecturesAppliquees = (w.__ide.relecturesAppliquees ?? 0) + 1;
    };
    if (epoqueDesTours.current !== depart) {
      // A turn moved meanwhile: its own end set the screen from the session; this state is older.
      reloadRecaps();
      compter();
      return;
    }
    toursRef.current = s.turns;
    setChat(s);
    follow.current = true;
    setItems((cur) => (cur.some((i) => i.kind === "message" && i.live) ? cur : fromTurns(s.turns)));
    if (s.run) {
      const run = s.run;
      setRun(run);
      setBusy(true);
      // A turn in flight, opened in this window after it started: its text so far, from the shared worker.
      // The worker's answer can come before the next render, while `runRef` still holds the run of before: the update
      // itself picks the live bubble of this run (the functional updates apply in order, after the one that gives
      // the bubble its run).
      // The joined text goes before the tools that came live (ED's review): « words, tool, words » of the turn is
      // not rebuilt here; the turn's end puts back the session's order.
      tourEnVol(run).then((t) => {
        if (!t) return;
        dejaRepris.current = { run, seq: t.seq };
        const apres = recus.current?.run === run ? recus.current.jetons.filter((j) => j.seq > t.seq).map((j) => j.text).join("") : "";
        // Joined: what follows comes by the stream, past `dejaRepris`; the received tokens are no longer needed.
        recus.current = null;
        // Past the worker's bound, the gap is said, never hidden (Lucie: one must know when an information is missing).
        const texte = t.texte + (t.tronque ? " […] " : "") + apres;
        setItems((cur) => cur.map((i) => (i.kind === "message" && i.live && i.run === run ? { ...i, parts: [{ kind: "text", text: texte } as Part, ...i.parts.filter((p) => p.kind !== "text")] } : i)));
      });
      setStatus("l'agent travaille…");
      setItems((cur) => (cur.some((i) => i.kind === "message" && i.live) ? cur.map((i) => (i.kind === "message" && i.live ? { ...i, run: s.run! } : i)) : [...cur, message("assistant", "", { run: s.run!, live: true })]));
    }
    reloadRecaps();
    compter();
  };
  useEffect(() => {
    reload().catch((e: Error) => setStatus(e.message));
    const w = window as unknown as { __ide?: { flux?: EventSource; relireLeChat?: () => Promise<void> } };
    if (w.__ide) w.__ide.relireLeChat = reload;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);

  // Le flux : les jetons, les appels d'outil, les propositions du run en cours ;
  // et, de tous les backends, les runs dont l'outil ou la réaction a un rôle.
  useEffect(() => {
    const live = (f: (m: Message) => Message) => {
      follow.current = true;
      setItems((cur) => cur.map((i) => (i.kind === "message" && i.live ? f(i) : i)));
    };
    // **Le relevé des jetons** (ticket du premier jeton perdu en direct) : par
    // run, les rangs reçus du flux avant tout filtre, puis ceux que la page a
    // posés dans la bulle. Un rang 0 absent des reçus accuse le flux ; reçu mais
    // absent des posés, la page. Lu par les témoins, jamais par la page.
    const tokenLog = ((window as unknown as { __chatTokens?: TokenLog }).__chatTokens ??= { received: {}, applied: {}, missed: [] });
    return onFlux((d: FluxEvent) => {
      const ev = d.evenement ?? {};
      if (ev.kind === "Token" && typeof ev.seq === "number") (tokenLog.received[String(ev.run)] ??= []).push(ev.seq);
      // Le relais de l'hôte dit les événements qu'un débordement du bus lui a fait perdre.
      if (ev.kind === "EventsMissed") tokenLog.missed.push({ sujet: d.sujet, count: Number(ev.count ?? 0) });
      // Un événement d'un run que la page sait fini arrive en retard : l'état de fin est poussé
      // directement sur le flux de l'IDE, les événements du tour passent par le relais du bus et
      // peuvent arriver après lui. Ni bulle, ni statut, ni jauge ne bougent pour lui. Ses jetons
      // restent relevés (le relevé du flux, `__chatTokens`) : sans bulle vivante ils ne posent
      // rien, et pendant un tour suivant le filtre du run courant les arrête.
      if (ev.run !== undefined && ev.kind !== "RunFinished" && ev.kind !== "Token" && runsFinis.current.has(String(ev.run))) return;
      // **La fin du premier index d'un dépôt attaché** (Lucie, 8 novembre 2026 : « il devrait
      // avoir notif quand indexation finie ? ») : une ligne de la page dans le chat de
      // l'atelier, pas un tour (le modèle ne la voit pas).
      if (ev.kind === "RepoIndexed" && backend?.kind === "project") {
        const nom = [ev.depot, ev.branche].filter(Boolean).join(" · ") || String(ev.worktree ?? "");
        const comptes = [typeof ev.fichiers === "number" ? `${ev.fichiers} fichiers` : null, typeof ev.symboles === "number" ? `${ev.symboles} symboles` : null].filter(Boolean).join(", ");
        const duree = typeof ev.ms === "number" ? `en ${Math.max(1, Math.round(ev.ms / 1000))} s` : "";
        const text =
          ev.ok === true
            ? `index de ${nom} terminé${[comptes, duree].filter(Boolean).length ? " : " + [comptes, duree].filter(Boolean).join(", ") : ""}${ev.reste ? ` — vecteurs en dette : ${ev.reste}` : ""}`
            : `index de ${nom} en échec : ${String(ev.erreur ?? "raison inconnue")}`;
        setItems((cur) => [...cur, { kind: "info", text, cls: ev.ok === true ? "fin-d-index" : "fin-d-index echec" }]);
      }
      // **The index of a view that answered « not ready » is ready** (c7's night task, 20 November 2026): the host's
      // watch says it once; a line of the page in the chat of its backend, not a turn.
      if (ev.kind === "IndexReady" && backend && d.backend === backend.manifest) {
        setItems((cur) => [...cur, { kind: "info", text: String(ev.text ?? "l'index est prêt"), cls: "index-pret" }]);
      }
      // Le flux rouvert (page à peine chargée, flux coupé puis repris) : l'état
      // du chat se relit, avant tout filtre — ce signal n'a pas de backend.
      if (d.sujet === "flux" && ev.kind === "ouvert") {
        reload().catch(() => {});
        return;
      }
      // **Les runs à rôle** (forme de 96 et d'everything declarative) : un
      // `RunStarted` de graphe dont la cible déclare un rôle ; sa fin par `run`.
      const target = ev.target as { tool?: string; reaction?: string; role?: string } | undefined;
      if (ev.kind === "RunStarted" && ev.run_kind === "graph" && target?.role) {
        const r: RoleRun = { run: String(ev.run), role: target.role, what: target.tool ?? target.reaction ?? "", at: d.at_ms, state: "en cours" };
        setRoleRuns((cur) => [r, ...cur.filter((x) => x.run !== r.run)].slice(0, 12));
      } else if (ev.kind === "RunFinished") {
        setRoleRuns((cur) => cur.map((x) => (x.run === ev.run ? { ...x, state: ev.ok === false ? "en erreur" : "fini" } : x)));
      }
      if (!backend || d.backend !== backend.manifest) return;
      // **A message received during the turn, sent from elsewhere** (another window, the terminal): shown at once.
      if (ev.kind === "NoteReceived" && ev.backend === id) {
        const text = String(ev.text ?? "");
        if (!notesSent.current.delete(text)) {
          follow.current = true;
          setItems((cur) => [...cur, message("user", text, { during: true })]);
        }
        return;
      }
      // Un fichier du dépôt a changé : les symboles cités se redemandent (relecture d'ED) ; et
      // de nouveau à la fin de la réaction qui le réindexe — redemandés au seul changement, ils
      // liraient l'index d'avant et garderaient l'ancienne ligne cinq minutes.
      if (d.sujet === "files") forgetSymbols(id, String(ev.path ?? ev.kind ?? "files"));
      if (ev.kind === "RunStarted" && ev.run_kind === "graph" && target?.reaction) reactionsEnCours.current.add(String(ev.run));
      else if (ev.kind === "RunFinished" && reactionsEnCours.current.delete(String(ev.run))) forgetSymbols(id, `fin de la réaction ${String(ev.run)}`);
      if (ev.kind === "RunStarted" && ev.run_kind === "agent" && ev.name === `chat:${id}`) {
        if (runsFinis.current.has(String(ev.run))) return;
        // A turn from elsewhere moves the epoch too (ED's review): a read of this window that left before it would
        // put back a screen without it.
        if (!envoiDeLaPage.current) epoqueDesTours.current += 1;
        setRun(String(ev.run));
        setBusy(true);
        if (!envoiDeLaPage.current) {
          setStatus("l'agent travaille…");
          follow.current = true;
          setItems((cur) => (cur.some((i) => i.kind === "message" && i.live) ? cur : [...cur, message("assistant", "", { run: String(ev.run), live: true })]));
        }
        live((m) => ({ ...m, run: String(ev.run) }));
        return;
      }
      if (ev.run !== undefined && runRef.current && ev.run !== runRef.current) return;
      // **La jauge suit chaque appel au modèle du tour** : `prompt_tokens` du dernier appel,
      // sans attendre la fin du tour.
      if (ev.kind === "LlmCall" && runRef.current && ev.run === runRef.current && typeof ev.prompt_tokens === "number") {
        const used = ev.prompt_tokens;
        setRecaps((cur) => {
          const r = cur[id] ?? {};
          const c: ChatContext = { used: null, max: null, source: "run", at: null, ...r.context };
          // Les parts sont celles d'un appel fini : un nouveau total les rend fausses, l'hôte
          // redonne les siennes à la fin du tour.
          return { ...cur, [id]: { ...r, context: { ...c, used, at: Date.now(), parts: null } } };
        });
      }
      // L'invocation ne suit que le run du tour (relecture d'everything declarative) : le
      // bus du dépôt porte aussi le juge, l'archiviste et les réactions, et le filtre
      // ci-dessus laisse passer leurs trames tant que le RunStarted du chat n'est pas lu.
      if (runRef.current && ev.run === runRef.current) {
        if (ev.kind === "Token" || ev.kind === "ToolCallStarted" || ev.kind === "RunFinished") setPense(false);
        else if (ev.kind === "ToolCallFinished") setPense(true);
        if (ev.kind === "Waiting") {
          const since = typeof ev.since_ms === "number" ? ev.since_ms : 0;
          setAttente({ cause: String(ev.cause ?? "tool"), what: String(ev.what ?? ""), depuis: Date.now() - since, fenetre: typeof ev.wait_ms === "number" ? ev.wait_ms : undefined });
        } else if (ev.kind === "Resumed" || ev.kind === "ToolCallStarted" || ev.kind === "ToolCallFinished" || ev.kind === "RunFinished") setAttente(null);
      }
      if (ev.kind === "Token") {
        const repris = dejaRepris.current;
        if (repris && ev.run === repris.run && typeof ev.seq === "number" && ev.seq <= repris.seq) return;
        if ((!repris || repris.run !== ev.run) && typeof ev.seq === "number" && ev.run !== undefined) {
          if (recus.current?.run !== String(ev.run)) recus.current = { run: String(ev.run), jetons: [] };
          if (recus.current.jetons.length < 100_000) recus.current.jetons.push({ seq: ev.seq, text: String(ev.text ?? "") });
        }
        if (typeof ev.seq === "number") (tokenLog.applied[String(ev.run)] ??= []).push(ev.seq);
        live((m) => ({ ...m, parts: appendText(m.parts, String(ev.text ?? "")) }));
      }
      else if (ev.kind === "ToolCallStarted") {
        setStatus(String(ev.tool));
        // **A detached window of the graph follows the tools of the turn** (the IDE in several windows, slice 4): the
        // graph of the tool called, which the stream lights up — under `graphe:<backend>`, so that the window of the
        // repository does not follow the tools.
        if (fenetres().some((f) => f.role === "graphe" && f.backend === id)) {
          etatPartage.ecrire(`graphe:${id}`, { href: `/ide/code/${id}/dag/tool/${encodeURIComponent(String(ev.tool))}`, at: Date.now() });
        }
        live((m) => ({ ...m, parts: [...m.parts, { kind: "tool", id: String(ev.call_id), name: String(ev.tool), args: String(ev.arguments ?? ""), at: d.at_ms }] }));
      } else if (ev.kind === "ToolCallFinished") {
        const ok = ev.ok !== false;
        const excerpt = typeof ev.result_excerpt === "string" ? ev.result_excerpt : undefined;
        const call = String(ev.call_id);
        const finish = (m: Message): Message => ({
          ...m,
          parts: m.parts.map((p) =>
            p.kind === "tool" && p.id === call
              ? { ...p, ok, metadata: ev.metadata, result: excerpt ?? (ok ? "" : `refusé (${ev.error_kind ?? "erreur"})`), truncated: ev.truncated === true, end: p.at !== undefined && typeof ev.ms === "number" ? p.at + ev.ms : d.at_ms, ui: Array.isArray(ev.ui) ? (ev.ui as UiComposant[]) : p.ui }
              : p,
          ),
        });
        // **A late finish still lands on its card** (18 Nov 2026, under four heavy passes at
        // luciepc): when the model fails right after a tool, the turn's request can answer in
        // error before the bus delivers ToolCallFinished; the bubble is no longer live, and the
        // card stayed at « read_file… ». The live bubble first, else the last one that holds
        // this call (call ids may repeat from one turn to the next).
        follow.current = true;
        setItems((cur) => {
          const holds = (i: (typeof cur)[number]) => i.kind === "message" && i.parts.some((p) => p.kind === "tool" && p.id === call);
          let at = cur.findIndex((i) => i.kind === "message" && i.live && holds(i));
          if (at < 0) at = cur.map(holds).lastIndexOf(true);
          return at < 0 ? cur : cur.map((i, k) => (k === at && i.kind === "message" ? finish(i) : i));
        });
      } else if (ev.kind === "PropositionChanged" && ev.change === "proposed") {
        live((m) => (m.propositions.some((p) => p.id === ev.id) ? m : { ...m, propositions: [...m.propositions, { id: Number(ev.id), paths: ev.paths as string[] | undefined, accepted: ev.accepted as boolean | undefined }] }));
      } else if (ev.kind === "RunFinished" && ev.run === runRef.current) {
        epoqueDesTours.current += 1;
        runsFinis.current.add(String(ev.run));
        setRun(null);
      }
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, backend?.manifest]);

  // **The chat guides a detached window of the repository** (the IDE in several windows, slice 2): with a window of
  // the repository open for this backend, a cited file or symbol, clicked, opens there (`selection:<backend>`), and
  // the chat stays on its conversation. Without one, the link goes as before.
  useEffect(() => {
    const liste = messages.current;
    if (!liste) return;
    const clic = (e: MouseEvent) => {
      const a = (e.target as Element | null)?.closest?.("a.code-ref") as HTMLAnchorElement | null;
      if (!a || !fenetres().some((f) => f.role === "depot" && f.backend === id)) return;
      e.preventDefault();
      etatPartage.ecrire(`selection:${id}`, { href: a.getAttribute("href"), at: Date.now() });
    };
    liste.addEventListener("click", clic, true);
    return () => liste.removeEventListener("click", clic, true);
  }, [id]);

  // Recoller en bas, seulement si on le demande et si la personne y était.
  useLayoutEffect(() => {
    const m = messages.current;
    if (m && follow.current) magnet.arrived();
    follow.current = false;
  }, [items]);

  // **La fin d'un tour, poussée par l'hôte** (l'IDE par le flux, 9 novembre 2026) : l'état
  // du chat et les tours ajoutés, une fois la session reposée et l'usage écrit. La page ne
  // relit rien : la barre prend le récapitulatif, un tour venu d'ailleurs (la carte d'accord)
  // se montre entier, et un tour envoyé d'ici reçoit sa session (`etatDuTour`).
  const toursRef = useRef<ChatTurn[]>([]);
  const etatsRecus = useRef(new Map<string, ChatState>());
  const attentes = useRef(new Map<string, (s: ChatState) => void>());
  useEffect(
    () =>
      onEtat<ChatPousse>("chat", id, (p) => {
        epoqueDesTours.current += 1;
        const tours = [...toursRef.current.slice(0, p.depuis), ...p.nouveaux_tours];
        toursRef.current = tours;
        const { depuis: _d, nouveaux_tours: _n, tour: _t, fin_du_tour: fin, ...reste } = p;
        const s: ChatState = { ...reste, turns: tours };
        setChat(s);
        setRecaps((cur) => ({ ...cur, [id]: { ...cur[id], context: p.context, model: p.model, writes: p.memory_writes, writesWhy: p.memory_writes_why, usage: p.usage } }));
        const run = p.tour;
        if (run) runsFinis.current.add(run);
        if (envoiDeLaPage.current) {
          const attente = run ? attentes.current.get(run) : undefined;
          if (attente) attente(s);
          else if (run) etatsRecus.current.set(run, s);
          return;
        }
        follow.current = true;
        const relues = fromTurns(tours);
        setItems(fin.ok ? relues : [...relues, message("error", fin.erreur)]);
        setBusy(false);
        setPense(false);
        setStatus(!fin.ok ? "Erreur" : fin.arrete_par ? `arrêté ${fin.arrete_par === "ide" ? "dans l'IDE" : `par ${fin.arrete_par}`}` : "fini");
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [id],
  );
  /// L'état poussé à la fin du tour `run` de cette page ; s'il ne vient pas en 5 s (un tour
  /// arrêté sans usage au journal), la session se relit une fois.
  const etatDuTour = (run: string) =>
    new Promise<ChatState | null>((ok) => {
      const deja = etatsRecus.current.get(run);
      if (deja) {
        etatsRecus.current.delete(run);
        return ok(deja);
      }
      const t = setTimeout(() => {
        attentes.current.delete(run);
        fetchChat(id).then(ok, () => ok(null));
      }, 5000);
      attentes.current.set(run, (s) => {
        clearTimeout(t);
        attentes.current.delete(run);
        ok(s);
      });
    });

  /// **A message sent during a turn is never lost** (28 November 2026): it shows at once, marked « reçu pendant le
  /// tour », and the host gives it to the running turn (at the head of its next tool result, or as the next turn).
  const sendDuringTheTurn = async (text: string) => {
    if (input.current) input.current.value = "";
    notesSent.current.add(text);
    notesInTheTurn.current = true;
    stuck.current = true;
    follow.current = true;
    setItems((cur) => [...cur, message("user", text, { during: true })]);
    try {
      const r = await sendChat(id, text);
      // The turn ended meanwhile: the message made a turn of its own, which the stream shows.
      if (!r.received_during_turn) notesSent.current.delete(text);
    } catch (e) {
      notesSent.current.delete(text);
      setItems((cur) => [...cur, message("error", (e as Error).message)]);
    }
  };

  const send = async () => {
    const text = input.current?.value.trim() ?? "";
    if (!text || !chat?.on) return;
    if (busy) return sendDuringTheTurn(text);
    if (input.current) input.current.value = "";
    notesInTheTurn.current = false;
    envoiDeLaPage.current = true;
    epoqueDesTours.current += 1;
    setBusy(true);
    setPense(true);
    setStatus("l'agent travaille…");
    setConsumed("");
    stuck.current = true;
    follow.current = true;
    setItems((cur) => [...cur, message("user", text), message("assistant", "", { live: true })]);
    try {
      const r = await sendChat(id, text);
      if (r.run) runsFinis.current.add(r.run);
      // Le tour fini : les résultats entiers et les heures arrivent avec l'état que
      // l'hôte pousse, et se rattachent par l'appel — la bulle garde sa suite.
      const s = await etatDuTour(r.run);
      // **La session fait foi à la fin du tour** : la bulle prend la suite relue
      // (la dernière bulle d'agent de la session), résultats entiers et heures
      // compris — le flux n'a servi qu'à montrer le tour pendant qu'il se faisait.
      // Un jeton manqué en route (vu le 7 novembre sous charge : le premier jeton
      // du premier tour) ne laisse donc pas une réponse tronquée à l'écran.
      const relues = s ? fromTurns(s.turns) : [];
      const derniere = relues[relues.length - 1];
      const relue = derniere && derniere.kind === "message" && derniere.role === "assistant" ? derniere.parts : null;
      if (s) setChat(s);
      follow.current = true;
      // A turn that received notes: the thread reread whole, each note where the model read it.
      if (s && notesInTheTurn.current) {
        toursRef.current = s.turns;
        setItems(fromTurns(s.turns));
      } else setItems((cur) =>
        cur.map((i) => {
          if (i.kind !== "message" || !i.live) return i;
          let parts = relue ?? i.parts;
          if (!textOf({ ...i, parts }) && r.text) parts = appendText(parts, r.text);
          return {
            ...i,
            parts,
            live: false,
            run: r.run,
            propositions: [...i.propositions, ...r.propositions.filter((p) => !i.propositions.some((q) => q.id === p.id))],
            task: r.tache && r.fichiers?.length ? { tache: r.tache, fichiers: r.fichiers } : undefined,
          };
        }),
      );
      // The month's spending past an alert: a calm line in the thread, once per level.
      if (r.spending_notice) setItems((cur) => [...cur, { kind: "info", text: `Dépenses du mois : ${r.spending_notice}`, cls: "spending-notice" }]);
      setStatus(r.stopped_by ? `arrêté ${r.stopped_by === "ide" ? "dans l'IDE" : `par ${r.stopped_by}`}` : "fini");
      // Les compteurs du tour, un total par unité, le modèle nommé une fois.
      const byUnit = new Map<string, number>();
      for (const c of r.consumed ?? []) byUnit.set(c.unit, (byUnit.get(c.unit) ?? 0) + c.amount);
      setConsumed(byUnit.size ? [...byUnit].map(([u, n]) => `${u.replace(/_tokens$/, "")} ${tokens(n)}`).join(" · ") : "");
    } catch (e) {
      // Les outils ont pu agir avant la panne : leur trace reste dans la
      // conversation, même si la requête qui attendait le modèle échoue.
      // **The session is the truth at the end of a failed turn too** (18 Nov 2026, under load
      // at luciepc: the host kept the tool result, but the bus's ToolCallFinished and the pushed
      // end-of-turn state both came too late or were set aside — a failed request carries no
      // run — and the card stayed at « read_file… »). The host writes the session before it
      // answers: read it, then add the error.
      const erreur = (e as Error).message;
      // A model without a price: the gesture instead of the refusal (« un refus offre le geste »).
      const manque = (e as { missingPrice?: string | null }).missingPrice;
      const fin: Item = manque ? { kind: "price", slug: manque, resend: text } : message("error", erreur);
      etatsRecus.current.clear();
      const s = await fetchChat(id).catch(() => null);
      if (s) {
        setChat(s);
        toursRef.current = s.turns;
        follow.current = true;
        setItems([...fromTurns(s.turns), fin]);
      } else {
        setItems((cur) => [
          ...cur.filter((i) => !(i.kind === "message" && i.live && i.parts.length === 0))
            .map((i) => i.kind === "message" && i.live ? { ...i, live: false } : i),
          fin,
        ]);
      }
      setStatus(manque ? "un prix manque" : "Erreur");
    } finally {
      epoqueDesTours.current += 1;
      envoiDeLaPage.current = false;
      setBusy(false);
      setPense(false);
      setRun(null);
      // La barre a reçu le récapitulatif du tour avec l'état poussé : rien à relire.
    }
  };

  const stop = async () => {
    if (!run) return;
    setStatus("arrêt demandé…");
    try {
      await stopRun(id, run);
    } catch (e) {
      setStatus((e as Error).message);
    }
  };

  if (!backend) return <p className="text-destructive">conversation inconnue : {id}</p>;
  const task = backend.tache;
  const roles = [...new Set(roleRuns.map((r) => r.role))].sort((a, b) => (a === "archiviste" ? -1 : b === "archiviste" ? 1 : a.localeCompare(b)));
  return (
    <div className="chat grid md:grid-cols-[300px_1fr] flex-1 min-h-0">
      <aside className="hidden md:flex flex-col gap-1 border-r bg-sidebar text-sidebar-foreground p-4 min-h-0 overflow-auto">
        <div className="brand font-semibold tracking-tight text-lg">
          rag3weaver <span className="block text-[11px] tracking-widest text-muted-foreground uppercase">{displayName(backend)}</span>
        </div>
        <nav id="sessions" className="flex flex-col mt-4">
          <ChatSidebar
            state={state}
            id={id}
            conversation={(se) => {
              const b = state.backends.find((x) => x.id === se.id);
              const space = se.spaces[0];
              return (
                <div className="conversation" data-backend={se.id} data-kind={b?.kind ?? ""}>
                  <a
                    href={`/ide/code/${se.id}/chat`}
                    className={`block text-sm truncate rounded px-2 py-1 hover:bg-sidebar-accent ${se.id === id ? "bg-sidebar-accent active" : ""}`}
                    data-backend={se.id}
                    title={b?.kind_source === "fallback" ? "nature inconnue : le manifeste ne déclare pas `kind` (son gabarit est plus ancien) ; rangé d'après son espace de travail" : undefined}
                  >
                    <MessageSquare className="inline size-3.5 mr-1" aria-hidden />
                    {[se.name ?? (b ? displayName(b) : se.id), space?.branch].filter(Boolean).join(" · ")}
                  </a>
                  <Gauge context={recaps[se.id]?.context} model={recaps[se.id]?.model} counters={se.id === id ? consumed : undefined} />
                  <Usage usage={recaps[se.id]?.usage} />
                  <Recapitulatif recap={recaps[se.id]} memory={b?.kind === "memory"} courante={se.id === id} />
                </div>
              );
            }}
          />
        </nav>
        {roles.length ? (
          <section id="runs-a-role" className="mt-3">
            <h2 className="text-[11px] uppercase tracking-wider text-muted-foreground">Tâches de fond</h2>
            {roles.map((role) => (
              <div key={role} className="mt-1" data-role={role}>
                <div className="text-xs font-semibold">{role}</div>
                {roleRuns
                  .filter((r) => r.role === role)
                  .map((r) => (
                    <div key={r.run} className="run-a-role text-[11px] text-muted-foreground flex justify-between gap-2" data-run={r.run} data-state={r.state}>
                      <span className="truncate">{r.what}</span>
                      <span>
                        {r.state}
                        {r.at ? ` · ${new Date(r.at).toLocaleTimeString()}` : ""}
                      </span>
                    </div>
                  ))}
              </div>
            ))}
          </section>
        ) : null}
        <p className="hint text-xs text-muted-foreground mt-auto pt-3">
          {task ? "Une tâche : l'agent écrit sur sa branche ; la relecture et la fusion sont dans les tâches." : "L'agent propose ; vous appliquez ou rejetez dans les propositions."}
        </p>
      </aside>
      <main className="flex flex-col min-h-0 min-w-0">
        <div className="px-6 pt-2">
          <Breadcrumb state={state} id={id} />
        </div>
        <header className="flex items-center justify-between gap-3 px-6 py-3 border-b">
          <div className="min-w-0">
            <h1 id="name" className="text-base font-semibold truncate">
              {task ? `Chat de la tâche ${task.nom} · ${task.branche}` : `Chat · ${displayName(backend)}`}
            </h1>
            <p id="model" className="text-xs text-muted-foreground">{chat ? (chat.on ? `modèle : ${chat.model}` : `chat éteint : ${chat.why}`) : "Connexion…"}</p>
          </div>
          <nav className="flex items-center gap-3 text-xs">
            {task ? (
              <a href={`/ide/code/${task.parent}/taches/${encodeURIComponent(task.nom)}`} className="inline-flex items-center gap-1 hover:underline" data-relecture>
                <FileDiff className="size-3.5" /> relecture
              </a>
            ) : null}
            <a href={`/ide/code/${id}/bilans`} className="inline-flex items-center gap-1 hover:underline" data-bilans>
              <Scale className="size-3.5" /> bilans
            </a>
            {/* The IDE in several windows, slice 3: the repository in a window of its own, that this chat guides. */}
            <a id="detacher-depot" href={`/ide/code/${id}/arbre?fenetre=depot`} target="_blank" rel="noopener" className="inline-flex items-center gap-1 hover:underline" title="ouvrir le dépôt dans une fenêtre à côté : les fichiers cités ici s'y ouvrent">
              <ExternalLink className="size-3.5" /> dépôt à côté
            </a>
            {/* Slice 4 (ED's review): the graph in a window of its own, that follows the tools of this chat's turns. */}
            <a id="detacher-graphe" href={`/ide/code/${id}/dag?fenetre=graphe`} target="_blank" rel="noopener" className="inline-flex items-center gap-1 hover:underline" title="ouvrir le graphe dans une fenêtre à côté : il montre l'outil que le tour appelle">
              <ExternalLink className="size-3.5" /> graphe à côté
            </a>
            <span id="status" role="status" className="text-primary">
              {attente ? texteDAttente(attente, maintenant) : status}
            </span>
          </nav>
        </header>
        <div className="relative flex min-h-0 flex-1 flex-col">
        <section
          id="messages"
          ref={messages}
          aria-label="Conversation"
          aria-live="polite"
          className="flex-1 min-h-0 overflow-auto px-6 py-6"
          onScroll={magnet.onScroll}
        >
          {items.length ? null : <Welcome id={id} state={state} />}
          <RagDesDepots.Provider value={ragDesDepots}>
          {items.map((it, k) =>
            it.kind === "host_instruction" ? (
              <details key={k} className="consigne-de-l-hote my-2 rounded-md border border-dashed px-3 py-1.5 text-xs text-muted-foreground" data-host-instruction>
                <summary className="cursor-pointer">{THREAD.host_instruction}</summary>
                <pre className="mt-2 whitespace-pre-wrap font-mono text-[11px]">{it.text}</pre>
              </details>
            ) : it.kind === "info" ? (
              <p key={k} className={`text-xs text-muted-foreground ${it.cls ?? ""}`}>{it.text}</p>
            ) : it.kind === "price" ? (
              <PriceCard
                key={k}
                slug={it.slug}
                onWritten={() => {
                  // The price written, the message refused goes again by itself.
                  setItems((cur) => cur.filter((x) => x !== it));
                  if (input.current) input.current.value = it.resend;
                  void send();
                }}
              />
            ) : (
              <article key={k} className={`message ${it.role} ${it.live ? "en-cours" : ""} mb-7`} data-role={it.role} data-run={it.run}>
                <div className={`role text-xs font-semibold mb-1.5 ${it.role === "user" ? "text-blue-400" : it.role === "error" ? "text-destructive" : "text-primary"}`}>
                  {it.role === "user" ? "Vous" : it.role === "error" ? "Erreur" : "Agent"}
                  {it.during ? <span className="recu-pendant-le-tour ml-2 font-normal text-muted-foreground">· reçu pendant le tour</span> : null}
                </div>
                {it.live && !it.parts.length ? <div className="body whitespace-pre-wrap break-words" /> : null}
                {it.parts.map((p, n) => {
                  const contexte = p.kind === "tool" ? toolContext(p.args, p.metadata, id) : { id };
                  return p.kind === "text" ? (
                    it.role === "assistant" && !it.live ? (
                      <div key={n} className="body markdown hive-prose break-words" dangerouslySetInnerHTML={{ __html: renderMarkdown(p.text, id) }} />
                    ) : (
                      <div key={n} className="body whitespace-pre-wrap break-words">{withInlineCode(p.text, id)}</div>
                    )
                  ) : movedToTask(p) ? (
                    <div key={p.id} className="moved-to-task my-3 text-sm">
                      → Ta demande continue dans la tâche <a href={movedToTask(p)!.link} className="font-medium underline">{movedToTask(p)!.task}</a>
                      {movedToTask(p)!.branch ? <span className="text-muted-foreground"> (branche {movedToTask(p)!.branch})</span> : null}.
                      <TaskProgress chatId={id} m={movedToTask(p)!} />
                    </div>
                  ) : (
                    <Fragment key={p.id}>
                    <details className="outil border rounded-lg px-3.5 py-2.5 my-3 text-[13px] text-muted-foreground" data-outil={p.name} data-appel={p.id} data-ok={p.ok === undefined ? undefined : String(p.ok)}>
                      <summary className="cursor-pointer text-foreground/80">
                        {p.name}
                        {p.result === undefined ? "…" : p.ok === false ? " : refusé" : ""}
                        <span className="heure text-[11px] text-muted-foreground ml-2">{when(p)}</span>
                      </summary>
                      <div className="text-xs mt-2">
                        <div className="arguments font-mono whitespace-pre-wrap break-words">{p.args}</div>
                        {p.result !== undefined ? (
                          <>
                            {contexte.label ? <p className="contexte-outil text-[11px]">contexte : {contexte.label}</p> : null}
                            {contexte.id === null ? <p className="contexte-outil text-[11px]">contexte non disponible — liens inactifs</p> : null}
                            <ToolResultView text={p.result} render={(md) => renderMarkdown(md, contexte.id)} />
                            {p.truncated ? <p className="text-[11px]">… (extrait ; le résultat entier se relit à la fin du tour)</p> : null}
                          </>
                        ) : null}
                      </div>
                    </details>
                    {p.result !== undefined ? <IndexPasPret metadata={p.metadata} /> : null}
                    {contexte.id !== null ? <UiDuTour ui={p.ui} /> : null}
                    </Fragment>
                  );
                })}
                {it.propositions.map((p) => (
                  <p key={p.id} className="proposition-du-tour text-sm">
                    <a href={`/ide/code/${id}/propositions/${p.id}`} data-proposition={p.id} className="underline">
                      proposition #{p.id}
                    </a>{" "}
                    — {(p.paths ?? []).join(", ")}
                    {p.accepted === false ? " (refusée à la validation)" : ""}
                  </p>
                ))}
                {it.task ? (
                  <p className="tache-du-tour text-sm">
                    {it.task.fichiers.join(", ")} — sur la branche {it.task.tache.branche} ·{" "}
                    <a href={`/ide/code/${it.task.tache.parent}/taches/${encodeURIComponent(it.task.tache.nom)}`} data-tache={it.task.tache.nom} className="underline">
                      relire la tâche
                    </a>
                  </p>
                ) : null}
              </article>
            ),
          )}
          </RagDesDepots.Provider>
        </section>
        {magnet.pill}
        </div>
        <Invocation actif={pense && busy} />
        <form
          id="composer"
          className="w-full px-6 pb-4 pt-2 border-t"
          onSubmit={(e) => {
            e.preventDefault();
            send();
          }}
        >
          <label htmlFor="message" className="block text-xs text-muted-foreground mb-1">
            Votre message
          </label>
          <div className="flex items-end gap-2.5">
            <textarea
              id="message"
              rows={3}
              required
              // **Ready before the agent** (24 November 2026): the input takes the focus and the typing at once; only the
              // sending waits for the chat (`send` returns without clearing while it is not on).
              placeholder="Que voulez-vous explorer ?"
              ref={input}
              autoFocus
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                  e.preventDefault();
                  send();
                }
              }}
              className="flex-1 min-w-0 min-h-[90px] max-h-[250px] resize-y rounded-xl border bg-input/30 px-3.5 py-3 focus:outline focus:outline-ring"
            />
            <div className="actions flex flex-col gap-2 shrink-0">
              <Button id="stop" type="button" variant="outline" size="sm" hidden={!run} onClick={stop}>
                <Square className="size-3.5" /> Arrêter
              </Button>
              <Button id="send" type="submit" size="sm" disabled={!chat?.on}>
                {chat ? <>Envoyer <SendHorizontal className="size-3.5" /></> : "L'agent arrive…"}
              </Button>
            </div>
          </div>
          <small id="aide" className="block mt-1.5 text-[11px] text-muted-foreground whitespace-nowrap">Entrée pour envoyer · Maj + Entrée pour une nouvelle ligne</small>
        </form>
      </main>
    </div>
  );
}
