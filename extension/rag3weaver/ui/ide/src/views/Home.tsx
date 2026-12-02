import { FolderOpen, FolderTree, Server, GitBranch, History, MessageSquare, Scale, Workflow, Zap, FileDiff, Plus, Paperclip, X } from "lucide-react";
import { displayName, fetchState, onEtat, type Backend, type HostState } from "@/lib/host";
import { SearchBox } from "@/components/SearchBox";
import { Agents, NeedsAttention } from "@/views/Agents";
import { Board, type Scope } from "@/views/Board";
import { projectGate } from "@/views/TaskReview";
import { Button } from "@/components/ui/button";
import { Dialog, PageGrid, Panel, SectionHeader, Specimen, ThreadMessage } from "@/components/hive";
import specimens from "@/lib/specimens.json";

type HomeSpecimens = {
  for_you: { text: string; initiated?: string; at: string; links: { label: string; href: string }[] }[];
  cost_today: string;
  asks: { id: string; project: string; title: string; why: string }[];
  teams: { name: string; color: string }[];
  feed: { at: string; text: string; project: string }[];
  tickets: { id: number; team?: string; col: string }[];
};
const SPEC = (specimens as { home: HomeSpecimens }).home;
import { useEffect, useState } from "react";

// **L'accueil de la ruche** (29 novembre 2026, la maquette « L'accueil de la ruche », S0) : la grille de la maquette,
// pleine largeur — à gauche la vue globale et les projets, au centre le board, à droite ce qui attend un oui, les
// équipes et le fil —, assemblée des composants partagés (`components/hive`). Un projet est un groupe de dépôts ; un
// dépôt hors de toute table forme un projet à lui seul. Seuls les dépôts de code en sont : ni l'atelier de l'hôte (sa
// plomberie) ni la mémoire. Cliquer la vue globale, un projet ou un dépôt fixe la portée du board ; le volet d'un
// dépôt porte sa recherche, ses liens et ses worktrees.
export function Home({ state }: { state: HostState }) {
  const backends = state.backends ?? [];
  const [scope, setScope] = useState<Scope>({ kind: "all" });
  // The dialogs of the left zone (Lucie, 29 November 2026): a project is first a board — « Nouveau projet » makes an
  // empty one, with a name; its repositories are plugged into it from there (« + ajouter un dépôt »).
  const [newProject, setNewProject] = useState(false);
  // **« Dis ce que tu veux », for real** (D1, 30 November 2026): the request goes to the teammate of the chosen
  // repository — the one whose panel is open, else the first project's —, which opens a task; the board reads again.
  const [ask, setAsk] = useState("");
  // **Files joined to the request** (the data demo, 2 December 2026): the client's export, chosen or dropped; the host
  // writes them in the task's folder under pieces/ and the request says them.
  const [pieces, setPieces] = useState<File[]>([]);
  const [launching, setLaunching] = useState(false);
  const [launchNote, setLaunchNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [boardTick, setBoardTick] = useState(0);
  const [addingTo, setAddingTo] = useState<string | null>(() => (new URLSearchParams(location.search).has("ouvrir") ? "" : null));
  // The side zones fold, and stay as the person left them (this browser only).
  const kept = (k: string) => { try { return localStorage.getItem(k) !== "0"; } catch { return true; } };
  const [leftOpen, setLeftOpen] = useState(() => kept("ruche-gauche"));
  const [rightOpen, setRightOpen] = useState(() => kept("ruche-droite"));
  const fold = (k: string, v: boolean, set: (v: boolean) => void) => { set(v); try { localStorage.setItem(k, v ? "1" : "0"); } catch { /* the choice holds for this page */ } };
  if (!backends.length) {
    // **How to open a project** (scenario 2 of the night of 20 November 2026): a newcomer who reads only the IDE
    // stopped at this page. It sends to the field « Ouvrir un dossier » (« atelier » means nothing to a user).
    return (
      <div className="mx-auto max-w-3xl">
        <OpenFolder />
        <NeedsAttention state={state} hideWhenEmpty />
        <div className="accueil-vide text-muted-foreground space-y-2 mt-4">
          <p className="mb-4 text-sm"><a href="/ide/poste" className="lien-poste inline-flex items-center gap-1 hover:underline"><Server className="size-4" /> Avancé : la plomberie du poste (hôtes, dépôts, vues ouvertes)</a></p>
          <p>L'hôte ne sert encore aucun dépôt.</p>
          <p>
            Pour commencer, ouvrez un dossier avec le champ « Ouvrir un dossier » ci-dessus : un dossier absent ou vide
            devient un projet (git init, rien de poussé) ; un dépôt git s'ouvre tel quel.
          </p>
        </div>
      </div>
    );
  }
  // The projects: every repository or folder opened, a code repository or a declarative project — not the memory. The
  // host's workshop (the backend under `backends/atelier/`) is its plumbing beside other repositories; alone, it is the
  // person's folder, listed by its folder's name, never « atelier ».
  const opened = backends.filter((b) => !b.tache && b.kind !== "memory");
  const others = opened.filter((b) => !b.manifest.includes("/backends/atelier/"));
  const repos = others.length ? others : opened;
  const tasksOf = (b: Backend) => backends.filter((t) => t.tache && t.tache.parent === b.id);
  // **The projects, declared** (tty's `GET /ide/projects`, 1 December 2026): the person's `projects.json`, resolved by
  // the host, a repository in none of them a project of its own (`implicit`). An implicit project with no repository
  // listed here (the host's workshop beside other repositories) is left out; before the host answers, the implicit
  // ones as the repositories give them.
  const [declared, setDeclared] = useState<DeclaredProject[] | null>(null);
  const loadProjects = () =>
    fetch("/ide/projects")
      .then((r) => (r.ok && (r.headers.get("Content-Type") ?? "").includes("json") ? r.json() : null))
      .then((r) => r?.ok && setDeclared(r.result.projects as DeclaredProject[]))
      .catch(() => undefined);
  useEffect(() => {
    void loadProjects();
    return onEtat("projects", null, () => void loadProjects());
  }, []);
  const projects: ShownProject[] = declared
    ? declared
        .map((p) => ({
          id: p.id,
          name: p.name,
          implicit: p.implicit,
          repos: p.repos.map((r) => backends.find((b) => b.id === r.backend)).filter((b): b is Backend => !!b && repos.includes(b)),
          unopened: p.repos.filter((r) => !r.backend).map((r) => r.path),
        }))
        .filter((p) => !p.implicit || p.repos.length > 0)
    : repos.map((b) => ({ id: repoName(b), name: repoName(b), implicit: true, repos: [b], unopened: [] }));
  const repoOpen = scope.kind === "repo" ? repos.find((b) => b.root === scope.path || b.repo === scope.path) : undefined;
  const target = repoOpen ?? repos[0];
  const launch = async () => {
    if (!target || !ask.trim()) return;
    setLaunching(true);
    setLaunchNote(null);
    try {
      const r = await (await fetch("/ide/teammate/mailbox", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          backend: target.id, task: taskName(ask), kind: "request", text: ask.trim(), from: "ide", gate: projectGate(target.id),
          pieces: pieces.length ? await Promise.all(pieces.map(asPiece)) : undefined,
        }),
      })).json();
      if (!r.ok) throw new Error(r.error ?? "la demande est refusée");
      setLaunchNote({ ok: true, text: `lancé sur ${repoName(target)} : la tâche s'ouvre` });
      setAsk("");
      setPieces([]);
      setBoardTick((n) => n + 1);
    } catch (e) {
      setLaunchNote({ ok: false, text: (e as Error).message });
    } finally {
      setLaunching(false);
    }
  };
  return (
    <PageGrid
      leftOpen={leftOpen}
      rightOpen={rightOpen}
      head={
        <div className="flex flex-wrap items-center gap-3" data-home-header>
          <form className="min-w-0 flex-1 space-y-1" onSubmit={(e) => { e.preventDefault(); void launch(); }}
            onDragOver={(e) => { if (e.dataTransfer.types.includes("Files")) e.preventDefault(); }}
            onDrop={(e) => { if (e.dataTransfer.files.length) { e.preventDefault(); setPieces((p) => [...p, ...Array.from(e.dataTransfer.files)]); } }}>
            <div className="flex min-w-0 gap-2">
              <input data-ask value={ask} onChange={(e) => setAsk(e.target.value)} placeholder="Dis ce que tu veux : « ajoute un filtre par carburant à la page des véhicules »"
                className="min-w-0 flex-1 rounded-[10px] border border-[var(--hive-border)] bg-[var(--hive-page)] px-3.5 py-2.5 text-[15px] placeholder:text-[var(--hive-text-2)]" />
              <label data-attach title="joindre un fichier (le classeur du client…)" className="flex shrink-0 cursor-pointer items-center rounded-[10px] border border-[var(--hive-border)] px-3 text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">
                <Paperclip className="size-4" aria-hidden />
                <span className="sr-only">joindre un fichier</span>
                <input data-attach-input type="file" multiple className="hidden" onChange={(e) => { const f = Array.from(e.target.files ?? []); if (f.length) setPieces((p) => [...p, ...f]); e.target.value = ""; }} />
              </label>
              <button type="submit" data-launch disabled={launching || !ask.trim() || !target}
                title={target ? `une tâche s'ouvre sur ${repoName(target)}` : "ouvre d'abord un dépôt"}
                className="shrink-0 rounded-[10px] bg-[var(--hive-action)] px-4 text-sm font-semibold text-[var(--hive-page)] disabled:opacity-60">{launching ? "Lancement…" : "Lancer"}</button>
            </div>
            {pieces.length ? (
              <ul data-pieces className="flex flex-wrap gap-1.5 text-xs">
                {pieces.map((f, i) => (
                  <li key={`${f.name}-${i}`} data-piece={f.name} className="flex items-center gap-1 rounded-[6px] border border-[var(--hive-border)] px-2 py-0.5">
                    <Paperclip className="size-3" aria-hidden />{f.name}
                    <button type="button" aria-label={`retirer ${f.name}`} onClick={() => setPieces((p) => p.filter((_, k) => k !== i))}><X className="size-3" /></button>
                  </li>
                ))}
              </ul>
            ) : null}
            <div className="text-xs text-[var(--hive-text-2)]" data-launch-note role={launchNote && !launchNote.ok ? "alert" : undefined}>
              {launchNote ? launchNote.text : target ? `sur ${repoName(target)}` : "aucun dépôt ouvert"}
            </div>
          </form>
          <Specimen id="cost-today" inline>
            <div className="flex items-baseline gap-2 text-sm text-[var(--hive-text-2)]">
              aujourd'hui <span className="font-[family-name:var(--hive-font-title)] text-xl font-bold text-[var(--hive-text)]">{SPEC.cost_today}</span>
            </div>
          </Specimen>
        </div>
      }
      left={
        <div className="space-y-3" data-home-repos>
          <button type="button" data-scope-all onClick={() => setScope({ kind: "all" })}
            className={`w-full rounded-[10px] border px-3 py-2 text-left ${scope.kind === "all" ? "border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "border-[var(--hive-border)] bg-[var(--hive-panel)]"}`}>
            <div className="font-[family-name:var(--hive-font-title)] text-[15px] font-semibold">Vue globale</div>
            <div className="text-xs text-[var(--hive-text-2)]">tous les projets, tous les lots</div>
          </button>
          <SectionHeader>Projets</SectionHeader>
          <h1 className="sr-only">Projets</h1>
          <ul id="dossiers-ouverts" className="space-y-2">
            {projects.map((p) => (
              <li key={p.implicit ? `repos:${p.repos.map((b) => b.id).join(",")}` : `project:${p.id}`} data-project={p.name}
                className={`dossier rounded-[10px] border p-2.5 ${scope.kind === "project" && scope.name === p.name ? "border-[var(--hive-action)] bg-[var(--hive-card-open)]" : "border-[var(--hive-border)] bg-[var(--hive-card)]"}`}>
                <button type="button" className="flex w-full items-baseline gap-2 text-left" onClick={() => setScope({ kind: "project", name: p.name, paths: [...p.repos.map(repoPath), ...p.unopened], backends: p.repos.map((b) => b.id) })}>
                  <span className="truncate text-sm font-semibold">{p.name}</span>
                  <span className="ml-auto font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]">{p.repos.length + p.unopened.length} dépôt{p.repos.length + p.unopened.length > 1 ? "s" : ""}</span>
                </button>
                <ul className="mt-1.5 space-y-1">
                  {p.repos.map((b) => (
                    <li key={b.id} className="depot flex min-w-0 items-center" data-backend={b.id}>
                      <button type="button" data-repo={repoName(b)} onClick={() => setScope({ kind: "repo", name: repoName(b), path: repoPath(b), backend: b.id })}
                        className={`flex w-full min-w-0 items-center gap-2 rounded-[7px] px-2 py-1 text-left text-[13px] ${scope.kind === "repo" && scope.path === repoPath(b) ? "bg-[var(--hive-panel)]" : ""}`}>
                        <span className={`size-2 shrink-0 rounded-full ${indexOf(b).busy ? "bg-[var(--hive-wait)]" : "bg-[var(--hive-ready)]"}`} aria-hidden />
                        <span className="nom truncate" title={b.manifest}>{displayName(b)}</span>
                        <span className="ml-auto shrink-0 text-[11px] text-[var(--hive-text-2)]">{indexOf(b).text}</span>
                      </button>
                      <a href={`/ide/code/${b.id}/arbre/`} data-repo-tree title="son arbre" aria-label={`l'arbre de ${displayName(b)}`}
                        className="shrink-0 p-1 text-[var(--hive-text-2)] hover:text-[var(--hive-text)]"><FolderTree className="size-3.5" /></a>
                    </li>
                  ))}
                  {p.unopened.map((path) => (
                    <li key={path} data-unopened={path} className="truncate px-2 py-1 text-[13px] text-[var(--hive-text-2)]" title={`${path} : pas ouvert par l'hôte`}>{path.split("/").filter(Boolean).pop()} · pas ouvert</li>
                  ))}
                </ul>
                <button type="button" data-add-repo={p.name} onClick={() => setAddingTo(p.name)} className="mt-1 px-2 text-xs text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">+ ajouter un dépôt</button>
              </li>
            ))}
          </ul>
          {repoOpen ? (
            <div data-repo-panel={repoOpen.id} className="space-y-2 rounded-[10px] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-2.5">
              <SectionHeader>{repoName(repoOpen)}</SectionHeader>
              <SearchBox id={repoOpen.id} domId="chercher" />
              <div className="flex flex-wrap gap-x-3 gap-y-1 text-xs">
                <Link href={`/ide/code/${repoOpen.id}/arbre/`} icon={<FolderTree className="size-3" />} label="arbre" />
                <Link href={`/ide/code/${repoOpen.id}/chat`} icon={<MessageSquare className="size-3" />} label="chat" />
                <Link href={`/ide/code/${repoOpen.id}/taches/`} icon={<GitBranch className="size-3" />} label="tâches" />
                <Link href={`/ide/code/${repoOpen.id}/dag/`} icon={<Workflow className="size-3" />} label="graphes" />
                <Link href={`/ide/code/${repoOpen.id}/reactions/`} icon={<Zap className="size-3" />} label="réactions" />
                <Link href={`/ide/code/${repoOpen.id}/propositions/`} icon={<FileDiff className="size-3" />} label="propositions" />
                <Link href={`/ide/code/${repoOpen.id}/bilans`} icon={<Scale className="size-3" />} label="bilans" />
                <Link href={`/ide/code/${repoOpen.id}/recherches/`} icon={<History className="size-3" />} label="mes recherches" />
              </div>
              {tasksOf(repoOpen).map((t) => (
                <div key={t.id} className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                  <span className="pastille worktree rounded-full border border-[var(--hive-border)] px-2 py-0.5" title={t.manifest}>worktree {displayName(t)} · tâche {t.tache!.nom}</span>
                  <Link href={`/ide/code/${t.id}/arbre/`} icon={<FolderTree className="size-3" />} label="son arbre" />
                  <Link href={`/ide/code/${t.id}/chat`} icon={<MessageSquare className="size-3" />} label="chat" />
                  <Link href={`/ide/code/${repoOpen.id}/taches/${encodeURIComponent(t.tache!.nom)}`} icon={<FileDiff className="size-3" />} label="relecture" />
                </div>
              ))}
            </div>
          ) : null}
          <button type="button" data-new-project onClick={() => setNewProject(true)}
            className="w-full rounded-[10px] border border-dashed border-[var(--hive-border)] px-3 py-2.5 text-left text-sm text-[var(--hive-text-2)] hover:text-[var(--hive-text)]">
            <span className="inline-flex items-center gap-1.5"><Plus className="size-3.5" /> Nouveau projet</span>
            <span className="block text-xs">un board vide ; ses dépôts s'y branchent ensuite</span>
          </button>
          {newProject ? <NewProjectDialog onClose={() => setNewProject(false)} onCreated={() => void loadProjects()} /> : null}
          {/* No project yet: « Ouvrir un dossier » right there, the first step of a newcomer. */}
          {!projects.length ? <OpenFolder /> : null}
          {addingTo !== null && (projects.length || addingTo !== "") ? <AddRepoDialog open={addingTo === ""} project={addingTo || "Ruche"} projectId={projects.find((p) => p.name === addingTo)?.id ?? null} onPlugged={() => void loadProjects()} repos={repos.map((b) => ({ name: repoName(b), path: repoPath(b), projects: projects.filter((p) => p.repos.includes(b)).map((p) => p.name) }))} onClose={() => setAddingTo(null)} /> : null}
          <p className="text-xs"><a href="/ide/poste" className="lien-poste inline-flex items-center gap-1 hover:underline"><Server className="size-3" /> Avancé : la plomberie du poste</a></p>
        </div>
      }
      centre={<Board state={state} scope={scope} tick={boardTick} leftOpen={leftOpen} rightOpen={rightOpen} onLeft={() => fold("ruche-gauche", !leftOpen, setLeftOpen)} onRight={() => fold("ruche-droite", !rightOpen, setRightOpen)} />}
      right={
        <div className="space-y-3" data-home-side>
          {/* « Pour toi »: what comes back to the person — the answer to a contact, with its two anchored links. */}
          <Panel title="Pour toi">
            <Specimen id="for-you">
              <ul className="space-y-2">
                {SPEC.for_you.map((n, i) => (
                  <li key={i} className="space-y-1.5 rounded-[10px] bg-[var(--hive-card)] p-2.5 text-sm" data-notification>
                    <div className="flex flex-wrap items-baseline gap-2"><span className="font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]">{n.at}</span><span className="min-w-0">{n.text}</span></div>
                    {n.initiated ? <div className="text-xs text-[var(--hive-wait)]">initié par {n.initiated}</div> : null}
                    <div className="flex flex-wrap gap-3 text-xs">{n.links.map((l) => <a key={l.href} href={l.href} className="text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">{l.label} →</a>)}</div>
                  </li>
                ))}
              </ul>
            </Specimen>
          </Panel>
          {/* « Attend ton oui »: what really waits, else the mock-up's asks. */}
          <NeedsAttention state={state} hive emptyCount={SPEC.asks.length} empty={
            <div className="space-y-2">
              {SPEC.asks.map((a) => (
                <Specimen key={a.id} id={`ask-${a.id}`}>
                  <div className="space-y-1.5 rounded-[10px] bg-[var(--hive-card)] p-2.5">
                    <div className="text-sm font-semibold">{a.title}</div>
                    <div className="text-xs text-[var(--hive-text-2)]">{a.why}</div>
                    <div className="flex gap-2">
                      <button type="button" className="rounded-[7px] border border-[var(--hive-border)] px-2.5 py-1 text-xs">Non</button>
                      <button type="button" className="rounded-[7px] bg-[var(--hive-ready)] px-2.5 py-1 text-xs font-semibold text-[var(--hive-page)]">Oui</button>
                    </div>
                  </div>
                </Specimen>
              ))}
            </div>
          } />
          {/* « Les équipes »: the mock-up's teams while the host has none; the agents at work, when some are. */}
          <Panel title="Les équipes">
            <Specimen id="teams">
              <ul className="space-y-1.5">
                {SPEC.teams.map((t) => {
                  const mine = SPEC.tickets.filter((k) => k.team === t.name && k.col === "doing");
                  return (
                    <li key={t.name} className="flex min-w-0 items-center gap-2 text-sm">
                      <span className="size-2.5 shrink-0 rounded-full" style={{ background: mine.length ? t.color : "var(--hive-border)" }} aria-hidden />
                      <span className="min-w-16 font-semibold">{t.name}</span>
                      <span className="truncate text-xs text-[var(--hive-text-2)]">{mine.length ? `${mine.length} agent${mine.length > 1 ? "s" : ""} · ${mine.map((k) => `#${k.id}`).join(", ")}` : "au repos ici"}</span>
                    </li>
                  );
                })}
              </ul>
            </Specimen>
            <Agents state={state} withAttention={false} onlyActive />
          </Panel>
          {/* « Le fil »: the night's recap, the mock-up's while the host does not write one. */}
          <Panel title="Le fil" aside={<a href="/ide/depuis" className="hover:text-[var(--hive-text)]">depuis ta dernière visite →</a>}>
            <Specimen id="night-recap">
              <div className="space-y-1.5">
                {SPEC.feed.map((f, i) => <ThreadMessage key={i} time={f.at}>{f.text}</ThreadMessage>)}
              </div>
            </Specimen>
          </Panel>
        </div>
      }
    />
  );
}

