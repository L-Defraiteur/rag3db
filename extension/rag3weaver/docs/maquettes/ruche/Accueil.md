# Accueil — page de la maquette

Source de la page `Accueil.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>L'accueil de la ruche</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600;700&amp;family=IBM+Plex+Sans:wght@400;500;600&amp;family=JetBrains+Mono:wght@400;500;700&amp;display=swap">
<style>
body{margin:0;background:#110f1b}
a{color:#cac5ec}a:hover{color:#8fc9a8}
button:focus-visible,a:focus-visible,input:focus-visible{outline:2px solid #cac5ec;outline-offset:2px}
</style>
</helmet>
<div style="width: 1440px; height: 1000px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 20px 28px; display: flex; flex-direction: column; gap: 14px;">

  <header style="display: flex; align-items: center; gap: 18px;">
    <div style="display: flex; align-items: center; gap: 10px; flex-shrink: 0;">
      <img src="/_blob/947190d74575c968612f0006924ea8c6" alt="" style="width: 34px; height: 34px; border-radius: 8px; object-fit: cover;">
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 20px; font-weight: 700;">rag3weaver</span>
    </div>
    <nav aria-label="Sections" style="display: flex; gap: 4px; flex-shrink: 0;">
      <a href="Accueil.dc.html" aria-current="page" style="padding: 8px 14px; border-radius: 8px; font-size: 14px; text-decoration: none; color: #110f1b; background: #cac5ec; font-weight: 600;">Ruche</a>
      <a href="Workflows.dc.html" style="padding: 8px 14px; border-radius: 8px; font-size: 14px; text-decoration: none; color: #cac5ec;">Workflows</a>
      <span style="padding: 8px 10px; font-size: 14px; color: #ab9dd3;">Mémoire <span style="font-size: 11px; padding: 1px 6px; border-radius: 999px; border: 1px solid #34314d;">bientôt</span></span>
      <span style="padding: 8px 10px; font-size: 14px; color: #ab9dd3;">Paramètres</span>
    </nav>
    <form onSubmit="{{ask}}" style="flex-grow: 1; display: flex; gap: 8px; align-items: center; padding: 6px 6px 6px 14px; border-radius: 12px; background: #1a1827; border: 1px solid #34314d;">
      <label for="demande" style="position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0);">Dis ce que tu veux</label>
      <input id="demande" value="{{draft}}" onChange="{{type}}" placeholder="Dis ce que tu veux : « corrige l'écran blanc », « une quête : la page des véhicules »…" style="flex-grow: 1; border: none; background: transparent; color: #ebe8f8; font-size: 15px; padding: 6px 0;">
      <button type="submit" style="padding: 8px 16px; border-radius: 8px; border: none; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 14px; cursor: pointer;">Lancer</button>
    </form>
    <div style="display: flex; flex-direction: column; align-items: flex-end; gap: 2px; flex-shrink: 0;">
      <span style="font-size: 11px; color: #ab9dd3;">aujourd'hui</span>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 15px;">[COÛT]</span>
    </div>
  </header>
  <sc-if value="{{hasNotice}}" hint-placeholder-val="{{ false }}">
    <div style="padding: 8px 14px; border-radius: 10px; background: #241f35; border: 1px solid #3c5a4b; font-size: 13px; color: #8fc9a8;">{{notice}}</div>
  </sc-if>

  <div style="display: flex; gap: 16px; flex-grow: 1; min-height: 0;">

    <nav aria-label="Projets et dépôts" style="flex: 0 0 230px; display: flex; flex-direction: column; gap: 6px; overflow: hidden;">
      <button type="button" onClick="{{toGlobal}}" style="{{globalStyle}}">
        <span style="font-weight: 600; font-size: 14px; color: #ebe8f8;">Vue globale</span>
        <span style="font-size: 12px; color: #ab9dd3;">tous les projets, tous les lots</span>
      </button>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: #ab9dd3; margin-top: 6px;">Projets</span>
      <sc-for list="{{projects}}" as="p" hint-placeholder-count="3">
        <div style="{{p.boxStyle}}">
          <button type="button" onClick="{{p.pick}}" style="display: flex; justify-content: space-between; align-items: baseline; gap: 6px; width: 100%; padding: 0; border: none; background: transparent; color: #ebe8f8; font: inherit; text-align: left; cursor: pointer;">
            <span style="font-weight: 600; font-size: 14px;">{{p.name}}</span>
            <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">{{p.count}}</span>
          </button>
          <sc-for list="{{p.repos}}" as="r" hint-placeholder-count="2">
            <button type="button" onClick="{{r.pick}}" style="{{r.style}}">
              <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{r.name}}</span>
              <span style="{{r.stateStyle}}">{{r.state}}</span>
            </button>
          </sc-for>
        </div>
      </sc-for>
      <button type="button" style="display: flex; flex-direction: column; align-items: flex-start; gap: 2px; padding: 9px 12px; border-radius: 10px; border: 1px dashed #34314d; background: transparent; color: #cac5ec; font: inherit; font-size: 13px; text-align: left; cursor: pointer;">
        <span>+ Nouveau projet, ou ajouter un dépôt</span>
        <span style="font-size: 11px; color: #ab9dd3;">Parcourir, ou choisir un dossier récent</span>
      </button>
    </nav>

    <main style="flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 10px;">
      <div style="display: flex; justify-content: space-between; align-items: center;">
        <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 20px; font-weight: 600;">{{boardTitle}}</h1>
        <div role="group" aria-label="Densité des cartes" style="display: flex; border: 1px solid #34314d; border-radius: 8px; overflow: hidden;">
          <button type="button" onClick="{{toCompact}}" style="{{compactStyle}}">Compactes</button>
          <button type="button" onClick="{{toNormal}}" style="{{normalStyle}}">Normales</button>
        </div>
      </div>
      <div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; flex-grow: 1; min-height: 0;">
        <sc-for list="{{columns}}" as="c" hint-placeholder-count="4">
          <section style="display: flex; flex-direction: column; gap: 8px; padding: 10px; border-radius: 12px; background: #1a1827; border: 1px solid #34314d; min-height: 0; overflow: hidden;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
              <span style="{{c.titleStyle}}">{{c.title}}</span>
              <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #ab9dd3;">{{c.count}}</span>
            </div>
            <sc-for list="{{c.cards}}" as="k" hint-placeholder-count="2">
              <article style="{{k.style}}">
                <button type="button" onClick="{{k.toggle}}" aria-expanded="{{k.open}}" style="display: flex; flex-direction: column; align-items: stretch; gap: 5px; width: 100%; padding: 0; border: none; background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer;">
                  <div style="display: flex; justify-content: space-between; gap: 6px; align-items: center;">
                    <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">{{k.ref}}</span>
                    <span style="display: flex; gap: 4px; align-items: center;">
                      <sc-if value="{{k.isUrgent}}" hint-placeholder-val="{{ false }}"><span style="font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 2px 7px; border-radius: 999px; background: #d6b86a; color: #110f1b; font-weight: 700;">urgent</span></sc-if>
                      <sc-if value="{{k.isLow}}" hint-placeholder-val="{{ false }}"><span style="font-family: 'JetBrains Mono', monospace; font-size: 10.5px; color: #ab9dd3;">bas</span></sc-if>
                      <span style="{{k.pillStyle}}">{{k.pill}}</span>
                    </span>
                  </div>
                  <span style="font-weight: 600; font-size: 14px; line-height: 1.3;">{{k.title}}</span>
                  <div style="display: flex; flex-wrap: wrap; gap: 4px;">
                    <sc-for list="{{k.repoTags}}" as="g" hint-placeholder-count="1">
                      <span style="font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 1px 7px; border-radius: 5px; background: #1a1827; border: 1px solid #34314d; color: #cac5ec;">{{g.name}}</span>
                    </sc-for>
                  </div>
                  <sc-if value="{{k.showMeta}}" hint-placeholder-val="{{ true }}">
                    <span style="font-size: 12px; color: #ab9dd3; line-height: 1.35;">{{k.meta}}</span>
                  </sc-if>
                </button>
                <sc-if value="{{k.open}}" hint-placeholder-val="{{ false }}">
                  <div style="display: flex; flex-direction: column; gap: 6px; padding-top: 8px; border-top: 1px solid #34314d;">
                    <span style="font-size: 13px; line-height: 1.45;">{{k.about}}</span>
                    <sc-if value="{{k.hasFlow}}" hint-placeholder-val="{{ false }}">
                      <div style="display: flex; flex-direction: column; gap: 5px; padding: 8px; border-radius: 8px; background: #1a1827;">
                        <div style="display: flex; justify-content: space-between; align-items: center;">
                          <span style="font-family: 'JetBrains Mono', monospace; font-size: 10.5px; letter-spacing: 0.08em; text-transform: uppercase; color: #ab9dd3;">{{k.flowName}}</span>
                          <a href="{{k.flowLink}}" style="font-size: 12px;">Voir le graphe</a>
                        </div>
                        <div style="display: flex; align-items: center; flex-wrap: wrap; gap: 3px;">
                          <sc-for list="{{k.flow}}" as="n" hint-placeholder-count="4">
                            <span style="{{n.style}}">{{n.label}}</span>
                            <sc-if value="{{n.arrow}}" hint-placeholder-val="{{ true }}"><span aria-hidden="true" style="color: #34314d; font-size: 11px;">→</span></sc-if>
                          </sc-for>
                        </div>
                      </div>
                    </sc-if>
                    <sc-for list="{{k.events}}" as="e" hint-placeholder-count="3">
                      <div style="display: flex; gap: 8px; font-size: 12px;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3; flex-shrink: 0;">{{e.at}}</span><span>{{e.text}}</span></div>
                    </sc-for>
                    <div style="display: flex; flex-wrap: wrap; gap: 6px; padding-top: 2px;">
                      <sc-for list="{{k.actions}}" as="a" hint-placeholder-count="2">
                        <sc-if value="{{a.isLink}}" hint-placeholder-val="{{ false }}"><a href="{{a.href}}" style="{{a.style}}">{{a.label}}</a></sc-if>
                        <sc-if value="{{a.isBtn}}" hint-placeholder-val="{{ true }}"><button type="button" style="{{a.style}}">{{a.label}}</button></sc-if>
                      </sc-for>
                    </div>
                  </div>
                </sc-if>
              </article>
            </sc-for>
          </section>
        </sc-for>
      </div>
    </main>

    <aside style="flex: 0 0 300px; display: flex; flex-direction: column; gap: 12px; min-height: 0;">
      <section aria-labelledby="oui" style="display: flex; flex-direction: column; gap: 8px; padding: 12px; border-radius: 12px; background: #1a1827; border: 1px solid #d6b86a;">
        <h2 id="oui" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600; color: #d6b86a;">Attend ton oui · {{askCount}}</h2>
        <sc-for list="{{asks}}" as="q" hint-placeholder-count="2">
          <div style="display: flex; flex-direction: column; gap: 6px; padding: 10px; border-radius: 10px; background: #241f35;">
            <span style="font-size: 13px; font-weight: 600;">{{q.title}}</span>
            <span style="font-size: 12px; color: #ab9dd3; line-height: 1.4;">{{q.why}}</span>
            <div style="display: flex; gap: 6px;">
              <button type="button" onClick="{{q.no}}" style="padding: 6px 12px; border-radius: 7px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 13px; cursor: pointer;">Non</button>
              <button type="button" onClick="{{q.yes}}" style="padding: 6px 12px; border-radius: 7px; border: none; background: #8fc9a8; color: #110f1b; font-weight: 600; font-size: 13px; cursor: pointer;">Oui</button>
            </div>
          </div>
        </sc-for>
        <sc-if value="{{noAsk}}" hint-placeholder-val="{{ false }}">
          <span style="font-size: 13px; color: #ab9dd3;">Rien n'attend ton oui. Les agents continuent.</span>
        </sc-if>
      </section>

      <section aria-labelledby="equipes" style="display: flex; flex-direction: column; gap: 8px; padding: 12px; border-radius: 12px; background: #1a1827; border: 1px solid #34314d;">
        <h2 id="equipes" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Les équipes</h2>
        <sc-for list="{{teams}}" as="t" hint-placeholder-count="3">
          <div style="display: flex; align-items: center; gap: 10px; font-size: 13px;">
            <span style="{{t.dotStyle}}"></span>
            <span style="font-weight: 600; min-width: 64px;">{{t.name}}</span>
            <span style="color: #ab9dd3;">{{t.doing}}</span>
          </div>
        </sc-for>
      </section>

      <section aria-labelledby="nuit" style="display: flex; flex-direction: column; gap: 6px; padding: 12px; border-radius: 12px; background: #1a1827; border: 1px solid #34314d; flex-grow: 1; min-height: 0; overflow: hidden;">
        <div style="display: flex; justify-content: space-between; align-items: center;">
          <h2 id="nuit" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Le fil</h2>
          <a href="Matin.dc.html" style="font-size: 12px;">Le récapitulatif de la nuit</a>
        </div>
        <sc-for list="{{feed}}" as="f" hint-placeholder-count="6">
          <div style="display: flex; gap: 8px; font-size: 12px; line-height: 1.4;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3; flex-shrink: 0;">{{f.at}}</span><span>{{f.text}}</span></div>
        </sc-for>
      </section>
    </aside>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1000}}'>
const PROJECTS = [
  { id: 'tisserande', name: 'tisserande', repos: [['tisserande', 'index à jour', 'ok'], ['tisserande-docs', 'index à jour', 'ok']] },
  { id: 'quete', name: 'Quête : les véhicules', repos: [['site-vehicules', 'index en cours 64 %', 'busy'], ['catalogue-xlsx', 'index à jour', 'ok']] },
  { id: 'r3w', name: 'rag3weaver', repos: [['rag3db', 'index à jour', 'ok'], ['codeparsers', 'index à jour', 'ok']] }
];
const FLOWS = {
  code: { name: 'le tour de l’agent', link: 'Agent.dc.html', steps: ['éclaireur', 'pas', 'outils', 'atterrir', 'compte rendu'] },
  catalog: { name: 'le DAG du catalogue', link: 'Agent.dc.html', steps: ['lire', 'profiler', 'classer', 'normaliser', 'ingérer'] },
  review: { name: 'la boucle de revue', link: 'Revue.dc.html', steps: ['à relire', 'qui relit ?', 'revue', 'bloquants ?', 'merge'] },
  merge: { name: 'l’agent de merge', link: 'Merge.dc.html', steps: ['résumé', 'questions', 'merge'] }
};
const TICKETS = [
  { id: 51, prio: 'bas', project: 'tisserande', repos: ['tisserande'], col: 'todo', title: 'Exposer la graine du Scatter', team: 'Feature', agent: '', pill: 'à prendre', about: 'La remarque mineure de la revue de #42 : le paramètre seed n’est pas dans le panneau d’inspection.', events: [['09:12', 'ouvert par l’agent de merge de la PR #18']], actions: ['Assigner', 'Ouvrir le fil'] },
  { id: 53, prio: 'normal', deps: [52], project: 'quete', repos: ['site-vehicules'], col: 'todo', title: 'Filtres prix et carburant', team: 'Feature', agent: '', pill: 'attend #52', about: 'Sur la page des véhicules : un curseur de prix et une liste de carburants, tirés du catalogue. Il dépend de l’ingestion : l’orchestrateur l’ouvrira à la fermeture de #52.', events: [['08:41', 'l’orchestrateur : attend #52, encore ouvert'], ['08:40', 'découpé de la quête par l’orchestrateur']], actions: ['Assigner', 'Ouvrir le fil'] },
  { id: 44, prio: 'normal', project: 'tisserande', repos: ['tisserande', 'tisserande-docs'], col: 'todo', title: 'Le modèle 3D du tutoriel', team: 'Support', agent: '', pill: 'bloqué', about: 'Il manque le fichier du modèle 3D ; l’agent attend que tu le déposes.', events: [['03:20', 'bloqué : fichier introuvable']], actions: ['Déposer le fichier', 'Ouvrir le fil'] },
  { id: 52, prio: 'normal', project: 'quete', repos: ['catalogue-xlsx', 'site-vehicules'], col: 'doing', title: 'Ingérer le catalogue xlsx', team: 'Feature', agent: '@ingestion', pill: 'en cours', flow: 'catalog', at: 2, about: 'Un seul lot sur deux dépôts : le DAG d’ingestion dans catalogue-xlsx, la recherche branchée dans site-vehicules.', events: [['09:31', 'profil : 14 colonnes sur 18'], ['09:28', 'onglets lus : Citadines, SUV'], ['09:20', 'DAG assemblé par l’agent']], actions: ['Ouvrir le fil', 'Voir le diff'] },
  { id: 50, prio: 'normal', project: 'quete', repos: ['site-vehicules'], col: 'doing', title: 'La galerie photo d’un véhicule', team: 'Feature', agent: '@interface', pill: 'en cours', flow: 'code', at: 2, about: 'Une galerie à vignettes, la première photo du catalogue en grand.', events: [['09:25', 'capture de la page ajoutée au fil'], ['09:10', 'composant créé']], actions: ['Ouvrir le fil', 'Voir la capture'] },
  { id: 49, prio: 'normal', project: 'r3w', repos: ['rag3db'], col: 'doing', title: 'Le plafond de dépenses par défaut', team: 'Support', agent: '@codeur-2', pill: 'en cours', flow: 'code', at: 1, about: 'Sans fichier de prix dans la config, l’hôte prend ceux du gabarit livré.', events: [['09:30', 'témoin rouge vu'], ['09:05', 'pris par @codeur-2']], actions: ['Ouvrir le fil', 'Voir le diff'] },
  { id: 47, prio: 'urgent', project: 'tisserande', repos: ['tisserande'], col: 'review', title: 'L’écran blanc sans WebGPU', team: 'Support', agent: '@relecteur-2', pill: 'tour 1', flow: 'review', at: 2, about: 'Le repli sur WebGL quand aucun adaptateur WebGPU ne répond.', events: [['09:22', 'revue en cours par @relecteur-2'], ['09:02', 'passé « à relire »']], actions: ['Voir la revue', 'Ouvrir le fil'] },
  { id: 42, prio: 'normal', project: 'tisserande', repos: ['tisserande', 'tisserande-docs'], col: 'merge', title: 'Le nœud Scatter', team: 'Feature', agent: 'agent de merge', pill: 'CI verte', flow: 'merge', at: 0, about: 'PR #18 : deux tours de revue, approuvée ; l’agent de merge t’a écrit son résumé.', events: [['08:55', 'approuvée au tour 2'], ['08:56', 'agent de merge lancé']], actions: ['Merger', 'Lui parler'] }
];
const LINKS = { 'Ouvrir le fil': 'Fil.dc.html', 'Lui parler': 'Merge.dc.html', 'Voir la revue': 'Revue.dc.html' };
const COLS = [
  { id: 'todo', title: 'À faire', color: '#cac5ec' },
  { id: 'doing', title: 'En cours', color: '#b763bd' },
  { id: 'review', title: 'À relire', color: '#d6b86a' },
  { id: 'merge', title: 'Prêt à merger', color: '#8fc9a8' }
];
const ASKS = [
  { id: 'three', project: 'tisserande', title: 'Mettre Three.js à jour (0.187.0)', why: 'Le correcteur de #47 en a besoin pour le repli WebGL ; la mise à jour touche le package.json.' },
  { id: 'fiches', project: 'r3w', title: 'Créer 3 fiches de mémoire', why: 'L’archiviste a trouvé 3 sujets sans fiche proche cette nuit.' }
];
const FEED = [
  ['09:31', '@ingestion : profil du catalogue, 14 colonnes sur 18', 'quete'],
  ['09:30', '@codeur-2 : témoin rouge vu sur #49', 'r3w'],
  ['09:25', '@interface : une capture de la galerie', 'quete'],
  ['09:22', '@relecteur-2 relit #47', 'tisserande'],
  ['08:56', 'l’agent de merge de la PR #18 t’attend', 'tisserande'],
  ['08:40', 'l’orchestrateur a découpé la quête en 4 tickets', 'quete'],
  ['03:20', '#44 bloqué : il manque un fichier', 'tisserande']
];
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { project: null, repo: null, open: 52, compact: false, asks: ASKS.map((a) => a.id), draft: '', notice: '' }; }
  renderVals() {
    const st = this.state;
    const pill = (p) => {
      const c = (p === 'bloqué' || p.indexOf('attend') === 0) ? '#d6b86a' : (p === 'CI verte' ? '#8fc9a8' : (p === 'à prendre' ? '#ab9dd3' : '#cac5ec'));
      return "font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 2px 8px; border-radius: 999px; border: 1px solid " + c + '; color: ' + c + '; white-space: nowrap;';
    };
    const inScope = (t) => (!st.project || t.project === st.project) && (!st.repo || (t.repos || []).indexOf(st.repo) >= 0);
    const projects = PROJECTS.map((p) => {
      const on = st.project === p.id;
      const n = TICKETS.filter((t) => t.project === p.id).length;
      return {
        name: p.name, count: n + ' lots',
        pick: () => this.setState({ project: p.id, repo: null }),
        boxStyle: 'display: flex; flex-direction: column; gap: 4px; padding: 9px 10px; border-radius: 10px; background: ' + (on ? '#241f35' : 'transparent') + '; border: 1px solid ' + (on ? '#b763bd' : '#34314d') + ';',
        repos: p.repos.map(([name, state, kind]) => {
          const ron = on && st.repo === name;
          return { name, state,
            pick: () => this.setState({ project: p.id, repo: ron ? null : name }),
            stateStyle: 'font-size: 11px; color: ' + (kind === 'busy' ? '#d6b86a' : '#8fc9a8') + ';',
            style: 'display: flex; justify-content: space-between; align-items: baseline; gap: 6px; width: 100%; padding: 4px 6px; border-radius: 6px; font: inherit; text-align: left; cursor: pointer; color: #cac5ec; background: ' + (ron ? '#34314d' : 'transparent') + '; border: none;' };
        })
      };
    });
    const visible = TICKETS.filter(inScope);
    const columns = COLS.map((c) => {
      const RANK = { urgent: 0, normal: 1, bas: 2 };
      const cards = visible.filter((t) => t.col === c.id).sort((x, y) => (RANK[x.prio] - RANK[y.prio]) || (x.id - y.id)).map((t) => {
        const open = st.open === t.id;
        const f = t.flow ? FLOWS[t.flow] : null;
        const proj = PROJECTS.find((x) => x.id === t.project);
        return {
          ref: '#' + t.id + (st.project ? '' : ' · ' + proj.name), title: t.title, isUrgent: t.prio === 'urgent', isLow: t.prio === 'bas', pill: t.pill, pillStyle: pill(t.pill), open,
          repoTags: (t.repos || []).map((r) => ({ name: r })),
          showMeta: !st.compact || open,
          meta: t.team + (t.agent ? ' · ' + t.agent : ' · personne encore'),
          about: t.about,
          hasFlow: !!f, flowName: f ? f.name : '', flowLink: f ? f.link : '#',
          flow: f ? f.steps.map((label, i) => ({ label, arrow: i < f.steps.length - 1,
            style: "font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 2px 6px; border-radius: 5px; " + (i === t.at ? 'background: #b763bd; color: #110f1b; font-weight: 700;' : (i < t.at ? 'border: 1px solid #3c5a4b; color: #8fc9a8;' : 'border: 1px solid #34314d; color: #ab9dd3;')) })) : [],
          events: t.events.map((e) => ({ at: e[0], text: e[1] })),
          actions: t.actions.map((a, i) => ({ label: a, href: LINKS[a] || '#', isLink: !!LINKS[a], isBtn: !LINKS[a], style: 'padding: 5px 10px; border-radius: 7px; font-size: 12px; text-decoration: none; display: inline-block; cursor: pointer; ' + (i === 0 ? 'border: none; background: #b763bd; color: #110f1b; font-weight: 600;' : 'border: 1px solid #34314d; background: transparent; color: #ebe8f8;') })),
          toggle: () => this.setState({ open: open ? null : t.id }),
          style: 'display: flex; flex-direction: column; gap: 6px; padding: ' + (st.compact && !open ? '8px 10px' : '10px 12px') + '; border-radius: 10px; background: ' + (open ? '#2a2238' : '#241f35') + '; border: 1px solid ' + (open ? '#b763bd' : '#34314d') + ';'
        };
      });
      return { title: c.title, count: cards.length, cards, titleStyle: "font-family: 'Chakra Petch', sans-serif; font-size: 14px; font-weight: 600; color: " + c.color + ';' };
    });
    const btn = (on) => 'padding: 6px 12px; border: none; font-size: 13px; cursor: pointer; color: ' + (on ? '#110f1b' : '#ebe8f8') + '; background: ' + (on ? '#cac5ec' : 'transparent') + ';';
    const askIn = (a) => !st.project || a.project === st.project;
    const asks = ASKS.filter((a) => st.asks.indexOf(a.id) >= 0 && askIn(a)).map((a) => ({
      title: a.title, why: a.why,
      yes: () => this.setState({ asks: st.asks.filter((x) => x !== a.id), notice: 'Accepté : « ' + a.title + ' ». L’agent reprend.' }),
      no: () => this.setState({ asks: st.asks.filter((x) => x !== a.id), notice: 'Refusé : « ' + a.title + ' ». L’agent cherche une autre voie.' })
    }));
    const TEAMS = [
      { name: 'Feature', color: '#b763bd' }, { name: 'Support', color: '#d6b86a' }, { name: 'Produit', color: '#8fc9a8' }
    ];
    const teams = TEAMS.map((t) => {
      const mine = visible.filter((x) => x.team === t.name && x.agent);
      return { name: t.name, doing: mine.length ? mine.length + ' agent' + (mine.length > 1 ? 's' : '') + ' · ' + mine.map((x) => '#' + x.id).join(', ') : 'au repos ici',
        dotStyle: 'width: 10px; height: 10px; border-radius: 50%; background: ' + (mine.length ? t.color : '#34314d') + '; flex-shrink: 0;' };
    });
    const proj = PROJECTS.find((x) => x.id === st.project);
    return {
      projects, columns, asks, teams,
      globalStyle: 'display: flex; flex-direction: column; align-items: flex-start; gap: 2px; padding: 9px 12px; border-radius: 10px; font: inherit; text-align: left; cursor: pointer; background: ' + (!st.project ? '#241f35' : 'transparent') + '; border: 1px solid ' + (!st.project ? '#b763bd' : '#34314d') + ';',
      toGlobal: () => this.setState({ project: null, repo: null }),
      boardTitle: !proj ? 'Tous les lots, tous les projets' : (st.repo ? proj.name + ' · ' + st.repo : proj.name + ' · tous ses dépôts'),
      compactStyle: btn(st.compact), normalStyle: btn(!st.compact),
      toCompact: () => this.setState({ compact: true }), toNormal: () => this.setState({ compact: false }),
      askCount: asks.length, noAsk: asks.length === 0,
      feed: FEED.filter((f) => !st.project || f[2] === st.project).map((f) => ({ at: f[0], text: f[1] })),
      draft: st.draft, type: (e) => this.setState({ draft: e.target.value }),
      ask: (e) => { e.preventDefault(); const t = st.draft.trim(); if (!t) return; this.setState({ draft: '', notice: 'L’orchestrateur prend « ' + t + ' »' + (proj ? ' pour ' + proj.name : '') + ' : il en fait des lots et forme l’équipe.' }); },
      hasNotice: !!st.notice, notice: st.notice
    };
  }
}
</script>
</body>
</html>

````
