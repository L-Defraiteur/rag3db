// **L'hôte, vu de la page** : son état (`/ide/etat`), un appel d'outil (`/ide/call`)
// et le flux SSE (`/ide/flux`), ouvert une fois et partagé par les vues. Les
// points d'entrée HTTP sont ceux de l'ancienne page : rien ne change côté hôte.
export type Task = { nom: string; parent: string; branche: string };
export type Backend = {
  id: string;
  manifest: string;
  open: boolean;
  tache: Task | null;
  template_drift?: string[];
  sessions?: number;
  // Ce que les gens nomment : le dépôt git qui contient le manifeste, sa branche,
  // et ce qu'est le backend — `code` (un dépôt), `memory` (la mémoire), `project`
  // (un projet rag3weaver déclaratif sans dépôt). « backend » ne paraît pas à l'écran.
  repo?: string | null;
  branch?: string | null;
  kind?: "code" | "memory" | "project";
  // `manifest` : la nature que le gabarit déclare ; `fallback` : l'hôte l'a devinée
  // (un espace de travail, un dépôt), le manifeste ne la dit pas.
  kind_source?: "manifest" | "fallback";
  /** The folder the backend holds (its workspace root), when it declares one. */
  root?: string | null;
};

/// Le nom qu'une personne donne à ce que tient un backend : la branche d'une tâche,
/// « la mémoire », le dépôt (et sa branche), ou le nom d'un projet déclaratif.
export function displayName(b: Backend): string {
  if (b.tache) return b.tache.branche;
  if (b.kind === "memory") return "la mémoire";
  if (b.kind === "code" && b.repo) return b.branch ? `${b.repo} · ${b.branch}` : b.repo;
  // A project is named by its folder, never by its template (« atelier » means nothing to a user, 21 November 2026).
  if (b.kind === "project" && b.repo) return b.repo;
  return shortName(b.manifest).split("/").pop() || shortName(b.manifest);
}
// **La barre du chat** (modèle tranché par c7 avec Lucie, forme accordée avec
// everything declarative, page 02) : des listes à plat. Une session (un backend
// principal) tient son espace ; ses tâches (`session`) tiennent un à n espaces
// (un worktree par dépôt touché), une proposition par espace ; une sous-tâche
// dit sa tâche mère (`parent_task`).
export type Rag = { state: "indexed" | "indexing" | "absent"; percent?: number | null };
export type Space = {
  backend: string;
  repo?: string | null;
  branch?: string | null;
  path?: string | null;
  loaded: boolean;
  rag: Rag;
  proposal?: { state: "open" | "merged" | "rejected" } | null;
};
export type RunState = "running" | "waiting" | "ended" | "error";
export type ChatSession = {
  id: string;
  name?: string | null;
  model?: string | null;
  state?: RunState | null;
  awaits_answer?: boolean;
  memory: { backend: string | null; rag: boolean };
  spaces: Space[];
};
export type SessionTask = { id: string; session: string; parent_task?: string | null; name: string; state?: RunState | null; awaits_answer?: boolean; spaces: Space[] };
export type HostState = {
  /// The page is entered as the user (her title): her « yes » count. False: the host's token alone.
  human?: boolean; backends: Backend[]; spending?: { alert: { text: string; threshold: number | null; projection_over: boolean } | null; line: string; unpriced?: string[] }; roles?: { unresolved?: { role: string; names: string[]; resolvable: string[] }[] }; sessions?: unknown[]; chat_sessions?: ChatSession[]; tasks?: SessionTask[]; available_repos?: Space[] };

/// **The machine at a glance** (`GET /poste` of the host, by `/ide/poste/etat`).
export type Poste = {
  machine: string;
  sessions: { id: string; client: string; pid?: number | null; opened_at?: number | null; claude?: { session_id: string; name?: string | null } | null; active_view: { name: string; source: "session" | "default" } }[];
  folders: { folder: string; session: string; exists: boolean; worktrees: string[] }[];
  open_views: { session_id: string; name: string; path?: string | null; branch?: string | null; layer?: string | null; active: boolean; writing: boolean }[];
  repositories: { id: string; repo?: string | null; name?: string | null; manifest: string; root?: string | null }[];
  available?: Space[];
  tasks: SessionTask[];
  orphan_tasks?: { pourquoi?: string }[];
};