/// **A new project**: a board, empty, with a name; nothing is indexed nor opened. Writing it into the user's
/// `projects.json` is to come.
function NewProjectDialog({ onClose, onCreated }: { onClose: () => void; onCreated: () => void }) {
  const [name, setName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const create = async () => {
    const r = await (await fetch("/ide/projects", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ name: name.trim() }) })).json().catch(() => ({ ok: false, error: "l'hôte ne sert pas encore les projets" }));
    if (!r.ok) return setError(r.error ?? "le projet n'est pas créé");
    onCreated();
    onClose();
  };
  return (
    <div data-new-project-dialog>
      <Dialog
        onClose={onClose}
        crumbs={<><span>Ruche</span><span aria-hidden>›</span><span className="text-[var(--hive-text)]">Nouveau projet</span></>}
        footer={
          <>
            <button type="button" onClick={onClose} className="ml-auto rounded-[8px] border border-[var(--hive-border)] px-3.5 py-2 text-sm">Annuler</button>
            <button type="button" data-create-project disabled={!name.trim()} onClick={() => void create()} className="rounded-[8px] bg-[var(--hive-action)] px-3.5 py-2 text-sm font-semibold text-[var(--hive-page)] disabled:opacity-60">Créer le projet</button>
          </>
        }
      >
        <input autoFocus value={name} onChange={(e) => setName(e.target.value)} placeholder="Le nom du projet (« Quête : les véhicules »)"
          className="w-full bg-transparent font-[family-name:var(--hive-font-title)] text-[28px] font-bold placeholder:text-[var(--hive-text-2)] focus:outline-none" />
        {error ? <p role="alert" className="mt-2 text-sm text-[var(--hive-wait)]">{error}</p> : null}
        <p className="mt-3 text-sm text-[var(--hive-text-2)]">Un projet est d'abord un board : ses tickets, ses tâches, ses équipes, ses workflows. Il naît vide ; tu y branches ensuite ses dépôts, et plus tard d'autres sources (une boîte mail, un catalogue). Un projet sans dépôt est permis.</p>
      </Dialog>
    </div>
  );
}

