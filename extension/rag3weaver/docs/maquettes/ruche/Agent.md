# Agent — page de la maquette

Source de la page `Agent.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>L'agent de code en graphe</title>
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
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">Workflows · l'agent de code</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 30px; font-weight: 700;">Un tour de l'agent, nœud par nœud. Ajoute une étape, choisis un modèle par nœud.</h1>
    </div>
    <div style="display: flex; align-items: center; gap: 12px;">
      <span style="font-size: 13px; color: #ab9dd3;">coût du tour</span>
      <div aria-hidden="true" style="display: flex; gap: 3px;">
        <sc-for list="{{costBar}}" as="c" hint-placeholder-count="12">
          <span style="{{c.style}}"></span>
        </sc-for>
      </div>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 13px; color: #ebe8f8;">{{costLabel}}</span>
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

  <div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px; flex-grow: 1; min-height: 0;">
    <section aria-labelledby="palette" style="display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0;">
      <h2 id="palette" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Ajouter un nœud</h2>
      <sc-for list="{{palette}}" as="p" hint-placeholder-count="3">
        <button type="button" onClick="{{p.toggle}}" style="{{p.style}}">
          <span style="font-weight: 600; font-size: 14px; color: #ebe8f8;">{{p.label}}</span>
          <span style="font-size: 12px; color: #ab9dd3; line-height: 1.35;">{{p.about}}</span>
        </button>
      </sc-for>
    </section>

    <section aria-labelledby="noeud" style="display: flex; flex-direction: column; gap: 8px; overflow-y: auto; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0;">
      <h2 id="noeud" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Le nœud : {{sel.title}}</h2>
      <span style="font-size: 13px; line-height: 1.45;">{{sel.about}}</span>
      <div style="display: flex; flex-direction: column; gap: 3px; font-size: 13px; line-height: 1.4;">
        <span><span style="color: #8fc9a8;">Entrées</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.ins}}</span></span>
        <span><span style="color: #cac5ec;">Sorties</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.outs}}</span></span>
      </div>
      <sc-if value="{{sel.hasModel}}" hint-placeholder-val="{{ true }}">
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: #ab9dd3;">Son modèle</span>
        <div style="display: flex; flex-wrap: wrap; gap: 6px;">
          <sc-for list="{{models}}" as="m" hint-placeholder-count="4">
            <button type="button" onClick="{{m.pick}}" style="{{m.style}}">{{m.label}}</button>
          </sc-for>
        </div>
      </sc-if>
      <sc-if value="{{sel.hasForm}}" hint-placeholder-val="{{ false }}">
        <form onSubmit="{{noSubmit}}" style="display: flex; flex-direction: column; gap: 5px; padding: 10px; border-radius: 8px; background: #110f1b;">
          <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.1em; text-transform: uppercase; color: #ab9dd3;">Réglages · {{sel.formFile}}</span>
          <sc-for list="{{formFields}}" as="f" hint-placeholder-count="4">
            <div style="display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 24px;">
              <label for="{{f.id}}" style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #cac5ec;">{{f.label}}</label>
              <sc-if value="{{f.isNumber}}" hint-placeholder-val="{{ true }}">
                <input id="{{f.id}}" type="number" step="{{f.step}}" value="{{f.value}}" onChange="{{f.set}}" style="width: 92px; padding: 3px 6px; border-radius: 6px; border: 1px solid #34314d; background: #1a1827; color: #ebe8f8; font-family: 'JetBrains Mono', monospace; font-size: 12px;">
              </sc-if>
              <sc-if value="{{f.isBool}}" hint-placeholder-val="{{ false }}">
                <input id="{{f.id}}" type="checkbox" checked="{{f.checked}}" onChange="{{f.set}}" style="width: 18px; height: 18px; accent-color: #b763bd;">
              </sc-if>
              <sc-if value="{{f.isText}}" hint-placeholder-val="{{ false }}">
                <input id="{{f.id}}" type="text" value="{{f.value}}" onChange="{{f.set}}" style="width: 150px; padding: 3px 6px; border-radius: 6px; border: 1px solid #34314d; background: #1a1827; color: #ebe8f8; font-size: 12px;">
              </sc-if>
              <sc-if value="{{f.isWired}}" hint-placeholder-val="{{ false }}">
                <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #8fc9a8;">{{f.value}}</span>
              </sc-if>
            </div>
          </sc-for>
          <span style="font-size: 12px; color: #ab9dd3; line-height: 1.4;">{{sel.formNote}}</span>
        </form>
      </sc-if>
    </section>

    <section aria-labelledby="modif" style="display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0;">
      <div style="display: flex; justify-content: space-between; align-items: center; gap: 8px;">
        <h2 id="modif" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">La modification</h2>
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">at_turn.mmd</span>
      </div>
      <div style="display: flex; flex-direction: column; gap: 2px; padding: 10px; border-radius: 8px; background: #110f1b; overflow: hidden; flex-grow: 1;">
        <sc-for list="{{diff}}" as="d" hint-placeholder-count="5">
          <span style="{{d.style}}">{{d.text}}</span>
        </sc-for>
      </div>
    </section>

    <section aria-labelledby="journal" style="display: flex; flex-direction: column; gap: 6px; padding: 14px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0; overflow: hidden;">
      <h2 id="journal" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Ce que fait le tour</h2>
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
const MODELS = {
  lite: { label: 'gemini-3.1-flash-lite', weight: 1 },
  flash: { label: 'gemini-3.8-flash', weight: 2 },
  local: { label: 'Qwen3-Coder (ton poste)', weight: 0 },
  claude: { label: 'Claude', weight: 4 }
};
function formField(self, f) {
  const v = f.get();
  return { id: f.id, label: f.label, step: f.step || 1, value: f.wired ? f.wired : v, checked: !!v,
    isNumber: f.kind === 'number', isBool: f.kind === 'bool', isText: f.kind === 'text', isWired: f.kind === 'wired',
    set: (e) => f.set(f.kind === 'bool' ? e.target.checked : (f.kind === 'number' ? Number(e.target.value) : e.target.value)) };
}
const PORTS = {
  demande: { i: [], o: [['demande', 'texte']] },
  eclaireur: { i: [['demande', 'texte'], ['seuil', '0..1', { kind: 'step', key: 'knows_threshold', min: 0, max: 1, step: 0.05 }], ['bloquant', 'bool', { kind: 'toggle', key: 'blocking' }]], o: [['faits', 'Fait[]'], ['knows', '0..1']] },
  contexte: { i: [['faits', 'Fait[]'], ['historique', 'Msg[]']], o: [['messages', 'Msg[]']] },
  modele: { i: [['messages', 'Msg[]'], ['modèle', 'Modèle', { kind: 'cycle', key: 'model:modele', options: [['lite', 'flash-lite'], ['flash', '3.8-flash'], ['local', 'Qwen local'], ['claude', 'Claude']] }]], o: [['appel', 'ToolCall'], ['fin', 'Diff']] },
  outils: { i: [['appel', 'ToolCall']], o: [['sortie', 'Sortie'], ['écrit', 'Chemin']] },
  apres: { i: [['sortie', 'Sortie']], o: [['historique', 'Msg[]']] },
  atterrir: { i: [['diff', 'Diff']], o: [['commit', 'Commit'], ['diff', 'Diff']] },
  rapport: { i: [['commit', 'Commit'], ['verdict', 'Verdict']], o: [['compte_rendu', 'texte'], ['commit', 'Commit']] },
  tests: { i: [['écrit', 'Chemin']], o: [['résultat', 'Sortie']] },
  relecteur: { i: [['diff', 'Diff']], o: [['verdict', 'Verdict']] },
  listen: { i: [['commit', 'Commit']], o: [['verte', 'Commit'], ['rouge', 'Journal']] }
};
const INFO = {
  demande: { title: 'Ta demande', about: 'Ce que tu tapes dans le terminal ou l’IDE ; une consigne tapée en plein tour arrive ici aussi.' },
  eclaireur: { title: 'Éclaireur de l’index', about: 'Avant le premier pas, un petit modèle interroge l’index par appels structurés et note s’il sait déjà répondre (knows, de 0 à 1). En mode bloquant, l’agent attend ses faits.', model: true },
  contexte: { title: 'Préparer le contexte', about: 'Les vieilles sorties d’outil déjà commentées deviennent des talons courts ; les faits de l’index sont gardés tels quels.', model: true },
  modele: { title: 'Le modèle', about: 'Le modèle de l’équipier lit le contexte et choisit son prochain outil, ou finit le tour avec son diff.', model: true },
  outils: { title: 'Outils', about: 'search_code, read_file, edit_file, run_command, notify_user… Chaque appel passe par la porte.' },
  apres: { title: 'Après le pas', about: 'Une grosse sortie est mise de côté sur disque, coupée et résumée ; le budget du pas est tenu. L’historique repart au pas suivant.' },
  atterrir: { title: 'Atterrir le tour', about: 'Le diff du tour est posé dans le dossier, et commité s’il y a un dépôt.' },
  rapport: { title: 'Compte rendu', about: 'Sa conclusion courte, le chemin du rapport écrit, puis « Appris : … Ensuite : … ». Son entrée verdict reste libre tant qu’aucun relecteur n’y est branché.' },
  tests: { title: 'Lancer les tests', about: 'Nœud ajouté : après chaque écriture, les tests du fichier touché tournent ; leur sortie rejoint celle des outils, de même type.' },
  relecteur: { title: 'Relecteur', about: 'Nœud ajouté : un second agent relit le diff du tour ; son verdict se branche sur l’entrée libre du compte rendu.', model: true },
  listen: { title: 'Attendre la CI', about: 'Nœud ajouté : un nœud d’attente sur ci.status du commit. Ses sorties se déduisent du câblage : verte (le commit) finit, rouge (le journal) relance un tour.' }
};
const PALETTE = [
  { id: 'tests', label: 'Lancer les tests', about: 'écrit : Chemin → résultat : Sortie, dans la boucle', line: '+ outils -->|écrit| tests["RunCommandNode(cmd=$test_cmd)"] -->|résultat| apres' },
  { id: 'relecteur', label: 'Relecteur', about: 'diff : Diff → verdict : Verdict, sur l’entrée libre du compte rendu', line: '+ atterrir -->|diff| relecteur["SpawnNode(role=relecteur)"] -->|verdict| rapport' },
  { id: 'listen', label: 'Attendre un événement', about: 'commit : Commit → verte | rouge, sorties déduites', line: '+ rapport -->|commit| attente["ListenNode(on=\'ci.status\')"]  %% sorties : verte · rouge' }
];
function sequence(added, v) {
  const f2 = (n) => n.toFixed(2).replace('.', ',');
  const knows = 0.82 >= v.knows_threshold;
  const s = [
    { id: 'demande', log: 'tu demandes : « ajoute un test au nœud Scatter »' },
    { id: 'eclaireur', log: knows ? 'l’éclaireur sait (0,82 ≥ ' + f2(v.knows_threshold) + ') : scatterNode.ts:57' + (v.blocking ? ', l’agent l’attendait' : '') : 'l’éclaireur ne sait pas assez (0,82 < ' + f2(v.knows_threshold) + ') : l’agent cherche lui-même' },
    { id: 'contexte', log: 'contexte prêt, rien à réécrire' },
    { id: 'modele', log: 'le modèle choisit read_file' },
    { id: 'outils', log: 'read_file scatterNode.test.ts' },
    { id: 'apres', log: 'sortie courte, gardée telle quelle' },
    { id: 'contexte', log: 'pas 2 : la lecture d’avant devient un talon' },
    { id: 'modele', log: 'le modèle choisit edit_file' },
    { id: 'outils', log: 'edit_file : un test « densité nulle »' }
  ];
  if (added.tests) s.push({ id: 'tests', log: 'tests du fichier : 14 verts' });
  s.push({ id: 'apres', log: added.tests ? 'la sortie des tests est mise de côté, résumé gardé' : 'pas terminé' });
  s.push({ id: 'modele', log: 'le modèle finit le tour avec son diff' });
  s.push({ id: 'atterrir', log: 'le tour atterrit : un commit sur la branche' });
  if (added.relecteur) s.push({ id: 'relecteur', log: 'le relecteur relit le diff : rien de bloquant' });
  s.push({ id: 'rapport', log: 'Appris : le Scatter retombe sur une densité uniforme. Ensuite : exposer seed.' });
  if (added.listen) s.push({ id: 'listen', log: 'attend ci.status… verte : le tour est clos' });
  return s;
}
const C = [10, 178, 346, 514, 682, 850, 1018, 1186];
class Component extends DCLogic {
  constructor(props) {
    super(props);
    this.state = { step: 0, log: [], selected: 'eclaireur', edit: true, probe: null, values: { knows_threshold: 0.5, blocking: true, max_ms: 20000, max_rounds: 3, inherit_memory: true }, added: { tests: false, relecteur: false, listen: false }, models: { eclaireur: 'lite', contexte: 'lite', modele: 'flash', relecteur: 'flash' } };
  }
  val(k) { return k === 'model:modele' ? this.state.models.modele : this.state.values[k]; }
  setVal(k, v) { if (k === 'model:modele') { this.setState({ models: Object.assign({}, this.state.models, { modele: v }) }); return; } this.setState({ values: Object.assign({}, this.state.values, { [k]: v }) }); }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); }
  schedule() {
    const ms = Math.round((this.props.speed ?? 1.2) * 1000);
    this.timer = setTimeout(() => { this.advance(); this.schedule(); }, ms);
  }
  advance() {
    const seq = sequence(this.state.added, this.state.values);
    if (this.state.step >= seq.length + 2) { this.setState({ step: 0, log: [] }); return; }
    const s = seq[this.state.step];
    const log = s ? [s.log].concat(this.state.log).slice(0, 7) : this.state.log;
    this.setState({ step: this.state.step + 1, log });
  }
  edges() {
    const ad = this.state.added;
    const E = [
      { a: 'demande', ao: 'demande', b: 'eclaireur', bi: 'demande' },
      { a: 'eclaireur', ao: 'faits', b: 'contexte', bi: 'faits' },
      { a: 'contexte', ao: 'messages', b: 'modele', bi: 'messages' },
      { a: 'modele', ao: 'appel', b: 'outils', bi: 'appel', mx: 677 },
      { a: 'outils', ao: 'sortie', b: 'apres', bi: 'sortie' },
      { a: 'apres', ao: 'historique', b: 'contexte', bi: 'historique', lane: 214, xa: 4, xb: 6 },
      { a: 'modele', ao: 'fin', b: 'atterrir', bi: 'diff', lane: 34, xa: 6, xb: 4 },
      { a: 'atterrir', ao: 'commit', b: 'rapport', bi: 'commit', mx: 1180 }
    ];
    if (ad.tests) E.push({ a: 'outils', ao: 'écrit', b: 'tests', bi: 'écrit', lane: 244, xa: 12, xb: 6 }, { a: 'tests', ao: 'résultat', b: 'apres', bi: 'sortie', mx: 836 });
    if (ad.relecteur) E.push({ a: 'atterrir', ao: 'diff', b: 'relecteur', bi: 'diff', lane: 226, xa: 6, xb: 6 }, { a: 'relecteur', ao: 'verdict', b: 'rapport', bi: 'verdict', mx: 1180 });
    if (ad.listen) E.push({ a: 'rapport', ao: 'commit', b: 'listen', bi: 'commit', lane: 276, xa: 6, xb: 12 });
    return E;
  }
  renderVals() {
    const st = this.state;
    const seq = sequence(st.added, st.values);
    const done = seq.slice(0, st.step);
    const visited = done.map((s) => s.id);
    const active = done.length && st.step <= seq.length ? done[done.length - 1].id : null;
    const lit = (id) => visited.indexOf(id) >= 0;
    const y1 = 60, y2 = st.edit ? 290 : 300;
    const P = { demande: [C[0], y1], eclaireur: [C[1], y1], contexte: [C[2], y1], modele: [C[3], y1], outils: [C[4], y1], apres: [C[5], y1], atterrir: [C[6], y1], rapport: [C[7], y1] };
    if (st.added.tests) P.tests = [C[4], y2];
    if (st.added.relecteur) P.relecteur = [C[6], y2];
    if (st.added.listen) P.listen = [C[7], y2];
    const kinds = { demande: 'entrée', eclaireur: st.values.blocking ? 'sous-graphe · bloquant' : 'sous-graphe', contexte: 'script · modèle', modele: 'modèle', outils: 'outils', apres: 'script', atterrir: 'écriture', rapport: 'sortie', tests: 'commande · ajouté', relecteur: 'agent · ajouté', listen: 'attente · ajouté' };
    const fixed = { demande: 'terminal ou IDE', outils: 'search_code, edit_file…', apres: 'mise de côté, budget', atterrir: 'diff et commit', rapport: 'Appris · Ensuite', tests: 'RunCommandNode', listen: 'sorties : verte · rouge' };
    const G = drawGraph({
      P, edges: this.edges(), edit: st.edit, active, selected: st.selected, probe: st.probe, lit,
      val: (k) => this.val(k), set: (k, v) => this.setVal(k, v),
      look: (id) => ({ kind: kinds[id], title: INFO[id].title, detail: st.models[id] ? MODELS[st.models[id]].label : fixed[id], isNew: id === 'tests' || id === 'relecteur' || id === 'listen' }),
      pick: (id) => this.setState({ selected: id }),
      pickPort: (p) => { const q = st.probe; const same = q && q.id === p.id && q.side === p.side && q.name === p.name; this.setState({ probe: same ? null : p, selected: p.id }); }
    });
    const wires = G.wires;
    if (!st.edit) {
      const lc = visited.filter((v) => v === 'contexte').length > 1 ? '#b763bd' : '#34314d';
      const xa = C[5] + W / 2, xb = C[2] + W / 2, top = y1 + HS;
      wires.push(vs(xa, top, 222, lc), hs(xb, xa, 222, lc), vs(xb, top, 222, lc));
    }
    const info = INFO[st.selected];
    const pp = PORTS[st.selected];
    const forms = {
      eclaireur: { file: 'at_turn_start.mmd', note: 'Les %% param du sous-graphe de l’éclaireur ; seuil et bloquant sont aussi sur le nœud. Une valeur changée va dans la surcharge du backend.', fields: [
        { id: 'f-th', label: 'knows_threshold : 0..1', kind: 'number', step: 0.05, get: () => this.val('knows_threshold'), set: (v) => this.setVal('knows_threshold', Math.max(0, Math.min(1, v || 0))) },
        { id: 'f-bl', label: 'blocking : bool', kind: 'bool', get: () => this.val('blocking'), set: (v) => this.setVal('blocking', v) },
        { id: 'f-ms', label: 'max_ms : int', kind: 'number', step: 1000, get: () => this.val('max_ms'), set: (v) => this.setVal('max_ms', v) },
        { id: 'f-dm', label: 'demande : texte !', kind: 'wired', wired: '← Ta demande', get: () => '', set: () => {} }
      ] },
      relecteur: { file: 'SpawnNode(role=relecteur)', note: 'Les réglages de l’agent qu’il fait surgir.', fields: [
        { id: 'f-mr', label: 'max_rounds : int', kind: 'number', get: () => this.val('max_rounds'), set: (v) => this.setVal('max_rounds', v) },
        { id: 'f-im', label: 'inherit_memory : bool', kind: 'bool', get: () => this.val('inherit_memory'), set: (v) => this.setVal('inherit_memory', v) }
      ] }
    };
    const form = forms[st.selected];
    const formFields = form ? form.fields.map((f) => formField(this, f)) : [];
    const sel = { hasForm: !!form, formFile: form ? form.file : '', formNote: form ? form.note : '', title: info.title, about: info.about, hasModel: !!info.model && !!st.models[st.selected], ins: pp.i.length ? pp.i.map((p) => p[0] + ' : ' + p[1]).join(', ') : 'aucune (point d’entrée)', outs: pp.o.map((p) => p[0] + ' : ' + p[1]).join(' | ') };
    const cur = st.models[st.selected];
    const models = Object.keys(MODELS).map((k) => ({
      label: MODELS[k].label,
      pick: () => this.setState({ models: Object.assign({}, st.models, { [st.selected]: k }) }),
      style: "padding: 6px 10px; border-radius: 999px; font-family: 'JetBrains Mono', monospace; font-size: 12px; cursor: pointer; color: #ebe8f8; background: " + (k === cur ? '#3a2a48' : 'transparent') + '; border: 1px solid ' + (k === cur ? '#b763bd' : '#34314d') + ';'
    }));
    const palette = PALETTE.map((p) => ({
      label: (st.added[p.id] ? 'Retirer · ' : 'Ajouter · ') + p.label, about: p.about,
      toggle: () => this.setState({ added: Object.assign({}, st.added, { [p.id]: !st.added[p.id] }), selected: st.added[p.id] ? 'modele' : p.id, step: 0, log: [], probe: null }),
      style: 'display: flex; flex-direction: column; align-items: flex-start; gap: 2px; padding: 9px 11px; border-radius: 10px; text-align: left; font: inherit; cursor: pointer; background: ' + (st.added[p.id] ? '#2a2238' : '#241f35') + '; border: 1px solid ' + (st.added[p.id] ? '#b763bd' : '#34314d') + ';'
    }));
    const defaults = { eclaireur: 'lite', contexte: 'lite', modele: 'flash', relecteur: 'flash' };
    const lines = [];
    PALETTE.forEach((p) => { if (st.added[p.id]) lines.push({ text: p.line, kind: '+' }); });
    Object.keys(defaults).forEach((k) => {
      if (st.models[k] !== defaults[k] && (k !== 'relecteur' || st.added.relecteur)) {
        lines.push({ text: '- ' + k + ' : model = "' + MODELS[defaults[k]].label + '"', kind: '-' }, { text: '+ ' + k + ' : model = "' + MODELS[st.models[k]].label + '"', kind: '+' });
      }
    });
    const dv = { knows_threshold: 0.5, blocking: true, max_ms: 20000, max_rounds: 3, inherit_memory: true };
    Object.keys(dv).forEach((k) => { if (st.values[k] !== dv[k]) lines.push({ text: '+ surcharge du backend · ' + k + ' = ' + JSON.stringify(st.values[k]), kind: '+' }); });
    if (!lines.length) lines.push({ text: 'Aucune modification. Ajoute un nœud à gauche, ou clique un nœud qui a un modèle pour en changer.', kind: 'note' });
    const diff = lines.map((d) => ({ text: d.text, style: 'font-family: ' + (d.kind === 'note' ? "'IBM Plex Sans', sans-serif; font-size: 13px; line-height: 1.45" : "'JetBrains Mono', monospace; font-size: 11.5px; line-height: 1.55") + '; color: ' + (d.kind === '+' ? '#8fc9a8' : (d.kind === '-' ? '#d6b86a' : '#ab9dd3')) + '; white-space: pre-wrap;' }));
    let cost = MODELS[st.models.eclaireur].weight * 0.5 + MODELS[st.models.contexte].weight * 0.5 + MODELS[st.models.modele].weight * 2;
    if (st.added.relecteur) cost += MODELS[st.models.relecteur].weight;
    if (st.added.tests) cost += 0.5;
    const units = Math.max(0, Math.min(12, Math.round(cost)));
    const costBar = Array.from({ length: 12 }, (_, i) => ({ style: 'display: block; width: 8px; height: 18px; border-radius: 2px; background: ' + (i < units ? (units > 8 ? '#d6b86a' : '#8fc9a8') : '#34314d') + ';' }));
    const costLabel = units === 0 ? 'gratuit, sur ton poste' : (units <= 3 ? 'léger' : (units <= 7 ? 'moyen' : 'lourd'));
    const log = st.log.map((t, i) => ({ text: t, style: 'font-size: 13px; line-height: 1.4; opacity: ' + (1 - i * 0.12) + ';' }));
    return Object.assign({
      nodes: G.nodes, ports: G.ports, wires, widgets: G.widgets, probeText: G.probeText, formFields, noSubmit: (e) => e.preventDefault(),
      groupStyle: 'position: absolute; left: 338px; top: 14px; width: 670px; height: 226px; box-sizing: border-box; border: 1px dashed #34314d; border-radius: 12px;',
      groupLabel: 'chaque pas, jusqu’à la fin du tour', showLoopLabel: true,
      loopLabelStyle: "position: absolute; left: 560px; top: " + (st.edit ? 207 : 215) + "px; font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3; background: #1a1827; padding: 0 6px;",
      sel, models, palette, diff, costBar, costLabel, log
    }, modeVals(this));
  }
}
</script>
</body>
</html>

````