export async function fetchPoste(): Promise<Poste> {
  const r = await fetch("/ide/poste/etat");
  if (!r.ok) throw new Error(`/ide/poste/etat : HTTP ${r.status}`);
  return r.json();
}

/// **The host's state, never waited for ever** (29 November 2026, Lucie: a page stuck on « l'état de l'hôte se lit »,
/// unblocked only by killing it): past `timeoutMs`, the request is given up and the error says the host did not answer;
/// the caller tries again.
export const STATE_TIMEOUT_MS = 12_000;
export async function fetchState(timeoutMs = STATE_TIMEOUT_MS): Promise<HostState> {
  const stop = new AbortController();
  const timer = setTimeout(() => stop.abort(), timeoutMs);
  try {
    const r = await fetch("/ide/etat", { signal: stop.signal });
    if (!r.ok) throw new Error(`/ide/etat : HTTP ${r.status}`);
    return (await r.json()) as HostState;
  } catch (e) {
    if (stop.signal.aborted) throw new Error(`l'hôte ne répond pas (rien en ${Math.round(timeoutMs / 1000)} s)`);
    throw e;
  } finally {
    clearTimeout(timer);
  }
}

export async function call(manifest: string, name: string, args: unknown): Promise<unknown> {
  const r = await (await fetch("/ide/call", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ manifest, name, arguments: args }),
  })).json();
  if (!r.ok) throw new Error(r.error ?? "appel refusé");
  // La sortie de l'outil, un cran sous la réponse du graphe ({ result, metadata, … }),
  // et sous l'enveloppe { status, result } d'une lecture du catalogue quand il y en a
  // une (usages, impact, callees… : `status` dit l'état de l'index) — comme
  // l'ancienne page le faisait ; un `result` nul est l'erreur que `status` dit.
  return unwrap(r.result?.result ?? r.result).value;
}

/// Le nom court d'un backend : les deux derniers dossiers de son manifeste.
export function shortName(manifest: string): string {
  return manifest.split("/").slice(-3, -1).join("/") || manifest;
}

export type FluxEvent = { sujet: string; backend: string; at_ms?: number; evenement?: Record<string, unknown> };
export type FluxStatus = "ouvert" | "coupé, reprise…" | "fermé";

/// Le flux de l'hôte : un `EventSource` pour toute la page. `Last-Event-ID` est
/// renvoyé par le navigateur à la reconnexion ; l'hôte rejoue ce qu'il garde.
///
/// **Un seul flux par navigateur** (Lucie, 13 novembre 2026 : plusieurs onglets de l'IDE ouverts
/// en même temps) : le navigateur n'ouvre que six connexions HTTP/1.1 vers un hôte, et chaque
/// page tenait la sienne pour son flux. Les pages partagent donc un `SharedWorker`
/// (`/ide/flux-worker.js`, `lib/flux-worker.ts`) qui tient l'unique flux et le leur
/// redistribue ; il porte aussi l'état partagé ([`etatPartage`]). Sans `SharedWorker`
/// (navigation privée, navigateur qui ne l'a pas), la page ouvre son propre flux.
///
/// **Fermé au départ de la page, rouvert à son retour** (mesure de l'étape navigateur) : une
/// page quittée reste vivante dans le cache d'aller-retour du navigateur. Elle quitte le flux
/// sur `pagehide` ; revenue du cache (`pageshow`, `persisted`), elle le rejoint.
///
/// `window.__ide.flux` garde la forme d'un `EventSource` (`readyState`, `onmessage`) : les
/// témoins y lisent l'état du flux et y rejouent un événement.
/// **The page's reading of the stream** (banc's ticket of 5 December 2026: under load a page's stream opened late or
/// lost events, and nothing said which side lost them): the way it comes (`worker` or the page's own `page`), its
/// statuses dated, its reopenings after a silence, and the events it received (the last `RELEVE_MAX`, with their
/// numbers). `window.__ide.fluxReleve()` gives it with the shared worker's own (`worker`, null without one); the host's
/// is at `GET /ide/flux/releve`.
const RELEVE_MAX = 100;
const releveDeLaPage = {
  voie: "page" as "worker" | "page",
  statuts: [] as { statut: FluxStatus; at_ms: number }[],
  reconnexions: 0,
  recus_total: 0,
  recus: [] as { id: number; sujet?: string; backend?: string; kind?: string; at_ms?: number; recu_ms: number }[],
};
let releveDuWorker: () => Promise<unknown> = async () => null;