/// **Plug a repository into a project**: the repositories the host already knows (with the projects they are already
/// in — a repository may be in several, its index is one and only referenced), then « Parcourir un dossier ».
/// `open`: « Parcourir un dossier » already unfolded (`/ide/?ouvrir`, a link straight to « Ouvrir un dossier »).
function AddRepoDialog({ project, projectId, repos, onClose, onPlugged, open = false }: { project: string; projectId: string | null; repos: { name: string; path: string; projects: string[] }[]; onClose: () => void; onPlugged: () => void; open?: boolean }) {
  const [browsing, setBrowsing] = useState(open);
  const [error, setError] = useState<string | null>(null);
  const plug = async (path: string) => {
    const r = await (await fetch("/ide/projects/repo", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ project: projectId ?? project, path }) })).json().catch(() => ({ ok: false, error: "l'hôte ne sert pas encore les projets" }));
    if (!r.ok) return setError(r.error ?? "le dépôt n'est pas branché");
    onPlugged();
    onClose();
  };
  return (
    <div data-add-repo-dialog>
      <Dialog
        onClose={onClose}
        crumbs={<><span>{project}</span><span aria-hidden>›</span><span className="text-[var(--hive-text)]">Ajouter un dépôt</span></>}
        footer={<button type="button" onClick={onClose} className="ml-auto rounded-[8px] border border-[var(--hive-border)] px-3.5 py-2 text-sm">Fermer</button>}
      >
        <div className="space-y-4">
          <SectionHeader>Les dépôts que l'hôte connaît</SectionHeader>
          <ul className="space-y-1.5">
            {repos.map((r) => (
              <li key={r.path} className="flex min-w-0 items-center gap-3 rounded-[10px] border border-[var(--hive-border)] bg-[var(--hive-card)] px-3 py-2">
                <span className="min-w-0">
                  <span className="block truncate text-sm font-semibold">{r.name}</span>
                  <span className="block truncate text-xs text-[var(--hive-text-2)]">{r.projects.length ? `déjà dans ${r.projects.join(", ")}` : "dans aucun projet"} · <span className="font-[family-name:var(--hive-font-mono)]">{r.path}</span></span>
                </span>
                {r.projects.includes(project) ? <span className="ml-auto shrink-0 text-xs text-[var(--hive-text-2)]">déjà branché</span> : <button type="button" data-plug={r.path} onClick={() => void plug(r.path)} className="ml-auto shrink-0 rounded-[7px] border border-[var(--hive-action)] px-2.5 py-1 text-xs text-[var(--hive-text)]">Brancher</button>}
              </li>
            ))}
          </ul>
          {error ? <p role="alert" className="text-sm text-[var(--hive-wait)]">{error}</p> : null}
          <button type="button" data-browse onClick={() => setBrowsing(!browsing)} className="text-sm text-[var(--hive-lavender)] hover:text-[var(--hive-ready)]">Parcourir un dossier…</button>
          {browsing ? <OpenFolder /> : null}
          <p className="text-xs text-[var(--hive-text-2)]">Un dossier qui contient des dépôts sans en être un : tu choisiras ceux que tu branches.</p>
        </div>
      </Dialog>
    </div>
  );
}

