# Revue — page de la maquette

Source de la page `Revue.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Le flux d'une revue</title>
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
<div style="width: 1440px; height: 920px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 32px 40px; display: flex; flex-direction: column; gap: 20px;">
  <header style="display: flex; align-items: flex-end; justify-content: space-between; gap: 16px;">
    <div style="display: flex; flex-direction: column; gap: 6px;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">Workflows · déclaré, modifiable sans recompiler</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 32px; font-weight: 700;">Revue, correctifs, re-revue, puis l'agent de merge : la boucle tourne seule</h1>
    </div>
    <div style="display: flex; align-items: center; gap: 12px;">
      <span style="{{roundStyle}}">tour de revue {{round}} / 3</span>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 13px; color: #ab9dd3;">at_ticket_review.mmd</span>
    </div>
  </header>

  <div style="position: relative; height: 500px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
    <sc-for list="{{wires}}" as="w" hint-placeholder-count="20">
      <div aria-hidden="true" style="{{w.style}}"></div>
    </sc-for>
    <span style="position: absolute; left: 380px; top: 462px; font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #ab9dd3; background: #1a1827; padding: 0 8px;">ré-entrée : le ticket repasse « à relire », tour + 1 ; au-delà de 3, carte à l'orchestrateur</span>
    <sc-for list="{{nodes}}" as="n" hint-placeholder-count="12">
      <div style="{{n.boxStyle}}">
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 10px; letter-spacing: 0.08em; text-transform: uppercase; color: #ab9dd3;">{{n.kind}}</span>
        <span style="font-family: 'Chakra Petch', sans-serif; font-size: 15px; font-weight: 600; line-height: 1.2;">{{n.title}}</span>
        <span style="font-size: 12px; color: #ab9dd3; line-height: 1.3;">{{n.detail}}</span>
      </div>
    </sc-for>
  </div>

  <div style="display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; flex-grow: 1;">
    <section aria-labelledby="journal" style="display: flex; flex-direction: column; gap: 8px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <h2 id="journal" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Ce que fait le graphe</h2>
      <sc-for list="{{log}}" as="l" hint-placeholder-count="5">
        <div style="{{l.rowStyle}}"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">{{l.at}}</span><span>{{l.text}}</span></div>
      </sc-for>
    </section>
    <section aria-labelledby="decl" style="display: flex; flex-direction: column; gap: 8px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <h2 id="decl" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Sa déclaration</h2>
      <pre style="margin: 0; font-family: 'JetBrains Mono', monospace; font-size: 12px; line-height: 1.5; color: #cac5ec; white-space: pre-wrap;">%% on: ticket.status = review · max_rounds: 3
who{"qui relit ?"}
who -- "le relecteur du ticket" --&gt; same   (affinité : il garde sa revue)
who -- "un relecteur libre" --&gt; assign
who -- "aucun" --&gt; spawn["SpawnNode(role=relecteur)"]
same &amp; assign &amp; spawn --&gt; review --&gt; verdict{"bloquants ?"}
verdict -- non --&gt; merge["SpawnNode(role=merge, pr, @codeur, @relecteur)"]
verdict -- oui --&gt; report["rapport : correctifs demandés"] --&gt; fix
fix --&gt; emit["ticket.status = review"]   (ré-entrée)
round &gt; 3 --&gt; card["carte à l'orchestrateur"]</pre>
    </section>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"speed":{"editor":"range","default":1.3,"min":0.5,"max":3,"step":0.1,"unit":"s"},"$preview":{"width":1440,"height":920}}'>
const W = 140, H = 92;
const NODES = [
  { id: 'ticket', x: 20, y: 190, kind: 'événement', title: 'Ticket #42 → à relire', detail: 'le codeur a fini' },
  { id: 'listen', x: 180, y: 190, kind: 'listen', title: 'ticket.status = review', detail: 'le hook se réveille' },
  { id: 'who', x: 340, y: 190, kind: 'condition', title: 'Qui relit ?', detail: 'affinité, libre, ou nouveau' },
  { id: 'same', x: 500, y: 40, kind: 'affinité', title: 'Reprend relecteur-2', detail: 'il garde sa première revue' },
  { id: 'assign', x: 500, y: 190, kind: 'assign', title: 'Un relecteur libre', detail: 'déjà dans l’équipe' },
  { id: 'spawn', x: 500, y: 340, kind: 'spawn', title: 'Instancie relecteur-2', detail: 'la mémoire de l’équipe' },
  { id: 'review', x: 680, y: 190, kind: 'agent', title: 'Revue', detail: 'diff, tests, fiches' },
  { id: 'verdict', x: 840, y: 190, kind: 'condition', title: 'Bloquants ?', detail: 'verdict structuré' },
  { id: 'deploy', x: 1010, y: 40, kind: 'spawn', title: 'Agent de merge de la PR', detail: 'la PR et toute la boucle de revue' },
  { id: 'live', x: 1180, y: 40, kind: 'chat', title: 'Résumé pour toi', detail: 'tu merges, ou tu lui parles' },
  { id: 'report', x: 1010, y: 340, kind: 'route', title: 'Rapport au codeur', detail: 'les correctifs demandés' },
  { id: 'fix', x: 1180, y: 340, kind: 'agent', title: 'Le codeur corrige', detail: 'puis repasse le ticket' }
];
const POS = {}; NODES.forEach((n) => { POS[n.id] = n; });
// Chaque fil : [de, vers] ; tracé en deux segments (horizontal puis vertical puis horizontal).
const EDGES = [['ticket','listen'],['listen','who'],['who','same'],['who','assign'],['who','spawn'],['same','review'],['assign','review'],['spawn','review'],['review','verdict'],['verdict','deploy'],['verdict','report'],['deploy','live'],['report','fix']];
const RUN = [
  { id: 'ticket', round: 1, log: 'le ticket #42 passe « à relire »' },
  { id: 'listen', log: 'le hook ticket.status = review se réveille' },
  { id: 'who', log: 'aucun relecteur pour ce ticket, aucun libre' },
  { id: 'spawn', log: 'relecteur-2 est instancié, avec la mémoire de l’équipe' },
  { id: 'review', log: 'relecteur-2 relit scatterNode.ts et ses tests' },
  { id: 'verdict', log: 'verdict : 2 bloquants (densité négative, test manquant)' },
  { id: 'report', log: 'rapport envoyé au codeur : 2 correctifs demandés' },
  { id: 'fix', log: 'le codeur corrige, ajoute le test, repasse le ticket' },
  { id: 'ticket', round: 2, log: 'ré-entrée : #42 repasse « à relire », tour 2' },
  { id: 'listen', log: 'le hook se réveille de nouveau' },
  { id: 'who', log: 'ce ticket a déjà son relecteur : relecteur-2' },
  { id: 'same', log: 'relecteur-2 reprend, avec sa première revue en tête' },
  { id: 'review', log: 'il ne relit que les correctifs : les 2 bloquants sont levés' },
  { id: 'verdict', log: 'verdict : aucun bloquant, une remarque mineure notée' },
  { id: 'deploy', log: 'un agent de merge est lancé pour la PR #18, avec la boucle de revue' },
  { id: 'live', log: 'son résumé t\u2019attend dans le chat de la PR' }
];
function pad(n) { return n < 10 ? '0' + n : '' + n; }
function seg(x, y, w, h, color) {
  return 'position: absolute; left: ' + x + 'px; top: ' + y + 'px; width: ' + w + 'px; height: ' + h + 'px; background: ' + color + '; transition: background 0.3s;';
}
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { step: 0, log: [], minute: 12, round: 1 }; }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); }
  schedule() {
    const ms = Math.round((this.props.speed ?? 1.3) * 1000);
    this.timer = setTimeout(() => { this.advance(); this.schedule(); }, ms);
  }
  advance() {
    if (this.state.step >= RUN.length) { this.setState({ step: 0, round: 1, log: this.state.log }); return; }
    const s = RUN[this.state.step];
    const minute = this.state.minute + 1;
    const log = [{ text: s.log, at: '02:' + pad(minute % 60) }].concat(this.state.log).slice(0, 6);
    this.setState({ step: this.state.step + 1, log, minute, round: s.round || this.state.round });
  }
  renderVals() {
    const steps = RUN.slice(0, this.state.step);
    const roundStart = steps.map((s, i) => (s.round ? i : -1)).filter((i) => i >= 0).pop() || 0;
    const visited = steps.slice(roundStart).map((s) => s.id);
    const active = steps.length ? steps[steps.length - 1].id : null;
    const lit = (id) => visited.indexOf(id) >= 0;
    const nodes = NODES.map((n) => {
      const isActive = n.id === active;
      const border = isActive ? '#b763bd' : (lit(n.id) ? '#8fc9a8' : '#34314d');
      const bg = isActive ? '#2c2240' : '#241f35';
      return Object.assign({}, n, { boxStyle: 'position: absolute; left: ' + n.x + 'px; top: ' + n.y + 'px; width: ' + W + 'px; min-height: ' + H + 'px; box-sizing: border-box; padding: 9px 11px; border-radius: 10px; display: flex; flex-direction: column; gap: 3px; background: ' + bg + '; border: 2px solid ' + border + '; transition: border-color 0.3s, background 0.3s;' });
    });
    const wires = [];
    EDGES.forEach(([a, b]) => {
      const A = POS[a], B = POS[b];
      const color = lit(a) && lit(b) ? '#8fc9a8' : '#34314d';
      const x1 = A.x + W, y1 = A.y + H / 2, x2 = B.x, y2 = B.y + H / 2, mx = Math.round((x1 + x2) / 2);
      wires.push({ style: seg(x1, y1, mx - x1, 2, color) });
      wires.push({ style: seg(mx, Math.min(y1, y2), 2, Math.abs(y2 - y1) + 2, color) });
      wires.push({ style: seg(mx, y2, x2 - mx, 2, color) });
    });
    // La ré-entrée : de « le codeur corrige » au ticket, par le bas.
    const loop = this.state.round > 1 || active === 'fix' ? '#b763bd' : '#34314d';
    wires.push({ style: seg(1250, 340 + H, 2, 470 - 340 - H, loop) });
    wires.push({ style: seg(90, 470, 1162, 2, loop) });
    wires.push({ style: seg(90, 190 + H, 2, 470 - 190 - H, loop) });
    const log = this.state.log.map((l, i) => ({ text: l.text, at: l.at, rowStyle: 'display: flex; gap: 10px; font-size: 13px; opacity: ' + (1 - i * 0.13) + ';' }));
    const roundStyle = "padding: 6px 12px; border-radius: 999px; font-family: 'JetBrains Mono', monospace; font-size: 13px; border: 1px solid " + (this.state.round > 1 ? '#b763bd' : '#34314d') + '; color: ' + (this.state.round > 1 ? '#ebe8f8' : '#ab9dd3') + ';';
    return { nodes, wires, log, round: this.state.round, roundStyle };
  }
}
</script>
</body>
</html>

````