function noterRecu(data: string) {
  releveDeLaPage.recus_total++;
  try {
    const j = JSON.parse(data);
    releveDeLaPage.recus.push({ id: Number(j?.id), sujet: j?.sujet, backend: j?.backend, kind: j?.evenement?.kind, at_ms: j?.at_ms, recu_ms: Date.now() });
  } catch {
    releveDeLaPage.recus.push({ id: NaN, recu_ms: Date.now() });
  }
  if (releveDeLaPage.recus.length > RELEVE_MAX) releveDeLaPage.recus.shift();
}

async function fluxReleve() {
  return {
    page: { ...releveDeLaPage, statuts: [...releveDeLaPage.statuts], recus: [...releveDeLaPage.recus] },
    worker: await releveDuWorker(),
  };
}

export function openFlux(onEvent: (e: FluxEvent) => void, onStatus: (s: FluxStatus) => void): () => void {
  let ferme = false;
  const recevoir = (data: string) => {
    if (ferme) return;
    noterRecu(data);
    try {
      onEvent(JSON.parse(data));
    } catch {
      /* une ligne illisible ne coupe pas le flux */
    }
  };
  const w = window as unknown as { __ide?: Record<string, unknown>; SharedWorker?: typeof SharedWorker };
  const statut = (s: FluxStatus) => {
    releveDeLaPage.statuts.push({ statut: s, at_ms: Date.now() });
    if (releveDeLaPage.statuts.length > RELEVE_MAX) releveDeLaPage.statuts.shift();
    vue.readyState = s === "ouvert" ? 1 : s === "fermé" ? 2 : 0;
    onStatus(s);
  };
  // `close` coupe la page de son flux ; `onopen` dit le flux ouvert (les vues relisent leur
  // état) : les deux gestes d'un `EventSource`, que les témoins emploient.
  const vue = {
    readyState: 0,
    onmessage: (e: { data: string }) => recevoir(e.data),
    onopen: () => statut("ouvert"),
    close: () => {
      ferme = true;
      fermer();
    },
  };
  w.__ide = { ...(w.__ide ?? {}), flux: vue, fluxReleve };
  const parLeWorker = w.SharedWorker ? partager(vue, statut) : null;
  releveDeLaPage.voie = parLeWorker ? "worker" : "page";
  const fermer = parLeWorker ?? fluxDeLaPage(vue, statut);
  return () => {
    ferme = true;
    fermer();
  };
}

/// Le flux par le `SharedWorker` ; `null` s'il ne se lance pas.
function partager(vue: { onmessage: (e: { data: string }) => void }, statut: (s: FluxStatus) => void): (() => void) | null {
  let port: MessagePort;
  try {
    port = new SharedWorker("/ide/flux-worker.js", { name: "rag3weaver-flux" }).port;
  } catch {
    return null;
  }
  port.onmessage = (m: MessageEvent) => {
    const d = m.data ?? {};
    if (d.type === "evenement") vue.onmessage({ data: d.data });
    else if (d.type === "statut") statut(d.statut);
    else if (d.type === "reconnecte") direReconnecte();
    else if (d.type === "etat") etatRecu(d.cle, d.valeur);
    else if (d.type === "etat-complet") for (const [cle, valeur] of Object.entries(d.etat ?? {})) etatRecu(cle, valeur);
    else if (d.type === "moi") moi = Number(d.id);
    else if (d.type === "releve") {
      for (const f of attentesDeReleve) f(d.releve ?? null);
      attentesDeReleve.length = 0;
    }
    else if (d.type === "tour") {
      for (const f of attentesDeTour.get(String(d.run)) ?? []) f((d.tour as TourEnVol | null) ?? null);
      attentesDeTour.delete(String(d.run));
    }
  };
  const attentesDeTour = new Map<string, ((t: TourEnVol | null) => void)[]>();
  // The worker's reading, asked for and answered within a second (null past it: a worker that does not answer says so).
  const attentesDeReleve: ((r: unknown) => void)[] = [];
  releveDuWorker = () =>
    new Promise((resolve) => {
      attentesDeReleve.push(resolve);
      port.postMessage({ type: "releve" });
      setTimeout(() => resolve(null), 1000);
    });
  demanderTour = (run: string) =>
    new Promise((resolve) => {
      attentesDeTour.set(run, [...(attentesDeTour.get(run) ?? []), resolve]);
      port.postMessage({ type: "tour", run });
      setTimeout(() => {
        const reste = (attentesDeTour.get(run) ?? []).filter((f) => f !== resolve);
        if (reste.length) attentesDeTour.set(run, reste);
        else attentesDeTour.delete(run);
        resolve(null);
      }, 1000);
    });
  port.start();
  ecrireEtat = (cle, valeur) => port.postMessage({ type: "etat-ecrire", cle, valeur });
  // A window opened with a role declares it to the worker, and says when it takes the focus.
  const role = roleDeLaFenetre();
  const focus = () => port.postMessage({ type: "focus" });
  if (role) {
    port.postMessage({ type: "fenetre", role, backend: route().id });
    window.addEventListener("focus", focus);
  }
  const battement = setInterval(() => port.postMessage({ type: "battement" }), 15_000);
  const partir = () => port.postMessage({ type: "partir" });
  const revenir = (e: PageTransitionEvent) => {
    if (e.persisted) {
      statut("coupé, reprise…");
      port.postMessage({ type: "revenir" });
    }
  };
  window.addEventListener("pagehide", partir);
  window.addEventListener("pageshow", revenir);
  return () => {
    clearInterval(battement);
    window.removeEventListener("pagehide", partir);
    window.removeEventListener("pageshow", revenir);
    window.removeEventListener("focus", focus);
    partir();
    port.close();
    ecrireEtat = ecrireLocalement;
    demanderTour = sansWorker;
    releveDuWorker = async () => null;
    statut("fermé");
  };
}