/// A task's name from its request: its first words, plain, and a short mark of the moment so that two close requests
/// open two tasks.
function taskName(text: string): string {
  const words = text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, " ").trim().split(" ").slice(0, 6).join("-");
  return `${(words || "tache").slice(0, 40)}-${Date.now().toString(36).slice(-4)}`;
}

/// A project as the host resolves it (`GET /ide/projects`), and as the left zone shows it.
type DeclaredProject = { id: string; name: string; implicit: boolean; repos: { path: string; backend: string | null }[]; backends: { manifest: string; backend: string | null; kind?: string }[] };
/// A project shown at the home. Two implicit projects can share a name (two repositories whose folders have the same
/// name, `…/a/code` and `…/b/code`): its key is its repositories' backends, a declared project's its id.
type ShownProject = { id: string; name: string; implicit: boolean; repos: Backend[]; unopened: string[] };

/// The folder a code backend serves, its name, and the state of its index as the mock-up says it.
const repoPath = (b: Backend) => b.root ?? b.repo ?? b.id;
const repoName = (b: Backend) => (repoPath(b).split("/").filter(Boolean).pop() ?? b.id);
function indexOf(b: Backend): { text: string; busy: boolean } {
  const index = (b as Backend & { index?: Record<string, { text?: string; text_percent?: number | null }> }).index ?? {};
  const parts = Object.values(index).filter((v) => v && typeof v === "object" && "text" in v);
  const going = parts.find((v) => typeof v.text_percent === "number");
  if (going) return { text: `index en cours ${Math.round(going.text_percent as number)} %`, busy: true };
  if (parts.length && parts.every((v) => v.text === "ready")) return { text: "index à jour", busy: false };
  return { text: parts.length ? "index partiel" : "sans index", busy: !parts.length };
}

