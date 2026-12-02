# Fil — page de la maquette

Source de la page `Fil.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Le fil d'un ticket</title>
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
  <header style="display: flex; align-items: center; gap: 16px;">
    <a href="Accueil.dc.html" style="font-size: 14px; flex-shrink: 0;">← La ruche</a>
    <div style="display: flex; flex-direction: column; gap: 3px; flex-grow: 1;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #ab9dd3;">#52 · Quête : les véhicules · catalogue-xlsx + site-vehicules</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 24px; font-weight: 700;">Ingérer le catalogue xlsx</h1>
    </div>
    <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; padding: 4px 12px; border-radius: 999px; border: 1px solid #b763bd; color: #cac5ec;">{{status}}</span>
  </header>

  <div style="display: flex; gap: 16px; flex-grow: 1; min-height: 0;">
    <section aria-label="Le fil" style="flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 10px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <div style="flex-grow: 1; display: flex; flex-direction: column; justify-content: flex-end; gap: 10px; overflow: hidden;">
        <sc-for list="{{items}}" as="m" hint-placeholder-count="6">
          <div style="{{m.wrapStyle}}">
            <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">{{m.who}} · {{m.at}}</span>
            <sc-if value="{{m.isText}}" hint-placeholder-val="{{ true }}">
              <div style="{{m.bubbleStyle}}">{{m.text}}</div>
            </sc-if>
            <sc-if value="{{m.isTool}}" hint-placeholder-val="{{ false }}">
              <button type="button" onClick="{{m.toggle}}" aria-expanded="{{m.open}}" style="display: flex; flex-direction: column; align-items: stretch; gap: 6px; max-width: 80%; padding: 8px 12px; border-radius: 10px; background: #110f1b; border: 1px solid #34314d; color: inherit; font: inherit; text-align: left; cursor: pointer;">
                <span style="display: flex; justify-content: space-between; gap: 10px; font-family: 'JetBrains Mono', monospace; font-size: 12px;"><span style="color: #8fc9a8;">{{m.tool}}</span><span style="color: #ab9dd3;">{{m.toolSum}}</span></span>
                <sc-if value="{{m.open}}" hint-placeholder-val="{{ false }}">
                  <span style="font-family: 'JetBrains Mono', monospace; font-size: 11.5px; color: #cac5ec; white-space: pre-wrap; line-height: 1.5;">{{m.toolOut}}</span>
                </sc-if>
              </button>
            </sc-if>
            <sc-if value="{{m.isGraph}}" hint-placeholder-val="{{ false }}">
              <div style="display: flex; flex-direction: column; gap: 6px; max-width: 80%; padding: 10px 12px; border-radius: 10px; background: #241f35; border: 1px solid #34314d;">
                <div style="display: flex; justify-content: space-between; gap: 10px; align-items: center;">
                  <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #cac5ec;">catalog_ingest.mmd · 8 nœuds · validé</span>
                  <a href="Agent.dc.html" style="font-size: 12px;">Voir le graphe</a>
                </div>
                <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 3px;">
                  <sc-for list="{{m.steps}}" as="n" hint-placeholder-count="5">
                    <span style="{{n.style}}">{{n.label}}</span>
                    <sc-if value="{{n.arrow}}" hint-placeholder-val="{{ true }}"><span aria-hidden="true" style="color: #34314d; font-size: 11px;">→</span></sc-if>
                  </sc-for>
                </div>
              </div>
            </sc-if>
            <sc-if value="{{m.isSchema}}" hint-placeholder-val="{{ false }}">
              <div style="display: flex; flex-direction: column; gap: 4px; max-width: 80%; padding: 10px 12px; border-radius: 10px; background: #241f35; border: 1px solid #34314d;">
                <span style="font-size: 12px; color: #ab9dd3;">Le schéma proposé, 5 champs sur 14 :</span>
                <sc-for list="{{m.rows}}" as="r" hint-placeholder-count="5">
                  <div style="display: flex; gap: 10px; font-size: 13px;"><span style="min-width: 110px; font-weight: 600;">{{r.name}}</span><span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #8fc9a8; min-width: 70px;">{{r.type}}</span><span style="color: #ab9dd3;">{{r.note}}</span></div>
                </sc-for>
              </div>
            </sc-if>
            <sc-if value="{{m.isAsk}}" hint-placeholder-val="{{ false }}">
              <div style="display: flex; flex-direction: column; gap: 8px; max-width: 80%; padding: 10px 12px; border-radius: 10px; background: #241f35; border: 1px solid #d6b86a;">
                <span style="font-size: 13px; line-height: 1.45;">{{m.text}}</span>
                <sc-if value="{{m.pending}}" hint-placeholder-val="{{ true }}">
                  <div style="display: flex; gap: 6px;">
                    <button type="button" onClick="{{m.no}}" style="padding: 6px 12px; border-radius: 7px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 13px; cursor: pointer;">Corriger</button>
                    <button type="button" onClick="{{m.yes}}" style="padding: 6px 12px; border-radius: 7px; border: none; background: #8fc9a8; color: #110f1b; font-weight: 600; font-size: 13px; cursor: pointer;">Oui, ingère</button>
                  </div>
                </sc-if>
                <sc-if value="{{m.answered}}" hint-placeholder-val="{{ false }}">
                  <span style="font-size: 12px; color: #8fc9a8;">{{m.answer}}</span>
                </sc-if>
              </div>
            </sc-if>
          </div>
        </sc-for>
      </div>
      <form onSubmit="{{send}}" style="display: flex; gap: 10px;">
        <label for="msg" style="position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0);">Écrire dans le fil</label>
        <input id="msg" value="{{draft}}" onChange="{{type}}" placeholder="Écris à @ingestion, ou à toute l'équipe avec @feature…" style="flex-grow: 1; padding: 11px 14px; border-radius: 10px; border: 1px solid #34314d; background: #110f1b; color: #ebe8f8; font-size: 15px;">
        <button type="submit" style="padding: 11px 18px; border-radius: 10px; border: none; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 15px; cursor: pointer;">Envoyer</button>
      </form>
    </section>

    <aside style="flex: 0 0 320px; display: flex; flex-direction: column; gap: 12px;">
      <section aria-labelledby="ticket" style="display: flex; flex-direction: column; gap: 10px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
        <h2 id="ticket" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Le ticket</h2>
        <div style="display: flex; flex-direction: column; gap: 5px; font-size: 13px;">
          <span><span style="color: #ab9dd3;">Équipe</span> · Feature</span>
          <span><span style="color: #ab9dd3;">Agent</span> · @ingestion, petite main sur luciepc</span>
          <span><span style="color: #ab9dd3;">Ouvert</span> · par l'orchestrateur, depuis la quête</span>
          <span><span style="color: #ab9dd3;">Coût du ticket</span> · <span style="font-family: 'JetBrains Mono', monospace;">[COÛT]</span></span>
        </div>
        <div style="display: flex; flex-wrap: wrap; gap: 4px;">
          <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; padding: 2px 8px; border-radius: 5px; background: #110f1b; border: 1px solid #34314d; color: #cac5ec;">catalogue-xlsx</span>
          <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; padding: 2px 8px; border-radius: 5px; background: #110f1b; border: 1px solid #34314d; color: #cac5ec;">site-vehicules</span>
        </div>
      </section>
      <section aria-labelledby="fichiers" style="display: flex; flex-direction: column; gap: 6px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
        <h2 id="fichiers" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Ce que le lot touche</h2>
        <sc-for list="{{files}}" as="f" hint-placeholder-count="3">
          <div style="display: flex; gap: 8px; font-family: 'JetBrains Mono', monospace; font-size: 12px;"><span style="{{f.markStyle}}">{{f.mark}}</span><span>{{f.path}}</span></div>
        </sc-for>
      </section>
      <section aria-labelledby="lies" style="display: flex; flex-direction: column; gap: 6px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
        <h2 id="lies" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Tickets liés</h2>
        <div style="font-size: 13px;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">#53</span> Filtres prix et carburant · attend ce lot</div>
        <div style="font-size: 13px;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">#50</span> La galerie photo · lit les liens d'images</div>
      </section>
    </aside>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"speed":{"editor":"range","default":1.6,"min":0.5,"max":4,"step":0.1,"unit":"s"},"$preview":{"width":1440,"height":1000}}'>
const SCRIPT = [
  { kind: 'text', who: 'toi', at: '09:18', text: 'Ingère le catalogue des véhicules (catalogue-xlsx/vehicules.xlsx) pour la page de vente.' },
  { kind: 'text', who: 'orchestrateur', at: '09:19', text: 'Ticket #52 ouvert dans la quête, priorité normale, aucune dépendance. Assigné à @ingestion : une session libre de l’équipe Feature, déjà sur catalogue-xlsx (règle d’affinité). #53 attend ce ticket.' },
  { kind: 'tool', who: '@ingestion', at: '09:20', tool: 'search_code', sum: '« lecture xlsx » · 2 résultats', out: 'catalogue-xlsx/README.md:12  « les catalogues arrivent en xlsx, deux onglets »\nsite-vehicules/src/search.ts:31  searchVehicles(query, filters)' },
  { kind: 'text', who: '@ingestion', at: '09:21', text: 'Je monte le DAG d’ingestion à partir de la consigne du catalogue, puis je le joue à vide.' },
  { kind: 'graph', who: '@ingestion', at: '09:24', at2: 1 },
  { kind: 'tool', who: '@ingestion', at: '09:28', tool: 'run_graph', sum: 'catalog_ingest · lire', out: 'onglets lus : Citadines (34 lignes), SUV (21 lignes)\ncellules fusionnées dépliées : 3 ; lignes de section : 2' },
  { kind: 'schema', who: '@ingestion', at: '09:31' },
  { kind: 'ask', who: '@ingestion', at: '09:32', text: 'Le schéma te va ? Je regroupe aussi « Gazole », « GO » et « Diesl » sous « Diesel », et je laisse « Bicarburation » tel quel, marqué non regroupé.' }
];
const ROWS = [['Marque', 'enum', '12 valeurs'], ['Prix', 'nombre', 'en €, TTC noté à part'], ['Kilométrage', 'nombre', 'en km ; « 12k km » lu 12 000'], ['Carburant', 'enum', 'Diesel, Essence, Hybride, Électrique'], ['Photos', 'image_url', '1 à 6 liens, le premier en grand']];
const STEPS = ['lire', 'profiler', 'classer', 'relire', 'normaliser', 'ingérer'];
const STYLES = {
  'toi': ['display: flex; flex-direction: column; gap: 4px; align-items: flex-end;', 'max-width: 70%; padding: 10px 14px; border-radius: 12px 12px 2px 12px; background: #3a2a48; border: 1px solid #b763bd; font-size: 14px; line-height: 1.45;'],
  'other': ['display: flex; flex-direction: column; gap: 4px; align-items: flex-start;', 'max-width: 78%; padding: 10px 14px; border-radius: 12px 12px 12px 2px; background: #241f35; border: 1px solid #34314d; font-size: 14px; line-height: 1.45;']
};
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { shown: 0, open: {}, answer: '', extra: [], draft: '' }; }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); clearTimeout(this.reply); }
  schedule() {
    this.timer = setTimeout(() => { if (this.state.shown < SCRIPT.length) { this.setState({ shown: this.state.shown + 1 }); this.schedule(); } }, Math.round((this.props.speed ?? 1.6) * 1000));
  }
  renderVals() {
    const st = this.state;
    const atStep = st.answer === 'oui' ? 4 : 3;
    const all = SCRIPT.slice(0, st.shown).concat(st.extra).slice(-8);
    const items = all.map((m, i) => {
      const s = STYLES[m.who === 'toi' ? 'toi' : 'other'];
      const key = m.at + m.tool;
      return {
        who: m.who, at: m.at, wrapStyle: s[0], bubbleStyle: s[1],
        isText: m.kind === 'text', text: m.text,
        isTool: m.kind === 'tool', tool: m.tool, toolSum: m.sum, toolOut: m.out, open: !!st.open[key],
        toggle: () => this.setState({ open: Object.assign({}, st.open, { [key]: !st.open[key] }) }),
        isGraph: m.kind === 'graph',
        steps: STEPS.map((label, k) => ({ label, arrow: k < STEPS.length - 1, style: "font-family: 'JetBrains Mono', monospace; font-size: 10.5px; padding: 2px 6px; border-radius: 5px; " + (k === atStep ? 'background: #b763bd; color: #110f1b; font-weight: 700;' : (k < atStep ? 'border: 1px solid #3c5a4b; color: #8fc9a8;' : 'border: 1px solid #34314d; color: #ab9dd3;')) })),
        isSchema: m.kind === 'schema', rows: ROWS.map((r) => ({ name: r[0], type: r[1], note: r[2] })),
        isAsk: m.kind === 'ask', pending: m.kind === 'ask' && !st.answer, answered: m.kind === 'ask' && !!st.answer,
        answer: st.answer === 'oui' ? 'Tu as dit oui : normalisation puis ingestion.' : 'Tu as demandé une correction : dis laquelle dans le fil.',
        yes: () => this.setState({ answer: 'oui', extra: st.extra.concat([{ kind: 'text', who: '@ingestion', at: '09:33', text: 'Merci. Je normalise les 55 lignes et j’ingère ; le compte rendu de normalisation suivra ici, puis #53 pourra commencer.' }]) }),
        no: () => this.setState({ answer: 'corriger' })
      };
    });
    const files = [['+', 'catalogue-xlsx/graphs/catalog_ingest.mmd'], ['+', 'catalogue-xlsx/catalog_rules.json'], ['~', 'site-vehicules/src/search.ts']].map(([mark, path]) => ({ mark, path, markStyle: 'color: ' + (mark === '+' ? '#8fc9a8' : '#d6b86a') + '; width: 12px;' }));
    return {
      items, files,
      status: st.answer === 'oui' ? 'en cours · ingestion' : (st.shown >= SCRIPT.length ? 'attend ton oui' : 'en cours'),
      draft: st.draft, type: (e) => this.setState({ draft: e.target.value }),
      send: (e) => {
        e.preventDefault(); const t = st.draft.trim(); if (!t) return;
        this.setState({ draft: '', extra: st.extra.concat([{ kind: 'text', who: 'toi', at: '09:34', text: t }]) });
        this.reply = setTimeout(() => this.setState({ extra: this.state.extra.concat([{ kind: 'text', who: '@ingestion', at: '09:34', text: 'Noté, je le prends en compte à mon prochain pas.' }]) }), 1400);
      }
    };
  }
}
</script>
</body>
</html>

````