/// **A mute stream opened again** (2 December 2026): the shared worker, or the page's own stream, heard nothing for two
/// heartbeat periods and opened the stream again. What a page shows from the stream may have missed lines: it reads
/// them again (`onReconnecte`).
const reconnectes = new Set<() => void>();
function direReconnecte() {
  releveDeLaPage.reconnexions++;
  for (const f of reconnectes) f();
}
/// Called each time the stream is opened again after a silence; gives back the unsubscription.
export function onReconnecte(f: () => void): () => void {
  reconnectes.add(f);
  return () => reconnectes.delete(f);
}

/// Le flux de la page seule, quand le `SharedWorker` manque.
function fluxDeLaPage(vue: { onmessage: (e: { data: string }) => void }, statut: (s: FluxStatus) => void): () => void {
  const adresse = "/ide/flux?sujets=files,dataflow,catalog,reactions,declarations,agent,tokens,repos,accords,etat,index,mailbox";
  let source: EventSource | null = null;
  let dernier = "";
  // The same watchdog as the shared worker's: two heartbeat periods without a line, the stream is opened again.
  let dernierSigne = Date.now();
  let periodeMs = 15_000;
  let ouvert = false;
  const brancher = () => {
    const s = new EventSource(dernier ? `${adresse}&depuis=${encodeURIComponent(dernier)}` : adresse);
    s.onopen = () => {
      dernierSigne = Date.now();
      ouvert = true;
      statut("ouvert");
    };
    s.onerror = () => {
      ouvert = false;
      statut("coupé, reprise…");
    };
    s.addEventListener("host", (e) => {
      dernierSigne = Date.now();
      try {
        const p = JSON.parse((e as MessageEvent).data)?.periode_ms;
        if (typeof p === "number" && p > 0) periodeMs = p;
      } catch {
        /* rien */
      }
    });
    s.onmessage = (e) => {
      dernierSigne = Date.now();
      if (e.lastEventId) dernier = e.lastEventId;
      vue.onmessage({ data: e.data });
    };
    source = s;
  };
  const garde = setInterval(() => {
    if (!source || !ouvert || Date.now() - dernierSigne <= 2 * periodeMs) return;
    source.close();
    ouvert = false;
    statut("coupé, reprise…");
    brancher();
    direReconnecte();
  }, 1_000);
  const partir = () => {
    source?.close();
    source = null;
  };
  const revenir = (e: PageTransitionEvent) => {
    if (e.persisted && !source) {
      // Rien n'est branché pendant la reconnexion : la barre le dit (archi, relecture).
      statut("coupé, reprise…");
      brancher();
    }
  };
  brancher();
  window.addEventListener("pagehide", partir);
  window.addEventListener("pageshow", revenir);
  return () => {
    clearInterval(garde);
    window.removeEventListener("pagehide", partir);
    window.removeEventListener("pageshow", revenir);
    partir();
    statut("fermé");
  };
}