function Link({ href, icon, label }: { href: string; icon: React.ReactNode; label: string }) {
  return (
    <a href={href} className="inline-flex items-center gap-1 text-[var(--hive-lavender)] hover:text-[var(--hive-ready)] hover:underline">
      {icon} {label}
    </a>
  );
}

type Opened = { path: string; created: boolean; git?: boolean };

// **Open a folder** (Lucie's first step in the IDE, 21 November 2026): an absolute path; a new or empty folder is
// created and gets `git init` (never a remote, never a push), a git repository is attached to the atelier; refused,
// the host says why. The folder then appears among the repositories (the host pushes its state). Markers of the
// witness: `#ouvrir input[name=chemin]`, `#ouvrir .ouvrir-resultat`, `#dossiers-ouverts .dossier`.
function OpenFolder() {
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [said, setSaid] = useState<{ ok: boolean; text: string } | null>(null);
  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setSaid(null);
    try {
      const r = await (await fetch("/ide/ouvrir", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ path: path.trim() }),
      })).json();
      if (r.ok) {
        const o: Opened = r.result;
        // **Opening leads to the chat of the project** (Lucie, 22 November 2026: « ça me sert à quoi ? »): the folder
        // found among the host's repositories, the page goes to its chat, which says what was opened.
        const kind = o.created ? "cree" : o.git === false ? "dossier" : "git";
        for (let k = 0; k < 20; k++) {
          const s = await fetchState().catch(() => null);
          // Found by the folder it holds (`root`): `repo` names the git repository that holds the backend's
          // manifest, which is not the folder when the folder is not a repository.
          const trim = (p: string) => p.replace(/\/+$/, "");
          const opened = trim(String(o.path));
          const b = s?.backends.find((x) => !x.tache && !!x.root && trim(x.root) === opened);
          if (b) {
            location.assign(`/ide/code/${b.id}/chat?ouvert=${kind}`);
            return;
          }
          await new Promise((res) => setTimeout(res, 250));
        }
        setSaid({
          ok: true,
          text: o.created
            ? `${o.path} : dossier créé, git init fait (aucun distant, rien de poussé), ouvert.`
            : o.git === false
              ? `${o.path} : dossier ouvert.`
              : `${o.path} : dépôt git ouvert.`,
        });
      } else {
        setSaid({ ok: false, text: r.error ?? "refusé" });
      }
    } catch (err) {
      setSaid({ ok: false, text: (err as Error).message });
    } finally {
      setBusy(false);
    }
  };
  return (
    <form id="ouvrir" onSubmit={submit} className="space-y-2">
      <label className="flex items-center gap-2 font-medium" htmlFor="ouvrir-chemin">
        <FolderOpen className="size-4" /> Ouvrir un dossier
      </label>
      <div className="flex min-w-0 gap-2">
        <input
          id="ouvrir-chemin"
          name="chemin"
          value={path}
          onChange={(e) => setPath(e.target.value)}
          placeholder="~/projets/mon-projet (absent ou vide : créé, avec git init)"
          className="min-w-0 flex-1 rounded-md border bg-background px-3 py-1.5 text-sm font-mono"
        />
        <Button type="submit" className="shrink-0" disabled={busy || !path.trim()}>
          {busy ? "Ouverture…" : "Ouvrir"}
        </Button>
      </div>
      {said ? (
        <p className={`ouvrir-resultat text-sm ${said.ok ? "text-foreground" : "text-destructive"}`}>
          {said.ok ? "Ouvert — " : "Refusé — "}
          {said.text}
        </p>
      ) : null}
    </form>
  );
}

/// A file joined to a request, as the host takes it: its name and its bytes in base64.
async function asPiece(f: File): Promise<{ name: string; data: string }> {
  const bytes = new Uint8Array(await f.arrayBuffer());
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return { name: f.name, data: btoa(binary) };
}
