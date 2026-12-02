# Workflows — page de la maquette

Source de la page `Workflows.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Les workflows de la ruche</title>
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
button:focus-visible,a:focus-visible{outline:2px solid #cac5ec;outline-offset:2px}
</style>
</helmet>
<div style="width: 1440px; height: 1000px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 20px 28px; display: flex; flex-direction: column; gap: 16px;">
  <header style="display: flex; align-items: center; gap: 18px;">
    <div style="display: flex; align-items: center; gap: 10px;">
      <img src="/_blob/947190d74575c968612f0006924ea8c6" alt="" style="width: 34px; height: 34px; border-radius: 8px; object-fit: cover;">
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 20px; font-weight: 700;">rag3weaver</span>
    </div>
    <nav aria-label="Sections" style="display: flex; gap: 4px;">
      <a href="Accueil.dc.html" style="padding: 8px 14px; border-radius: 8px; font-size: 14px; text-decoration: none; color: #cac5ec;">Ruche</a>
      <a href="Workflows.dc.html" aria-current="page" style="padding: 8px 14px; border-radius: 8px; font-size: 14px; text-decoration: none; color: #110f1b; background: #cac5ec; font-weight: 600;">Workflows</a>
      <span style="padding: 8px 14px; font-size: 14px; color: #ab9dd3;">Mémoire <span style="font-size: 11px; padding: 1px 6px; border-radius: 999px; border: 1px solid #34314d;">bientôt</span></span>
      <span style="padding: 8px 14px; font-size: 14px; color: #ab9dd3;">Paramètres</span>
    </nav>
  </header>

  <div style="display: flex; justify-content: space-between; align-items: flex-end; gap: 16px;">
    <div style="display: flex; flex-direction: column; gap: 4px;">
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 28px; font-weight: 700;">Comment travaillent tes agents</h1>
      <span style="font-size: 14px; color: #ab9dd3;">Chaque carte est un workflow qui tourne en ce moment. Ouvre-le pour le voir vivre, le régler ou le modifier, sans recompiler.</span>
    </div>
    <div style="display: flex; gap: 8px;">
      <sc-for list="{{filters}}" as="f" hint-placeholder-count="4">
        <button type="button" onClick="{{f.pick}}" style="{{f.style}}">{{f.label}}</button>
      </sc-for>
    </div>
  </div>

  <div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px;">
    <sc-for list="{{cards}}" as="c" hint-placeholder-count="6">
      <article style="display: flex; flex-direction: column; gap: 10px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 8px;">
          <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.08em; text-transform: uppercase; color: #ab9dd3;">{{c.kind}}</span>
          <span style="{{c.badgeStyle}}">{{c.badge}}</span>
        </div>
        <span style="font-family: 'Chakra Petch', sans-serif; font-size: 19px; font-weight: 600;">{{c.title}}</span>
        <span style="font-size: 13px; color: #cac5ec; line-height: 1.45;">{{c.about}}</span>
        <div style="display: flex; align-items: center; flex-wrap: wrap; gap: 3px; padding: 8px; border-radius: 8px; background: #110f1b;">
          <sc-for list="{{c.steps}}" as="n" hint-placeholder-count="5">
            <span style="{{n.style}}">{{n.label}}</span>
            <sc-if value="{{n.arrow}}" hint-placeholder-val="{{ true }}"><span aria-hidden="true" style="color: #34314d; font-size: 11px;">→</span></sc-if>
          </sc-for>
        </div>
        <div style="display: flex; flex-direction: column; gap: 3px; font-size: 12px; color: #ab9dd3;">
          <span>{{c.where}}</span>
          <span>{{c.runs}}</span>
        </div>
        <div style="display: flex; gap: 8px; margin-top: auto;">
          <a href="{{c.link}}" style="padding: 7px 14px; border-radius: 8px; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 13px; text-decoration: none;">Ouvrir le graphe</a>
          <span style="padding: 7px 12px; border-radius: 8px; border: 1px solid #34314d; font-size: 13px; color: #ab9dd3;">{{c.file}}</span>
        </div>
      </article>
    </sc-for>
  </div>

  <div style="display: flex; gap: 12px; align-items: center; padding: 14px 16px; border-radius: 12px; border: 1px dashed #34314d;">
    <span style="font-size: 14px;">Un workflow à toi ?</span>
    <span style="font-size: 13px; color: #ab9dd3;">Pars d'un gabarit ou d'une page vide : l'éditeur écrit le .mmd, et ton graphe devient aussitôt un outil pour tes agents.</span>
    <span style="margin-left: auto; padding: 7px 14px; border-radius: 8px; border: 1px solid #34314d; font-size: 13px; color: #ab9dd3;">Nouveau workflow · bientôt</span>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1000}}'>
const WF = [
  { kind: 'agent', title: 'L’agent de code', about: 'Un tour de l’équipier : l’éclaireur de l’index, les pas, les outils, l’atterrissage et le compte rendu.', steps: ['éclaireur', 'pas', 'outils', 'atterrir', 'compte rendu'], at: 2, where: '3 instances · tisserande, Quête : les véhicules, rag3weaver', runs: '41 tours aujourd’hui · 2 en cours', link: 'Agent.dc.html', file: 'at_turn.mmd', badge: 'en cours', tag: 'agents' },
  { kind: 'équipe', title: 'La boucle de revue', about: 'Un ticket passe « à relire » : un relecteur le prend, les bloquants repartent au codeur, puis l’agent de merge.', steps: ['à relire', 'qui relit ?', 'revue', 'bloquants ?', 'merge'], at: 2, where: '2 instances · tisserande, rag3weaver', runs: '6 revues aujourd’hui · 1 en cours', link: 'Revue.dc.html', file: 'at_ticket_review.mmd', badge: 'en cours', tag: 'equipes' },
  { kind: 'équipe', title: 'L’agent de merge', about: 'Un agent par PR, avec la description et toute la boucle de revue ; il t’écrit son résumé et te répond.', steps: ['résumé', 'questions', 'merge'], at: 0, where: '1 instance · tisserande', runs: '1 PR t’attend', link: 'Merge.dc.html', file: 'at_pr_ready.mmd', badge: 't’attend', tag: 'equipes' },
  { kind: 'mémoire', title: 'L’archiviste', about: 'Range chaque conversation en fiches : sujets, fiches candidates, décision, écriture, liens aux sources.', steps: ['tranche', 'sujets', 'candidates', 'décider', 'ranger'], at: -1, where: '1 instance · toute la ruche', runs: '7 fiches cette nuit · 1 proposition de modification', link: 'Archiviste.dc.html', file: 'archive_slice_core.mmd', badge: 'propose', tag: 'memoire' },
  { kind: 'données', title: 'Le catalogue xlsx', about: 'Assemblé par l’agent de la quête : lire, profiler, classer les champs, normaliser les valeurs, ingérer.', steps: ['lire', 'profiler', 'classer', 'normaliser', 'ingérer'], at: 2, where: '1 instance · Quête : les véhicules', runs: 'assemblé ce matin par @ingestion', link: 'Agent.dc.html', file: 'catalog_ingest.mmd', badge: 'en cours', tag: 'donnees' },
  { kind: 'gabarit · équipe support', title: 'Les tickets depuis les mails', about: 'Chaque mail client est classé, rattaché à un ticket ou en ouvre un, et reçoit une réponse proposée ; une table dit quand elle part seule.', steps: ['mail', 'classer', 'ticket', 'rédiger', 'règles', 'envoyer'], at: 4, where: '1 instance · boîte support@ · Quête : les véhicules', runs: '12 mails aujourd’hui · 3 réponses t’attendent', link: 'Mails.dc.html', file: 'mail_to_ticket.mmd', badge: 't’attend', tag: 'equipes' },
  { kind: 'orchestration', title: 'L’orchestrateur assigne', about: 'Sur chaque ticket créé ou débloqué : les dépendances d’abord, puis la file de priorité, puis qui le prend, par affinité et selon la capacité.', steps: ['ticket', 'dépendances', 'priorité', 'qui ?', 'assigner'], at: 3, where: '1 instance · toute la ruche', runs: '9 tickets assignés aujourd’hui · 1 attend #52', link: 'Dispatch.dc.html', file: 'at_ticket_ready.mmd', badge: 'en cours', tag: 'equipes' },
  { kind: 'orchestration', title: 'La quête', about: 'Le super-orchestrateur : il découpe le but en lots, forme les équipes, prend des captures et écrit le récapitulatif.', steps: ['but', 'lots', 'équipes', 'captures', 'récap'], at: 2, where: '1 instance · Quête : les véhicules', runs: '4 lots ouverts · 12 captures', link: 'Matin.dc.html', file: 'quest.mmd', badge: 'bientôt', tag: 'equipes' }
];
const FILTERS = [['tous', 'Tous'], ['agents', 'Agents'], ['equipes', 'Équipes'], ['memoire', 'Mémoire'], ['donnees', 'Données']];
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { tag: 'tous' }; }
  renderVals() {
    const st = this.state;
    const badge = (b) => {
      const c = b === 't’attend' ? '#d6b86a' : (b === 'propose' ? '#b763bd' : (b === 'bientôt' ? '#ab9dd3' : '#8fc9a8'));
      return "font-family: 'JetBrains Mono', monospace; font-size: 11px; padding: 2px 9px; border-radius: 999px; border: 1px solid " + c + '; color: ' + c + ';';
    };
    const cards = WF.filter((w) => st.tag === 'tous' || w.tag === st.tag).map((w) => Object.assign({}, w, {
      badgeStyle: badge(w.badge),
      steps: w.steps.map((label, i) => ({ label, arrow: i < w.steps.length - 1,
        style: "font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 2px 6px; border-radius: 5px; " + (i === w.at ? 'background: #b763bd; color: #110f1b; font-weight: 700;' : (i < w.at ? 'border: 1px solid #3c5a4b; color: #8fc9a8;' : 'border: 1px solid #34314d; color: #ab9dd3;')) }))
    }));
    const filters = FILTERS.map(([id, label]) => ({ label, pick: () => this.setState({ tag: id }),
      style: 'padding: 7px 12px; border-radius: 8px; font-size: 13px; cursor: pointer; color: ' + (st.tag === id ? '#110f1b' : '#ebe8f8') + '; background: ' + (st.tag === id ? '#cac5ec' : 'transparent') + '; border: 1px solid ' + (st.tag === id ? '#cac5ec' : '#34314d') + ';' }));
    return { cards, filters };
  }
}
</script>
</body>
</html>

````