/// **L'état partagé entre les pages** d'un même site (dépôt courant, sélection, conversation
/// ouverte, cartes en attente…) : écrit par une page, reçu par toutes, par le `SharedWorker`
/// du flux. C'est la forme qui laissera des fenêtres détachées de l'IDE se suivre. Sans
/// `SharedWorker`, il reste propre à la page.
const etatLocal = new Map<string, unknown>();
const suiveurs = new Map<string, Set<(valeur: unknown) => void>>();
function etatRecu(cle: string, valeur: unknown) {
  etatLocal.set(cle, valeur);
  // The witnesses read the open windows there.
  if (cle === "fenetres") {
    const w = window as unknown as { __ide?: Record<string, unknown> };
    w.__ide = { ...(w.__ide ?? {}), fenetres: valeur };
  }
  for (const f of suiveurs.get(cle) ?? []) f(valeur);
}
const ecrireLocalement = (cle: string, valeur: unknown) => etatRecu(cle, valeur);
let ecrireEtat: (cle: string, valeur: unknown) => void = ecrireLocalement;
/// **An open window of the IDE**, as the shared worker keeps them (slice 2 of the IDE in several windows).
export type Fenetre = { id: number; role: string; backend?: string; focus: number };
let moi: number | null = null;
/// The open windows that declared a role; none without a shared worker.
export function fenetres(): Fenetre[] {
  return (etatLocal.get("fenetres") as Fenetre[] | undefined) ?? [];
}
/// The role this window was opened with (`?fenetre=depot`), if any.
export function roleDeLaFenetre(): string | null {
  return new URLSearchParams(location.search).get("fenetre");
}
/// Is this window the one of its role and backend that had the focus last?
export function jeSuisLaFenetre(role: string, backend: string): boolean {
  const miennes = fenetres().filter((f) => f.role === role && f.backend === backend).sort((a, b) => b.focus - a.focus);
  return moi !== null && miennes[0]?.id === moi;
}

/// The text of a turn in flight, as the shared worker kept it; `null` without a worker, or past a second.
export type TourEnVol = { texte: string; seq: number; tronque?: boolean };
const sansWorker = async (_run: string): Promise<TourEnVol | null> => null;
let demanderTour: (run: string) => Promise<TourEnVol | null> = sansWorker;
/// **Joins a turn in flight** (the IDE in several windows): what the worker kept of its text.
export function tourEnVol(run: string): Promise<TourEnVol | null> {
  return demanderTour(run);
}
export const etatPartage = {
  lire: (cle: string): unknown => etatLocal.get(cle),
  ecrire: (cle: string, valeur: unknown) => ecrireEtat(cle, valeur),
  suivre: (cle: string, f: (valeur: unknown) => void): (() => void) => {
    const s = suiveurs.get(cle) ?? new Set();
    s.add(f);
    suiveurs.set(cle, s);
    return () => s.delete(f);
  },
};

// **Le bus du flux dans la page** : une vue s'abonne aux événements que le
// cadre reçoit (un seul `EventSource` pour toute la page).
type Listener = (e: FluxEvent) => void;
const listeners = new Set<Listener>();
export function onFlux(l: Listener): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}
export function dispatchFlux(e: FluxEvent) {
  for (const l of listeners) l(e);
}

/// **S'abonner à un état poussé par l'hôte** (l'IDE par le flux ; Lucie, 8 novembre 2026 :
/// « rendre générique quand on a besoin d'un SSE ») : l'hôte publie `{kind: "Etat", de, cle,
/// etat}` sur le sujet `etat` quand l'état change (`Flux::publier_etat`) ; une vue le reçoit
/// ici, pour `de` (« hote », « chat »…) et sa clé (`null` : toutes), sans relire l'hôte. La
/// lecture au chargement reste la sienne, une fois.
export function onEtat<T>(de: string, cle: string | null, f: (etat: T, cle: string) => void): () => void {
  return onFlux((d) => {
    const e = d.evenement;
    if (d.sujet === "etat" && e?.kind === "Etat" && e.de === de && (cle == null || e.cle === cle)) f(e.etat as T, String(e.cle));
  });
}

