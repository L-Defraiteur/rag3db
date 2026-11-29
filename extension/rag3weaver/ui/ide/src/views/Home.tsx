import { FolderOpen, FolderTree, Server, GitBranch, History, MessageSquare, Scale, Workflow, Zap, FileDiff } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { displayName, fetchState, type Backend, type HostState } from "@/lib/host";
import { SearchBox } from "@/components/SearchBox";
import { Agents, NeedsAttention } from "@/views/Agents";
import { Board } from "@/views/Board";
import { Button } from "@/components/ui/button";
import { useState } from "react";

// **L'accueil** : les dépôts de l'hôte, chacun avec ses vues et ses tâches (Lucie, 8
// novembre 2026 : l'accueil parle en dépôts, comme la barre du chat). Une carte se nomme
// par son dépôt et sa branche (`displayName`), le chemin du manifeste n'est qu'en
// infobulle, une tâche se dit par son worktree (sa branche `agent/<nom>`) ; « backend »
// ne paraît pas à l'écran. Repères des témoins : `#vue h1` « Dépôts », `.depot[data-backend]`
// et son `.nom`, `.worktree`, un lien `/ide/code/<id>/arbre/` par dépôt.
export function Home({ state }: { state: HostState }) {
  const backends = state.backends ?? [];
  if (!backends.length) {
    // **How to open a project** (scenario 2 of the night of 20 November 2026): a newcomer who reads only the IDE
    // stopped at this page. It sends to the field « Ouvrir un dossier » (« atelier » means nothing to a user).
    return (
      <>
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
      </>
    );
  }
  const principals = backends.filter((b) => !b.tache);
  const tasksOf = (b: Backend) => backends.filter((t) => t.tache && t.tache.parent === b.id);
  // **The hive's home** (29 November 2026, the mock-up « L'accueil de la ruche », validated by Lucie): the
  // repositories on the left, the board in the middle, what waits for a yes and the teams on the right. The pieces the
  // host does not serve yet stay in place, saying « bientôt ».
  return (
    <div className="ruche grid gap-4 lg:[grid-template-columns:16rem_minmax(0,1fr)_20rem]">
      <div className="lg:col-span-3 flex flex-wrap items-center gap-2" data-home-header>
        <Soon id="ask" label="Dis ce que tu veux" what="Une demande en une phrase, et une tâche s'ouvre sur le bon dépôt : pour l'instant, le chat d'un dépôt le fait." />
        <Soon id="cost-today" label="Le coût du jour" what="Ce que les modèles payants ont coûté aujourd'hui, tiré du registre des dépenses." />
      </div>
      <div className="min-w-0 space-y-3" data-home-repos>
        <h1 className="text-xl font-semibold">Dépôts</h1>
        <ul id="dossiers-ouverts" className="liste grid gap-2">
          {principals.map((b) => (
            <li key={b.id} className="depot dossier rounded-lg border p-2 space-y-1" data-backend={b.id} title={b.repo ?? undefined}>
              <div className="flex items-center gap-2 text-sm font-medium">
                <a href={`/ide/code/${b.id}/arbre/`} className="nom hover:underline truncate" title={b.manifest}>
                  {displayName(b)}
                </a>
                <Badge variant={b.open ? "default" : "secondary"} className="ml-auto">{b.open ? "chargé" : "non chargé"}</Badge>
              </div>
              {(b.template_drift ?? []).length ? (
                <Badge variant="outline" title={b.template_drift!.join("\n")}>
                  {b.template_drift!.length} gabarit(s) local(aux) différent(s) du livré
                </Badge>
              ) : null}
              <SearchBox id={b.id} domId={principals.length === 1 ? "chercher" : `chercher-${b.id}`} />
              <div className="flex flex-wrap gap-x-3 gap-y-1 text-xs">
                <Link href={`/ide/code/${b.id}/chat`} icon={<MessageSquare className="size-3" />} label="chat" />
                <Link href={`/ide/code/${b.id}/taches/`} icon={<GitBranch className="size-3" />} label="tâches" />
                <Link href={`/ide/code/${b.id}/dag/`} icon={<Workflow className="size-3" />} label="graphes" />
                <Link href={`/ide/code/${b.id}/reactions/`} icon={<Zap className="size-3" />} label="réactions" />
                <Link href={`/ide/code/${b.id}/propositions/`} icon={<FileDiff className="size-3" />} label="propositions" />
                <Link href={`/ide/code/${b.id}/bilans`} icon={<Scale className="size-3" />} label="bilans" />
                <Link href={`/ide/code/${b.id}/recherches/`} icon={<History className="size-3" />} label="mes recherches" />
              </div>
              {tasksOf(b).map((t) => (
                <div key={t.id} className="flex flex-wrap items-center gap-x-2 gap-y-1 pt-1 text-xs">
                  <Badge variant="outline" className="pastille worktree" title={t.manifest}>
                    worktree {displayName(t)} · tâche {t.tache!.nom}
                  </Badge>
                  <Link href={`/ide/code/${t.id}/arbre/`} icon={<FolderTree className="size-3" />} label="son arbre" />
                  <Link href={`/ide/code/${t.id}/chat`} icon={<MessageSquare className="size-3" />} label="chat" />
                  <Link href={`/ide/code/${t.id}/bilans`} icon={<Scale className="size-3" />} label="bilans" />
                  <Link href={`/ide/code/${b.id}/taches/${encodeURIComponent(t.tache!.nom)}`} icon={<FileDiff className="size-3" />} label="relecture" />
                </div>
              ))}
            </li>
          ))}
        </ul>
        <OpenFolder />
        <p className="text-xs"><a href="/ide/poste" className="lien-poste inline-flex items-center gap-1 hover:underline"><Server className="size-3" /> Avancé : la plomberie du poste (hôtes, dépôts, vues ouvertes)</a></p>
      </div>
      <Board state={state} />
      <div className="min-w-0 space-y-4" data-home-side>
        {/* What waits for a yes (« À intervenir »), then the teams: the agents as a tree. */}
        <Agents state={state} />
        <Soon id="night-recap" label="Le fil, le récapitulatif de la nuit" what="Les fins de tâches et les notices des agents, par heure, depuis ta dernière visite." />
      </div>
    </div>
  );
}

/// A piece the host does not serve yet: in place, disabled, saying « bientôt » and what it will do.
function Soon({ id, label, what }: { id: string; label: string; what: string }) {
  return (
    <div className="inline-flex items-center gap-2 rounded-md border border-dashed px-3 py-1.5 text-sm text-muted-foreground" data-soon={id} aria-disabled="true" title={what}>
      <span>{label}</span>
      <span className="rounded bg-muted px-1 py-0.5 text-[10px] uppercase tracking-wide">bientôt</span>
    </div>
  );
}

function Link({ href, icon, label }: { href: string; icon: React.ReactNode; label: string }) {
  return (
    <a href={href} className="inline-flex items-center gap-1 text-foreground/80 hover:text-foreground hover:underline">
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
      <div className="flex gap-2">
        <input
          id="ouvrir-chemin"
          name="chemin"
          value={path}
          onChange={(e) => setPath(e.target.value)}
          placeholder="~/projets/mon-projet (absent ou vide : créé, avec git init)"
          className="flex-1 rounded-md border bg-background px-3 py-1.5 text-sm font-mono"
        />
        <Button type="submit" disabled={busy || !path.trim()}>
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
