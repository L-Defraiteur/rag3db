# Dispatch — page de la maquette

Source de la page `Dispatch.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>L'orchestrateur assigne</title>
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
<div style="width: 1440px; height: 920px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 28px 40px; display: flex; flex-direction: column; gap: 16px;">
  <header style="display: flex; align-items: flex-end; justify-content: space-between; gap: 16px;">
    <div style="display: flex; flex-direction: column; gap: 6px;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">Workflows · l'orchestrateur</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 30px; font-weight: 700;">Chaque ticket trouve son agent : dépendances, priorité, affinité, capacité.</h1>
    </div>
    <div style="display: flex; align-items: center; gap: 12px;">
      <a href="Workflows.dc.html" style="font-size: 14px;">← Les workflows</a>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 13px; color: #ab9dd3;">at_ticket_ready.mmd</span>
    </div>
  </header>
  <div style="display: flex; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: -4px;">
    <span style="font-size: 13px; color: #ab9dd3; line-height: 1.4;">{{probeText}}</span>
    <div role="group" aria-label="Affichage du graphe" style="display: flex; flex-shrink: 0; border: 1px solid #34314d; border-radius: 8px; overflow: hidden;">
      <button type="button" onClick="{{toSimple}}" style="{{simpleStyle}}">Simplifié</button>
      <button type="button" onClick="{{toEdit}}" style="{{editStyle}}">Édition</button>
    </div>
  </div>

  <div style="position: relative; height: 420px; flex-shrink: 0; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
    <div aria-hidden="true" style="{{groupStyle}}"></div>
    <span style="position: absolute; left: 352px; top: 20px; font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.1em; text-transform: uppercase; color: #ab9dd3;">{{groupLabel}}</span>
    <sc-if value="{{showLoopLabel}}" hint-placeholder-val="{{ false }}">
      <span style="{{loopLabelStyle}}">pas suivant</span>
    </sc-if>
    <sc-for list="{{wires}}" as="w" hint-placeholder-count="40">
      <div aria-hidden="true" style="{{w.style}}"></div>
    </sc-for>
    <sc-for list="{{nodes}}" as="n" hint-placeholder-count="10">
      <div style="{{n.boxStyle}}">
        <button type="button" onClick="{{n.pick}}" style="{{n.headStyle}}">
          <span style="font-family: 'JetBrains Mono', monospace; font-size: 10px; letter-spacing: 0.08em; text-transform: uppercase; color: #ab9dd3;">{{n.kind}}</span>
          <span style="font-family: 'Chakra Petch', sans-serif; font-size: 15px; font-weight: 600; line-height: 1.15; color: #ebe8f8;">{{n.title}}</span>
          <sc-if value="{{n.showDetail}}" hint-placeholder-val="{{ true }}">
            <span style="font-size: 12px; color: #ab9dd3; line-height: 1.3;">{{n.detail}}</span>
          </sc-if>
        </button>
      </div>
    </sc-for>
    <sc-for list="{{ports}}" as="p" hint-placeholder-count="0">
      <div aria-hidden="true" style="{{p.dotStyle}}"></div>
      <button type="button" onClick="{{p.pick}}" aria-label="{{p.aria}}" style="{{p.btnStyle}}">{{p.label}}</button>
    </sc-for>
    <sc-for list="{{widgets}}" as="x" hint-placeholder-count="0">
      <sc-if value="{{x.isStep}}" hint-placeholder-val="{{ false }}">
        <div style="{{x.style}}">
          <button type="button" onClick="{{x.dec}}" aria-label="{{x.decLabel}}" style="{{x.btnStyle}}">−</button>
          <span style="{{x.valStyle}}">{{x.text}}</span>
          <button type="button" onClick="{{x.inc}}" aria-label="{{x.incLabel}}" style="{{x.btnStyle}}">+</button>
        </div>
      </sc-if>
      <sc-if value="{{x.isOne}}" hint-placeholder-val="{{ false }}">
        <button type="button" onClick="{{x.act}}" aria-label="{{x.aria}}" style="{{x.style}}">{{x.text}}</button>
      </sc-if>
    </sc-for>
  </div>

  <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; flex-grow: 1; min-height: 0;">
    <section aria-labelledby="noeud" style="display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0; overflow-y: auto;">
      <h2 id="noeud" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Le nœud : {{sel.title}}</h2>
      <span style="font-size: 13px; line-height: 1.45;">{{sel.about}}</span>
      <div style="display: flex; flex-direction: column; gap: 3px; font-size: 13px; line-height: 1.4;">
        <span><span style="color: #8fc9a8;">Entrées</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.ins}}</span></span>
        <span><span style="color: #cac5ec;">Sorties</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.outs}}</span></span>
      </div>
    </section>
    <section aria-labelledby="regles" style="display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #b763bd; min-height: 0;">
      <div style="display: flex; justify-content: space-between; align-items: center;">
        <h2 id="regles" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Les règles d'assignation</h2>
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">dispatch_rules.json</span>
      </div>
      <sc-for list="{{rules}}" as="r" hint-placeholder-count="4">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 8px;">
          <span style="font-size: 13px;">{{r.label}}</span>
          <button type="button" onClick="{{r.toggle}}" style="{{r.style}}">{{r.on}}</button>
        </div>
      </sc-for>
      <span style="font-size: 12px; color: #ab9dd3; line-height: 1.4;">Coupe l'affinité, et #52 part dans une nouvelle session ; baisse le maximum par équipe à 2 sur le nœud « Qui le prend ? », et l'urgent #47 attend sa place en tête de file.</span>
    </section>
    <section aria-labelledby="journal" style="display: flex; flex-direction: column; gap: 6px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0; overflow: hidden;">
      <h2 id="journal" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Ce que fait le graphe</h2>
      <sc-for list="{{log}}" as="l" hint-placeholder-count="6">
        <span style="{{l.style}}">{{l.text}}</span>
      </sc-for>
    </section>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"speed":{"editor":"range","default":1.2,"min":0.4,"max":3,"step":0.1,"unit":"s"},"$preview":{"width":1440,"height":920}}'>
const HEAD = 44, ROW = 17, W = 150, HS = 84;
const TYPE_COLORS = {
  'texte': '#ab9dd3', 'texte[]': '#ab9dd3', 'json': '#ab9dd3', 'Chemin': '#ab9dd3', '0..1': '#ab9dd3',
  'Sujet': '#d6b86a', 'Sujet[]': '#d6b86a', 'ToolCall': '#d6b86a', 'Fait[]': '#d6b86a', 'Journal': '#d6b86a',
  'Fiche': '#cac5ec', 'Fiche[]': '#cac5ec', 'Msg[]': '#cac5ec',
  'Verdict': '#d98fd9', 'Diff': '#d98fd9',
  'Lien': '#8fc9a8', 'Sortie': '#8fc9a8', 'Commit': '#8fc9a8',
  'int': '#7fb4d6', 'bool': '#7fb4d6', 'Modèle': '#7fb4d6'
};
function tcolor(t) { return TYPE_COLORS[t] || '#ab9dd3'; }
function seg(x, y, w, h, color, op) { return 'position: absolute; left: ' + x + 'px; top: ' + y + 'px; width: ' + w + 'px; height: ' + h + 'px; background: ' + color + '; opacity: ' + (op == null ? 1 : op) + '; transition: background 0.3s, opacity 0.3s;'; }
function hs(a, b, y, c, op) { return { style: seg(Math.min(a, b), y, Math.abs(b - a) + 2, 2, c, op) }; }
function vs(x, a, b, c, op) { return { style: seg(x, Math.min(a, b), 2, Math.abs(b - a) + 2, c, op) }; }
function wirePath(x1, y1, x2, y2, e, c, op) {
  if (e.lane != null) {
    const a = x1 + (e.xa || 6), b = x2 - (e.xb || 6);
    return [hs(x1, a, y1, c, op), vs(a, y1, e.lane, c, op), hs(a, b, e.lane, c, op), vs(b, e.lane, y2, c, op), hs(b, x2, y2, c, op)];
  }
  const mx = e.mx || Math.round((x1 + x2) / 2);
  return [hs(x1, mx, y1, c, op), vs(mx, y1, y2, c, op), hs(mx, x2, y2, c, op)];
}
// Un port à widget prend deux lignes : son nom et son type, puis sa valeur.
function portRows(id) {
  const out = []; let r = 0;
  PORTS[id].o.forEach((p) => { out.push(['out', p, r]); r += p[2] ? 2 : 1; });
  PORTS[id].i.forEach((p) => { out.push(['in', p, r]); r += p[2] ? 2 : 1; });
  return { rows: out, count: r };
}
function nodeH(id) { return HEAD + portRows(id).count * ROW + 8; }
function rowOf(id, side, name) { const f = portRows(id).rows.find((q) => q[0] === side && q[1][0] === name); return f ? f[2] : 0; }
function outIdx(id, name) { return rowOf(id, 'out', name); }
function inIdx(id, name) { return rowOf(id, 'in', name); }
function portType(id, side, name) { const l = side === 'out' ? PORTS[id].o : PORTS[id].i; const p = l.find((q) => q[0] === name); return p ? p[1] : ''; }
// Dessine le graphe : nœuds, ports (en édition), fils. g = { P, edges, edit, lit, active, selected, probe, look(id), pick(id), pickPort(port) }.
function drawGraph(g) {
  const ids = Object.keys(g.P).filter((id) => g.edit || !g.look(id).hiddenSimple);
  const edgesShown = g.edges.filter((e) => ids.indexOf(e.a) >= 0 && ids.indexOf(e.b) >= 0);
  const nodes = ids.map((id) => {
    const [x, y] = g.P[id];
    const look = g.look(id);
    const isActive = id === g.active, isSel = id === g.selected;
    let border = isActive ? '#b763bd' : (g.lit(id) ? '#8fc9a8' : '#34314d');
    if (isSel && !isActive) border = '#cac5ec';
    const h = g.edit ? nodeH(id) : HS;
    return {
      kind: look.kind, title: look.title, detail: look.detail, showDetail: !g.edit,
      pick: () => g.pick(id),
      boxStyle: 'position: absolute; left: ' + x + 'px; top: ' + y + 'px; width: ' + W + 'px; height: ' + h + 'px; box-sizing: border-box; border-radius: 10px; background: ' + (isActive ? '#2c2240' : (look.isNew ? '#2a2238' : '#241f35')) + '; border: 2px ' + (look.dashed ? 'dashed' : 'solid') + ' ' + border + '; opacity: ' + (look.opacity || 1) + '; transition: border-color 0.3s, background 0.3s, height 0.3s;',
      headStyle: 'display: flex; flex-direction: column; align-items: flex-start; gap: 3px; box-sizing: border-box; width: 100%; height: ' + (g.edit ? HEAD : h - 4) + 'px; padding: ' + (g.edit ? '7px 10px 0' : '9px 11px') + '; background: transparent; border: none; text-align: left; font: inherit; color: inherit; cursor: pointer;'
    };
  });
  const wires = [], ports = [], widgets = [];
  if (g.edit) {
    const probe = g.probe;
    const connected = (id, side, name) => g.edges.some((e) => (side === 'out' ? (e.a === id && e.ao === name) : (e.b === id && e.bi === name)));
    ids.forEach((id) => {
      const [x, y] = g.P[id];
      portRows(id).rows.forEach(([side, [name, type, wspec], r]) => {
        const top = y + HEAD + r * ROW, cy = top + 8;
        const self = probe && probe.id === id && probe.side === side && probe.name === name;
        const target = probe && !self && probe.side !== side && probe.type === type && probe.id !== id;
        const dim = probe && !self && !target;
        const c = tcolor(type);
        ports.push({
          label: side === 'out' ? name + ' : ' + type : name + ' : ' + type,
          aria: (side === 'out' ? 'sortie ' : 'entrée ') + name + ', type ' + type,
          pick: () => g.pickPort({ id, side, name, type }),
          btnStyle: 'position: absolute; left: ' + (x + 6) + 'px; top: ' + top + 'px; width: ' + (W - 12) + 'px; height: ' + ROW + 'px; box-sizing: border-box; padding: 0 6px; display: flex; align-items: center; justify-content: ' + (side === 'out' ? 'flex-end' : 'flex-start') + '; background: ' + (self || target ? 'rgba(183, 99, 189, 0.16)' : 'transparent') + '; border: none; border-radius: 4px; font-family: \'JetBrains Mono\', monospace; font-size: 10.5px; color: ' + (self || target ? '#ebe8f8' : c) + '; font-weight: ' + (self || target ? '700' : '400') + '; white-space: nowrap; overflow: hidden; cursor: pointer; opacity: ' + (dim ? 0.3 : 1) + '; transition: opacity 0.2s;',
          dotStyle: 'position: absolute; left: ' + (side === 'out' ? x + W - 6 : x - 6) + 'px; top: ' + (cy - 6) + 'px; width: 12px; height: 12px; border-radius: 50%; box-sizing: border-box; border: 2px solid ' + c + '; background: ' + (connected(id, side, name) ? c : '#1a1827') + '; box-shadow: ' + (target ? '0 0 0 4px rgba(183, 99, 189, 0.5)' : 'none') + '; opacity: ' + (dim ? 0.3 : 1) + '; transition: box-shadow 0.2s, opacity 0.2s;'
        });
        if (wspec) {
          const wtop = top + ROW + 1, wl = x + 10, ww = W - 20;
          const wired = side === 'in' && connected(id, side, name);
          const v = g.val(wspec.key);
          const box = 'position: absolute; left: ' + wl + 'px; top: ' + wtop + 'px; width: ' + ww + 'px; height: ' + (ROW - 2) + 'px; box-sizing: border-box; border-radius: 5px; font-family: \'JetBrains Mono\', monospace; font-size: 10.5px; opacity: ' + (dim ? 0.3 : 1) + ';';
          const small = 'width: 20px; height: 100%; padding: 0; border: none; background: #34314d; color: #ebe8f8; font-size: 12px; line-height: 1; cursor: pointer;';
          if (wired) {
            widgets.push({ isStep: false, isOne: true, text: '← branché', aria: name + ' : branché', act: () => {}, style: box + ' background: transparent; border: 1px dashed #34314d; color: #ab9dd3; cursor: default;' });
          } else if (wspec.kind === 'step') {
            const fmt = (n) => (wspec.step < 1 ? n.toFixed(2).replace('.', ',') : String(n));
            const clamp = (n) => Math.max(wspec.min, Math.min(wspec.max, Math.round(n / wspec.step) * wspec.step));
            widgets.push({ isStep: true, isOne: false, text: fmt(v), decLabel: 'diminuer ' + name, incLabel: 'augmenter ' + name,
              dec: () => g.set(wspec.key, clamp(v - wspec.step)), inc: () => g.set(wspec.key, clamp(v + wspec.step)),
              style: box + ' display: flex; align-items: stretch; justify-content: space-between; overflow: hidden; background: #110f1b; border: 1px solid ' + c + ';', btnStyle: small, valStyle: 'display: flex; align-items: center; color: #ebe8f8;' });
          } else if (wspec.kind === 'toggle') {
            widgets.push({ isStep: false, isOne: true, text: v ? '● oui' : '○ non', aria: name + ' : ' + (v ? 'oui' : 'non') + ', cliquer pour changer', act: () => g.set(wspec.key, !v),
              style: box + ' padding: 0 8px; text-align: left; cursor: pointer; background: ' + (v ? 'rgba(143, 201, 168, 0.18)' : '#110f1b') + '; border: 1px solid ' + c + '; color: ' + (v ? '#8fc9a8' : '#ab9dd3') + ';' });
          } else {
            const opts = wspec.options, k = opts.findIndex((o) => o[0] === v);
            widgets.push({ isStep: false, isOne: true, text: (opts[k] ? opts[k][1] : v) + ' ▾', aria: name + ' : ' + (opts[k] ? opts[k][1] : v) + ', cliquer pour le suivant', act: () => g.set(wspec.key, opts[(k + 1) % opts.length][0]),
              style: box + ' padding: 0 8px; text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; background: #110f1b; border: 1px solid ' + c + '; color: #ebe8f8;' });
          }
        }
      });
    });
    edgesShown.forEach((e) => {
      const [ax, ay] = g.P[e.a], [bx, by] = g.P[e.b];
      const type = portType(e.a, 'out', e.ao);
      const on = g.lit(e.a) && g.lit(e.b);
      const touched = probe && ((probe.id === e.a && probe.side === 'out' && probe.name === e.ao) || (probe.id === e.b && probe.side === 'in' && probe.name === e.bi));
      const op = probe ? (touched ? 1 : 0.15) : (on ? 1 : 0.4);
      const y1 = ay + HEAD + outIdx(e.a, e.ao) * ROW + 8, y2 = by + HEAD + inIdx(e.b, e.bi) * ROW + 8;
      wirePath(ax + W, y1, bx, y2, e, tcolor(type), op).forEach((w) => wires.push(w));
    });
  } else {
    const seen = {};
    edgesShown.forEach((e) => {
      const k = e.a + '>' + e.b; if (seen[k]) return; seen[k] = 1;
      const [ax, ay] = g.P[e.a], [bx, by] = g.P[e.b];
      const color = g.lit(e.a) && g.lit(e.b) ? '#8fc9a8' : '#34314d';
      if (Math.abs(ax - bx) < W) {
        const x = ax + W / 2, top = Math.min(ay, by) + HS, bottom = Math.max(ay, by);
        wires.push(vs(x, top, bottom, color));
        return;
      }
      wirePath(ax + W, ay + HS / 2, bx, by + HS / 2, {}, color).forEach((w) => wires.push(w));
    });
  }
  let probeText;
  if (!g.edit) probeText = 'Vue simplifiée : les ports sont cachés. Passe en « Édition » pour les voir et brancher.';
  else if (!g.probe) probeText = 'Clique un port : les ports du même type, où il peut se brancher, s’allument.';
  else {
    const matches = [];
    ids.forEach((id) => {
      const l = g.probe.side === 'out' ? PORTS[id].i : PORTS[id].o;
      l.forEach(([name, type]) => { if (type === g.probe.type && id !== g.probe.id) matches.push(g.look(id).title + ' · ' + name); });
    });
    probeText = (g.probe.side === 'out' ? 'Sortie' : 'Entrée') + ' « ' + g.probe.name + ' : ' + g.probe.type + ' » : ' + (matches.length ? matches.length + ' port' + (matches.length > 1 ? 's' : '') + ' compatible' + (matches.length > 1 ? 's' : '') + ' (' + matches.join(', ') + ')' : 'aucun port compatible ici') + '. Clique encore pour fermer.';
  }
  return { nodes, ports, wires, widgets, probeText };
}
function modeVals(self) {
  const btn = (on) => 'padding: 7px 14px; border: none; font-size: 14px; cursor: pointer; color: ' + (on ? '#110f1b' : '#ebe8f8') + '; background: ' + (on ? '#cac5ec' : 'transparent') + '; font-weight: ' + (on ? '600' : '400') + ';';
  return {
    simpleStyle: btn(!self.state.edit), editStyle: btn(self.state.edit),
    toSimple: () => self.setState({ edit: false, probe: null }),
    toEdit: () => self.setState({ edit: true })
  };
}
Object.assign(TYPE_COLORS, { 'Ticket': '#8fc9a8', 'Assignation': '#d6b86a', 'Agent': '#d98fd9', 'Message': '#cac5ec' });
const PORTS = {
  event: { i: [], o: [['ticket', 'Ticket']] },
  deps: { i: [['ticket', 'Ticket']], o: [['prêt', 'Ticket'], ['attend', 'Ticket']] },
  wait: { i: [['ticket', 'Ticket']], o: [['débloqué', 'Ticket']] },
  queue: { i: [['ticket', 'Ticket']], o: [['suivant', 'Ticket']] },
  choose: { i: [['ticket', 'Ticket'], ['max_par_équipe', 'int', { kind: 'step', key: 'max', min: 1, max: 6, step: 1 }]], o: [['existante', 'Assignation'], ['nouvelle', 'Assignation'], ['attendre', 'Ticket']] },
  reuse: { i: [['assignation', 'Assignation']], o: [['agent', 'Agent']] },
  spawn: { i: [['assignation', 'Assignation']], o: [['agent', 'Agent']] },
  assign: { i: [['agent', 'Agent']], o: [['fil', 'Message']] }
};
const INFO = {
  event: { title: 'Ticket créé ou débloqué', kind: 'attente', detail: 'ticket.created · unblocked', about: 'Un nœud d’attente sur deux événements : un ticket neuf, ou un ticket dont la dernière dépendance vient de se fermer.' },
  deps: { title: 'Dépendances fermées ?', kind: 'condition', detail: 'prêt · attend', about: 'Un ticket qui dépend d’un autre encore ouvert ne s’ouvre pas : il passe « attend #… », visible dans la ruche.' },
  wait: { title: 'Attendre la fermeture', kind: 'attente', detail: 'écoute ticket.closed', about: 'Un nœud d’attente sur la fermeture du ticket dont il dépend ; à la fermeture, le ticket revient à la vérification des dépendances.' },
  queue: { title: 'File de priorité', kind: 'file', detail: 'urgent · normal · bas', about: 'Les tickets prêts, triés par priorité puis par ancienneté. Un urgent passe devant, sans interrompre un agent en plein travail.' },
  choose: { title: 'Qui le prend ?', kind: 'table déclarée', detail: 'dispatch_rules.json', about: 'Une table décide : une session existante avec de l’affinité, une nouvelle session si la capacité le permet, ou attendre une place. Le maximum d’agents par équipe est réglable sur le nœud.' },
  reuse: { title: 'Session existante', kind: 'agent', detail: 'même dépôt, même équipe', about: 'Une session libre qui connaît déjà le terrain : elle garde son contexte et sa mémoire du dépôt.' },
  spawn: { title: 'Nouvelle session', kind: 'spawn', detail: 'SpawnNode(role, équipe)', about: 'Une session neuve dans l’équipe du ticket, avec la mémoire de l’équipe.' },
  assign: { title: 'Assigner et le dire', kind: 'écriture', detail: 'dans le fil du ticket', about: 'Le ticket passe « en cours » ; une ligne dans son fil dit à qui et pourquoi, pour qu’on sache toujours pourquoi tel agent a pris tel ticket.' }
};
const RULES = [['affinity', 'Affinité : même dépôt, fichiers récents'], ['team', 'Rester dans l’équipe du ticket'], ['urgent', 'Un urgent passe devant'], ['budget', 'Respecter le budget du jour']];
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { step: 0, log: [], selected: 'choose', edit: true, probe: null, values: { max: 3 }, rules: { affinity: true, team: true, urgent: true, budget: true } }; }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); }
  schedule() { this.timer = setTimeout(() => { this.advance(); this.schedule(); }, Math.round((this.props.speed ?? 1.2) * 1000)); }
  seq() {
    const r = this.state.rules, max = this.state.values.max;
    const s = [
      { id: 'event', log: '#52 créé · normal · Feature · catalogue-xlsx + site-vehicules' },
      { id: 'deps', log: '#52 : aucune dépendance ouverte' },
      { id: 'queue', log: '#52 : rang 1 de la file' },
      { id: 'choose', log: r.affinity ? '#52 : une session de Feature libre, déjà sur catalogue-xlsx' : '#52 : affinité ignorée, capacité de Feature 2/' + max }
    ];
    if (r.affinity) s.push({ id: 'reuse', log: '#52 : @ingestion reprend, avec son contexte' }); else s.push({ id: 'spawn', log: '#52 : nouvelle session @ingestion-2' });
    s.push({ id: 'assign', log: '#52 : assigné, la raison écrite dans son fil' });
    s.push({ id: 'event', log: '#53 créé · normal · dépend de #52' }, { id: 'deps', log: '#53 : attend #52, encore ouvert' }, { id: 'wait', log: '#53 : écoute la fermeture de #52' });
    s.push({ id: 'event', log: '#47 créé · urgent · Support · tisserande' }, { id: 'deps', log: '#47 : aucune dépendance' }, { id: 'queue', log: r.urgent ? '#47 : urgent, passe devant #51' : '#47 : rang 2, derrière #51' });
    const full = max <= 2;
    s.push({ id: 'choose', log: full ? '#47 : Support au complet (2/' + max + '), il attend une place' : '#47 : aucune session de Support libre, capacité 2/' + max });
    if (full) s.push({ id: 'queue', log: '#47 : reste en tête de file' });
    else s.push({ id: 'spawn', log: '#47 : nouvelle session @correcteur-3' }, { id: 'assign', log: '#47 : assigné à @correcteur-3' });
    return s;
  }
  advance() {
    const seq = this.seq();
    if (this.state.step >= seq.length + 2) { this.setState({ step: 0, log: [] }); return; }
    const s = seq[this.state.step];
    this.setState({ step: this.state.step + 1, log: s ? [s.log].concat(this.state.log).slice(0, 8) : this.state.log });
  }
  val(k) { return this.state.values[k]; }
  setVal(k, v) { this.setState({ values: Object.assign({}, this.state.values, { [k]: v }), step: 0, log: [] }); }
  renderVals() {
    const st = this.state;
    const seq = this.seq(), done = seq.slice(0, st.step), visited = done.map((s) => s.id);
    const active = done.length && st.step <= seq.length ? done[done.length - 1].id : null;
    const P = st.edit
      ? { event: [16, 150], deps: [186, 150], wait: [186, 300], queue: [356, 150], choose: [526, 150], reuse: [696, 40], spawn: [696, 240], assign: [866, 140] }
      : { event: [16, 168], deps: [186, 168], wait: [186, 300], queue: [356, 168], choose: [526, 168], reuse: [696, 60], spawn: [696, 276], assign: [866, 168] };
    const edges = [
      { a: 'event', ao: 'ticket', b: 'deps', bi: 'ticket' },
      { a: 'deps', ao: 'prêt', b: 'queue', bi: 'ticket', mx: 346 },
      { a: 'deps', ao: 'attend', b: 'wait', bi: 'ticket', lane: 276, xa: 6, xb: 6 },
      { a: 'wait', ao: 'débloqué', b: 'deps', bi: 'ticket', lane: 286, xa: 12, xb: 12 },
      { a: 'queue', ao: 'suivant', b: 'choose', bi: 'ticket', mx: 516 },
      { a: 'choose', ao: 'existante', b: 'reuse', bi: 'assignation', mx: 686 },
      { a: 'choose', ao: 'nouvelle', b: 'spawn', bi: 'assignation', mx: 690 },
      { a: 'choose', ao: 'attendre', b: 'queue', bi: 'ticket', lane: 330, xa: 6, xb: 6 },
      { a: 'reuse', ao: 'agent', b: 'assign', bi: 'agent', mx: 856 },
      { a: 'spawn', ao: 'agent', b: 'assign', bi: 'agent', mx: 860 }
    ];
    const G = drawGraph({
      P, edges, edit: st.edit, active, selected: st.selected, probe: st.probe,
      lit: (id) => visited.indexOf(id) >= 0,
      val: (k) => this.val(k), set: (k, v) => this.setVal(k, v),
      look: (id) => ({ kind: INFO[id].kind, title: INFO[id].title, detail: INFO[id].detail, isNew: false }),
      pick: (id) => this.setState({ selected: id }),
      pickPort: (p) => { const q = st.probe; const same = q && q.id === p.id && q.side === p.side && q.name === p.name; this.setState({ probe: same ? null : p, selected: p.id }); }
    });
    const pp = PORTS[st.selected], info = INFO[st.selected];
    const sel = { title: info.title, about: info.about, ins: pp.i.length ? pp.i.map((p) => p[0] + ' : ' + p[1]).join(', ') : 'aucune (point d’entrée)', outs: pp.o.map((p) => p[0] + ' : ' + p[1]).join(' | ') };
    const rules = RULES.map(([id, label]) => ({ label, on: st.rules[id] ? 'oui' : 'non',
      toggle: () => this.setState({ rules: Object.assign({}, st.rules, { [id]: !st.rules[id] }), step: 0, log: [] }),
      style: 'padding: 4px 12px; border-radius: 999px; font-size: 12px; cursor: pointer; color: ' + (st.rules[id] ? '#8fc9a8' : '#ab9dd3') + '; background: ' + (st.rules[id] ? 'rgba(143, 201, 168, 0.18)' : 'transparent') + '; border: 1px solid ' + (st.rules[id] ? '#3c5a4b' : '#34314d') + ';' }));
    return Object.assign({
      nodes: G.nodes, ports: G.ports, wires: G.wires, widgets: G.widgets, probeText: G.probeText,
      groupStyle: 'display: none;', groupLabel: '', showLoopLabel: false, loopLabelStyle: '',
      sel, rules, log: st.log.map((t, i) => ({ text: t, style: 'font-size: 13px; line-height: 1.4; opacity: ' + (1 - i * 0.11) + ';' }))
    }, modeVals(this));
  }
}
</script>
</body>
</html>

````