/// L'état d'un chat que l'hôte pousse à la fin d'un tour : son état sans les tours, ceux
/// d'avant `depuis` gardés par la page, et les tours ajoutés.
export type ChatPousse = Omit<ChatState, "turns"> & {
  tour: string;
  depuis: number;
  nouveaux_tours: ChatTurn[];
  fin_du_tour: { ok: true; arrete_par: string | null } | { ok: false; erreur: string };
};

// Un tour de la session. `at_ms` : sur un appel, l'heure où il est parti ; sur un
// tour `tool`, l'heure où le résultat est revenu (la durée est l'écart) ; absent
// des tours d'avant.
export type ChatTurn = {
  role: "user" | "assistant" | "tool" | "system";
  content?: string;
  tool_calls?: { id: string; name: string; arguments: string; at_ms?: number }[];
  tool_call_id?: string;
  tool_name?: string;
  /// Provenance autoritaire des actions, indépendante du texte borné.
  metadata?: unknown;
  at_ms?: number;
  /// Les composants qu'un résultat d'outil porte pour la page, hors du texte du modèle.
  ui?: UiComposant[];
};
/// Un composant `ui` d'un résultat d'outil : son nom (`kind`), les sujets du flux qu'il
/// écoute, et ce qu'il montre (pour `index_progress` : le dépôt et son manifeste, la clé
/// du flux).
export type UiComposant = { kind: string; sujets?: string[]; repo?: string; manifest?: string; titre?: string; id?: string; chemin?: string; mode?: string; raison?: string; genre?: string; commande?: string };
// La jauge du contexte : `used`, les jetons d'entrée (cache compris) du dernier
// appel au modèle ; `max`, le contexte du modèle déclaré (null : inconnu).
/// `parts` : ce qui pèse dans `used`, estimé par l'hôte au prorata des caractères du dernier
/// appel (le fournisseur ne rend qu'un total) ; null en cours de tour ou pour un appel ancien.
export type ContextParts = { instructions: number; outils: number; historique: number; resultats: number };
export type ChatContext = { used: number | null; max: number | null; source: string; at: number | null; parts?: ContextParts | null };
// Une fiche de la mémoire déclarée écrite pendant cette conversation : par une
// Source dont `session` est un run de la conversation (le juge), ou un apport qui
// la cite. Les écritures de l'agent lui-même attendent M7 (la session posée par
// l'hôte).
export type MemoryWrite = { fiche: string; kind: "fiche" | "apport"; section?: string; at_ms?: number; run: string };
// L'usage du modèle, lu au journal des runs du chat : le dernier tour et la
// conversation, par unité du compteur (input_tokens, cached_input_tokens,
// output_tokens, reasoning_tokens).
export type ChatUsage = { tour: Record<string, number> | null; tour_run: string | null; session: Record<string, number>; tours: number; lus_max?: number };
// Une tâche à rôle finie, lue au journal (la page ajoute celles en cours par le flux).
export type RoleRunDone = { role: string; run: string; tool?: string | null; reaction?: string | null; state: "fini" | "échec" | "inconnu"; at_ms?: number | null };
export type ChatState = {
  on: boolean;
  model: string | null;
  context?: ChatContext;
  memory_writes?: MemoryWrite[];
  // Pourquoi la liste des fiches écrites ne peut pas se faire (pas de mémoire
  // déclarée, une mémoire sans outil de lecture par filtre…) ; null sinon.
  memory_writes_why?: string | null;
  usage?: ChatUsage;
  role_runs?: RoleRunDone[];
  why: string | null;
  run: string | null;
  turns: ChatTurn[];
  orphans: { pourquoi: string }[];
};

export async function fetchChat(backend: string): Promise<ChatState> {
  const r = await (await fetch(`/ide/chat?${new URLSearchParams({ backend })}`)).json();
  if (!r.ok) throw new Error(r.error);
  return r.result;
}

export type TurnResult = {
  run: string;
  text: string;
  stopped_by: string | null;
  consumed: { slug: string; amount: number; unit: string }[];
  propositions: { id: number; paths?: string[]; accepted?: boolean }[];
  tache: Task | null;
  fichiers: string[];
  /// The month's spending past an alert, said once in this thread (50 %, 80 %, the cap, or a projection past it).
  spending_notice?: string | null;
  /// Sent during a turn (28 November 2026): the message is a note of that turn (`run`), not a turn of its own.
  received_during_turn?: boolean;
};

export async function sendChat(backend: string, message: string): Promise<TurnResult> {
  const r = await (await fetch("/ide/chat", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ backend, message }) })).json();
  // A model without a price: the error names it (`missing_price`), and the thread offers the gesture.
  if (!r.ok) throw Object.assign(new Error(r.error), { missingPrice: (r.missing_price as string | null) ?? null });
  return r.result;
}

/// A model's price, per million tokens, and where it was read.
export type PriceProposal = { input: number; output: number; cache_read?: number | null; cache_write?: number | null; source?: string };

/// **Looks a model's price up** on its provider's page (the host's web search): a proposal, never written.
export async function lookupPrice(slug: string): Promise<PriceProposal> {
  const r = await (await fetch("/ide/prices/lookup", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ slug }) })).json();
  if (!r.ok) throw new Error(r.error);
  return r.result.proposal;
}

/// **Writes a model's price** on the user's yes (the host reads the user's title, never the body).
export async function setPrice(slug: string, price: PriceProposal): Promise<void> {
  const r = await (await fetch("/ide/prices", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ slug, ...price }) })).json();
  if (!r.ok) throw new Error(r.error);
}

/// The monthly cap, on the user's yes (« À intervenir »).
export async function setCap(monthly_cap: number): Promise<void> {
  const r = await (await fetch("/ide/prices/cap", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ monthly_cap }) })).json();
  if (!r.ok) throw new Error(r.error);
}

/// A role's models, written to the user's roles.json on her yes (« À intervenir »); an empty list gives it its default.
export async function setRole(role: string, models: string[]): Promise<void> {
  const r = await (await fetch("/ide/roles", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ role, models }) })).json();
  if (!r.ok) throw new Error(r.error);
}

/// An unreadable prices.json set aside (renamed, never deleted), on the user's yes.
export async function setAsidePrices(): Promise<void> {
  const r = await (await fetch("/ide/prices/set-aside", { method: "POST", headers: { "Content-Type": "application/json" }, body: "{}" })).json();
  if (!r.ok) throw new Error(r.error);
}

export async function stopRun(backend: string, run: string): Promise<void> {
  const r = await (await fetch("/ide/runs/arreter", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ backend, run }) })).json();
  if (!r.ok) throw new Error(r.error);
}

/// L'URL de la page lue comme une route : l'accueil, ou une vue d'un backend.
export function route(): { view: string; id?: string; rest?: string } {
  const p = location.pathname.replace(/\/+$/, "") || "/ide";
  if (p === "/ide/poste") return { view: "poste" };
  if (p === "/ide/composants") return { view: "composants" };
  if (p === "/ide/workflows") return { view: "workflows" };
  if (p === "/ide/memoire" || p === "/ide/parametres" || p === "/ide/matin" || p === "/ide/depuis" || p === "/ide/fil") return { view: p.slice(5) };
  // A thread by its name (`/ide/fil/<fil>`, its messages anchored `#msg-<id>`).
  if (p.startsWith("/ide/fil/")) return { view: "fil", rest: decodeURIComponent(p.slice("/ide/fil/".length)) };
  const m = p.match(/^\/ide\/code\/([^/]+)\/([a-z]+)(?:\/(.*))?$/);
  if (!m) return { view: "home" };
  return { view: m[2], id: m[1], rest: decodeURIComponent(m[3] ?? "") };
}

/// La réponse entière du graphe d'un outil ({ result, metadata, freshness, … }) :
/// pour une vue qui montre aussi ce que l'hôte dit à côté de la sortie.
export async function callFull(manifest: string, name: string, args: unknown): Promise<Record<string, unknown>> {
  const r = await (await fetch("/ide/call", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ manifest, name, arguments: args }),
  })).json();
  if (!r.ok) throw new Error(r.error ?? `${name} : échec`);
  return r.result ?? {};
}

/// La sortie d'un outil sous l'enveloppe d'une lecture du catalogue ({ status, result })
/// s'il y en a une ; un `result` nul est l'erreur que `status` dit.
export function unwrap(s: unknown): { value: unknown; status?: string } {
  if (!s || typeof s !== "object" || Array.isArray(s)) return { value: s };
  const o = s as Record<string, unknown>;
  const keys = Object.keys(o);
  if (keys.length !== 2 || !keys.includes("status") || !keys.includes("result")) return { value: s };
  if (o.result === null) throw new Error(String(o.status));
  return { value: o.result, status: String(o.status) };
}
