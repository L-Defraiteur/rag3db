# Archiviste — page de la maquette

Source de la page `Archiviste.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>L'archiviste en graphe</title>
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
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">Workflows · l'archiviste</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 30px; font-weight: 700;">L'archiviste range chaque conversation en fiches. Son graphe se modifie sans recompiler.</h1>
    </div>
    <div style="display: flex; align-items: center; gap: 12px;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 13px; color: #ab9dd3;">archive_slice_core.mmd</span>
      <button type="button" onClick="{{toggleFull}}" style="padding: 8px 14px; border-radius: 8px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 14px; cursor: pointer;">{{fullLabel}}</button>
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

  <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; flex-grow: 1; min-height: 0;">
    <section aria-labelledby="noeud" style="display: flex; flex-direction: column; gap: 8px; overflow-y: auto; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0;">
      <h2 id="noeud" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">Le nœud : {{sel.title}}</h2>
      <span style="font-size: 14px; line-height: 1.45;">{{sel.about}}</span>
      <div style="display: flex; flex-direction: column; gap: 3px; font-size: 13px; line-height: 1.4;">
        <span><span style="color: #8fc9a8;">Entrées</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.ins}}</span></span>
        <span><span style="color: #cac5ec;">Sorties</span> · <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px;">{{sel.outs}}</span></span>
      </div>
      <sc-if value="{{sel.showDecl}}" hint-placeholder-val="{{ true }}">
        <pre style="margin: 0; padding: 10px; border-radius: 8px; background: #110f1b; font-family: 'JetBrains Mono', monospace; font-size: 12px; line-height: 1.5; color: #cac5ec; white-space: pre-wrap;">{{sel.decl}}</pre>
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
      <sc-if value="{{sel.isCreate}}" hint-placeholder-val="{{ false }}">
        <button type="button" onClick="{{toggleAllow}}" style="{{allowStyle}}">{{allowLabel}}</button>
      </sc-if>
    </section>

    <section aria-labelledby="modif" style="display: flex; flex-direction: column; gap: 8px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d; min-height: 0;">
      <div style="display: flex; justify-content: space-between; align-items: center; gap: 8px;">
        <h2 id="modif" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">{{diffTitle}}</h2>
        <span style="{{appliedStyle}}">{{appliedLabel}}</span>
      </div>
      <div style="display: flex; flex-direction: column; gap: 2px; padding: 10px; border-radius: 8px; background: #110f1b; overflow: hidden; flex-grow: 1;">
        <sc-for list="{{diff}}" as="d" hint-placeholder-count="6">
          <span style="{{d.style}}">{{d.text}}</span>
        </sc-for>
      </div>
    </section>

    <section aria-labelledby="propose" style="display: flex; flex-direction: column; gap: 10px; padding: 16px; border-radius: 14px; background: #1a1827; border: 1px solid #b763bd; min-height: 0;">
      <h2 id="propose" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 16px; font-weight: 600;">L'archiviste propose de modifier son graphe</h2>
      <span style="font-size: 14px; line-height: 1.45;">{{proposal}}</span>
      <sc-if value="{{showProposalButtons}}" hint-placeholder-val="{{ true }}">
        <div style="display: flex; gap: 8px;">
          <button type="button" onClick="{{accept}}" style="padding: 9px 16px; border-radius: 8px; border: none; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 14px; cursor: pointer;">Accepter</button>
          <button type="button" onClick="{{later}}" style="padding: 9px 16px; border-radius: 8px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 14px; cursor: pointer;">Plus tard</button>
        </div>
      </sc-if>
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: #ab9dd3; margin-top: 4px;">Rangé pendant cette passe</span>
      <sc-for list="{{filed}}" as="f" hint-placeholder-count="3">
        <div style="display: flex; gap: 8px; font-size: 13px;"><span style="{{f.tagStyle}}">{{f.how}}</span><span>{{f.text}}</span></div>
      </sc-for>
      <span style="font-size: 13px; color: #ab9dd3;">{{nowDoing}}</span>
    </section>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"speed":{"editor":"range","default":1.1,"min":0.4,"max":3,"step":0.1,"unit":"s"},"$preview":{"width":1440,"height":920}}'>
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
function formField(self, f) {
  const v = f.get();
  return { id: f.id, label: f.label, step: f.step || 1, value: f.wired ? f.wired : v, checked: !!v,
    isNumber: f.kind === 'number', isBool: f.kind === 'bool', isText: f.kind === 'text', isWired: f.kind === 'wired',
    set: (e) => f.set(f.kind === 'bool' ? e.target.checked : (f.kind === 'number' ? Number(e.target.value) : e.target.value)) };
}
const PORTS = {
  v_cand: { i: [], o: [['candidates', 'int', { kind: 'step', key: 'candidates', min: 1, max: 20, step: 1 }]] },
  conv: { i: [['contenu', 'texte']], o: [['parties', 'texte[]']] },
  extract: { i: [['parties', 'texte[]']], o: [['sujets', 'Sujet[]']] },
  recall: { i: [['sujets', 'Sujet[]'], ['candidates', 'int']], o: [['sujet', 'Sujet'], ['fiches', 'Fiche[]']] },
  decide: { i: [['sujet', 'Sujet'], ['fiches', 'Fiche[]'], ['candidates', 'int'], ['allow_create', 'bool', { kind: 'toggle', key: 'allow_create' }]], o: [['verdict', 'Verdict']] },
  route: { i: [['verdict', 'Verdict']], o: [['fiche', 'Verdict'], ['create', 'Verdict'], ['none', 'Verdict']] },
  write: { i: [['verdict', 'Verdict']], o: [['fiche', 'Fiche']] },
  create: { i: [['verdict', 'Verdict']], o: [['fiche', 'Fiche']] },
  skip: { i: [['verdict', 'Verdict']], o: [['raison', 'texte']] },
  dedupe: { i: [['verdict', 'Verdict'], ['seuil', '0..1', { kind: 'step', key: 'threshold', min: 0.5, max: 1, step: 0.05 }]], o: [['trouvée', 'Verdict'], ['aucune', 'Verdict']] },
  link: { i: [['fiche', 'Fiche']], o: [['lien', 'Lien']] },
  rapport: { i: [['liens', 'Lien'], ['raisons', 'texte']], o: [['rapport', 'json']] }
};
const INFO = {
  v_cand: { title: 'Candidates', about: 'Un nœud valeur : un seul réglage, typé, donné à tous les nœuds qui s’y branchent. Ici le nombre de fiches candidates, lu par la recherche et par la décision. Il est caché en vue simplifiée.', decl: '%% param: candidates int = 5 [1..20] editable' },
  conv: { title: 'Tranche de conversation', about: 'Le morceau de conversation à ranger, découpé en parties par un script. L’archiviste tourne après chaque tour, ou la nuit sur tout un dossier.', decl: 'part["RhaiNode(script_id=slice_part, contenu=$element.contenu)"]\nparts["Collect(inputs=\'slice\')"]' },
  extract: { title: 'Trouver les sujets', about: 'Un seul appel au modèle, à réponse structurée : la tranche devient une liste de sujets, chacun avec ce qui a été dit.', decl: 'extract["LlmNode(instruction=$extract_instruction,\n  response_schema=$schema, reasoning=low)"]' },
  recall: { title: 'Fiches candidates', about: 'Pour chaque sujet (la boucle déplie la liste), une recherche dans la mémoire rappelle les fiches qui en parlent déjà.', decl: 'subject["ForEachNode(graph=\'@graphs/archive_subject.mmd\')"]\n%% param: candidates int = 5' },
  decide: { title: 'Décider', about: 'Un sous-graphe : il montre au modèle le sujet et ses fiches candidates, et reçoit un verdict structuré (compléter une fiche, en créer une, ou rien).', decl: 'decide["ForEachNode(graph=\'@graphs/archive_decide.mmd\',\n  on_error=\'report\', candidates=$candidates)"]' },
  route: { title: 'Où ranger ?', about: 'Une route sur le verdict : une sortie par branche, toutes du même type, Verdict.', decl: 'route["Route(key=\'kind\', routes=\'none|create|fiche\')"]' },
  write: { title: 'Compléter la fiche', about: 'Le sujet s’ajoute à une fiche existante, avec sa provenance : la conversation, le tour, l’heure.', decl: 'write["ForEachNode(graph=\'@graphs/archive_write.mmd\')"]' },
  create: { title: 'Créer une fiche', about: 'Une fiche neuve pour un sujet qu’aucune fiche ne couvre. Interdit par défaut : la mémoire reste petite et lisible tant que tu ne l’autorises pas.', decl: 'create["ForEachNode(graph=\'@graphs/archive_create.mmd\')"]\n%% param: allow_create bool = false', isCreate: true },
  skip: { title: 'Rien à ranger', about: 'Le sujet n’est rangé nulle part ; le rapport le dit, avec la raison.', decl: 'route -->|none| rapport' },
  dedupe: { title: 'Fiche voisine ?', about: 'Nœud neuf, proposé par l’archiviste : avant de créer, une recherche par similarité cherche une fiche presque pareille. Atteignable en ajoutant un mode « similar » et un seuil à SearchNode.', decl: 'voisine["SearchNode(entity=\'Fiche\', mode=\'similar\',\n  threshold=0.85)"]' },
  link: { title: 'Relier aux sources', about: 'Chaque fiche touchée est reliée à la source qui l’a nourrie, pour qu’on sache toujours d’où vient ce qu’elle dit.', decl: 'refs["ForEachNode(graph=\'@graphs/archive_link.mmd\')"]\nsource["EntityRecordNode(entity=\'Source\', action=\'put\')"]' },
  rapport: { title: 'Source et rapport', about: 'Le compte rendu de la passe : ce qui a été rangé, créé, laissé de côté, et pourquoi. Les liens et les raisons de chaque sujet y sont collectés.', decl: 'rapport["RhaiNode(script_id=archive_slice_rapport)"]' }
};
const SUBJECTS = [
  { name: 'Le terminal relance l’hôte', kind: 'write', fiche: 'tty · relance de l’hôte' },
  { name: 'Le prix du modèle léger', kind: 'new', fiche: 'Coût · le modèle léger' },
  { name: 'Plus de copie de travail', kind: 'write', fiche: 'Hôte · travail en place' }
];
function sequence(allow, accepted) {
  const s = [{ id: 'conv', log: 'une tranche de la conversation de 14 h arrive' }, { id: 'extract', log: 'le modèle y trouve 3 sujets' }];
  SUBJECTS.forEach((sub) => {
    s.push({ id: 'recall', log: '« ' + sub.name + ' » : rappel des fiches candidates' });
    s.push({ id: 'decide', log: sub.kind === 'write' ? 'verdict : compléter « ' + sub.fiche + ' »' : 'verdict : aucune fiche ne couvre ce sujet' });
    s.push({ id: 'route', log: 'route vers sa branche' });
    if (sub.kind === 'write') {
      s.push({ id: 'write', log: 'la fiche « ' + sub.fiche + ' » est complétée', file: { how: 'complétée', text: sub.fiche } });
      s.push({ id: 'link', log: 'reliée à sa source' });
    } else if (accepted) {
      s.push({ id: 'dedupe', log: 'aucune fiche voisine au-dessus de 0,85' });
      s.push({ id: 'create', log: 'fiche neuve : « ' + sub.fiche + ' »', file: { how: 'créée', text: sub.fiche } });
      s.push({ id: 'link', log: 'reliée à sa source' });
    } else if (allow) {
      s.push({ id: 'create', log: 'fiche neuve : « ' + sub.fiche + ' »', file: { how: 'créée', text: sub.fiche } });
      s.push({ id: 'link', log: 'reliée à sa source' });
    } else {
      s.push({ id: 'skip', log: 'création interdite : le sujet reste non rangé', file: { how: 'non rangé', text: sub.name } });
    }
  });
  s.push({ id: 'rapport', log: 'le rapport de la passe est écrit' });
  return s;
}
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { step: 0, selected: 'decide', allow: false, accepted: false, deferred: false, full: false, filed: [], edit: true, probe: null, values: { candidates: 5, threshold: 0.85, query_chars: 4000, context_title: 'Ce qui précède (déjà rangé, ne pas ranger) :' } }; }
  val(k) { return k === 'allow_create' ? (this.state.allow || this.state.accepted) : this.state.values[k]; }
  setVal(k, v) { if (k === 'allow_create') { this.setState({ allow: !!v, accepted: v ? this.state.accepted : false, step: 0, filed: [], probe: null }); return; } this.setState({ values: Object.assign({}, this.state.values, { [k]: v }) }); }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); }
  schedule() {
    const ms = Math.round((this.props.speed ?? 1.1) * 1000);
    this.timer = setTimeout(() => { this.advance(); this.schedule(); }, ms);
  }
  advance() {
    const seq = sequence(this.state.allow, this.state.accepted);
    if (this.state.step >= seq.length + 2) { this.setState({ step: 0, filed: [] }); return; }
    const s = seq[this.state.step];
    const filed = s && s.file ? this.state.filed.concat([s.file]) : this.state.filed;
    this.setState({ step: this.state.step + 1, filed });
  }
  layout() {
    const acc = this.state.accepted;
    if (this.state.edit) {
      const P = { v_cand: [16, 24], conv: [16, 150], extract: [186, 150], recall: [356, 150], decide: [526, 150], route: [696, 150], write: [866, 30], skip: [866, 300], link: [1036, 100], rapport: [1206, 100] };
      if (acc) { P.dedupe = [866, 150]; P.create = [1036, 300]; } else { P.create = [866, 150]; }
      return P;
    }
    const P = { v_cand: [16, 40], conv: [16, 168], extract: [186, 168], recall: [356, 168], decide: [526, 168], route: [696, 168], write: [866, 40], skip: [866, 300], link: [1036, 104], rapport: [1206, 104] };
    if (acc) { P.dedupe = [866, 168]; P.create = [1036, 300]; } else { P.create = [866, 168]; }
    return P;
  }
  edges() {
    const E = [
      { a: 'conv', ao: 'parties', b: 'extract', bi: 'parties' },
      { a: 'v_cand', ao: 'candidates', b: 'recall', bi: 'candidates', lane: 76, xa: 2, xb: 6 },
      { a: 'v_cand', ao: 'candidates', b: 'decide', bi: 'candidates', lane: 76, xa: 2, xb: 14 },
      { a: 'extract', ao: 'sujets', b: 'recall', bi: 'sujets', mx: 342 },
      { a: 'recall', ao: 'sujet', b: 'decide', bi: 'sujet', mx: 518 },
      { a: 'recall', ao: 'fiches', b: 'decide', bi: 'fiches', mx: 520 },
      { a: 'decide', ao: 'verdict', b: 'route', bi: 'verdict' },
      { a: 'route', ao: 'fiche', b: 'write', bi: 'verdict', mx: 860 },
      { a: 'route', ao: 'none', b: 'skip', bi: 'verdict' },
      { a: 'write', ao: 'fiche', b: 'link', bi: 'fiche' },
      { a: 'link', ao: 'lien', b: 'rapport', bi: 'liens', mx: 1196 },
      { a: 'skip', ao: 'raison', b: 'rapport', bi: 'raisons', lane: 404, xa: 4, xb: 8 }
    ];
    if (this.state.accepted) {
      E.push({ a: 'route', ao: 'create', b: 'dedupe', bi: 'verdict' },
        { a: 'dedupe', ao: 'trouvée', b: 'write', bi: 'verdict', lane: 133, xa: 6, xb: 14 },
        { a: 'dedupe', ao: 'aucune', b: 'create', bi: 'verdict' },
        { a: 'create', ao: 'fiche', b: 'link', bi: 'fiche', lane: 238, xa: 6, xb: 4 });
    } else {
      E.push({ a: 'route', ao: 'create', b: 'create', bi: 'verdict' }, { a: 'create', ao: 'fiche', b: 'link', bi: 'fiche' });
    }
    return E;
  }
  renderVals() {
    const st = this.state;
    const seq = sequence(st.allow, st.accepted);
    const done = seq.slice(0, st.step);
    const visited = done.map((s) => s.id);
    const active = done.length && st.step <= seq.length ? done[done.length - 1].id : null;
    const createOff = !st.allow && !st.accepted;
    const fmt2 = (n) => n.toFixed(2).replace('.', ',');
    const kinds = { v_cand: 'valeur', conv: 'entrée', extract: 'modèle · structuré', recall: 'recherche · boucle', decide: 'modèle · sous-graphe', route: 'condition', write: 'écriture', create: createOff ? 'écriture · interdite' : 'écriture', skip: 'fin', dedupe: 'recherche · nœud neuf', link: 'écriture', rapport: 'script · collecte' };
    const details = { v_cand: st.values.candidates + ' fiches par sujet', conv: 'découpée en parties', extract: 'sujets et ce qui est dit', recall: st.values.candidates + ' fiches par sujet', decide: 'archive_decide.mmd', route: 'fiche · créer · rien', write: 'avec sa provenance', create: createOff ? 'allow_create = false' : 'allow_create = true', skip: 'noté au rapport', dedupe: 'similarité ≥ ' + fmt2(st.values.threshold), link: 'fiche ↔ source', rapport: 'ce qui a été rangé' };
    const G = drawGraph({
      P: this.layout(), edges: this.edges(), edit: st.edit, active, selected: st.selected, probe: st.probe,
      lit: (id) => id === 'v_cand' || visited.indexOf(id) >= 0,
      val: (k) => this.val(k), set: (k, v) => this.setVal(k, v),
      look: (id) => ({ kind: kinds[id], title: INFO[id].title, detail: details[id], isNew: id === 'dedupe', hiddenSimple: id === 'v_cand', dashed: id === 'create' && createOff, opacity: id === 'create' && createOff ? 0.6 : 1 }),
      pick: (id) => this.setState({ selected: id }),
      pickPort: (p) => { const q = st.probe; const same = q && q.id === p.id && q.side === p.side && q.name === p.name; this.setState({ probe: same ? null : p, selected: p.id }); }
    });
    const info = INFO[st.selected] || INFO.decide;
    const pp = PORTS[st.selected] || PORTS.decide;
    const forms = {
      decide: { file: 'archive_decide.mmd', note: 'Ce sont les %% param du sous-graphe. candidates vient du nœud valeur : le changer ici change aussi la recherche. Une valeur changée va dans la surcharge du backend.', fields: [
        { id: 'f-cand', label: 'candidates : int', kind: 'number', get: () => this.val('candidates'), set: (v) => this.setVal('candidates', Math.max(1, Math.min(20, v || 1))) },
        { id: 'f-allow', label: 'allow_create : bool', kind: 'bool', get: () => this.val('allow_create'), set: (v) => this.setVal('allow_create', v) },
        { id: 'f-qc', label: 'query_chars : int', kind: 'number', step: 100, get: () => this.val('query_chars'), set: (v) => this.setVal('query_chars', v) },
        { id: 'f-ct', label: 'context_title : string', kind: 'text', get: () => this.val('context_title'), set: (v) => this.setVal('context_title', v) },
        { id: 'f-inst', label: 'instruction : string !', kind: 'wired', wired: '← $instruction', get: () => '', set: () => {} }
      ] },
      v_cand: { file: 'nœud valeur', note: 'Un nœud valeur n’a qu’un réglage ; ses sorties le donnent à tous ceux qui s’y branchent.', fields: [
        { id: 'f-v', label: 'candidates : int', kind: 'number', get: () => this.val('candidates'), set: (v) => this.setVal('candidates', Math.max(1, Math.min(20, v || 1))) }
      ] },
      dedupe: { file: 'SearchNode(mode=similar)', note: 'Le seuil est aussi modifiable sur le nœud.', fields: [
        { id: 'f-th', label: 'threshold : 0..1', kind: 'number', step: 0.05, get: () => this.val('threshold'), set: (v) => this.setVal('threshold', Math.max(0.5, Math.min(1, v || 0.5))) }
      ] }
    };
    const form = forms[st.selected];
    const formFields = form ? form.fields.map((f) => formField(this, f)) : [];
    const sel = { hasForm: !!form, showDecl: !form, formFile: form ? form.file : '', formNote: form ? form.note : '', title: info.title, about: info.about, decl: info.decl, isCreate: !!info.isCreate, ins: pp.i.map((p) => p[0] + ' : ' + p[1]).join(', '), outs: pp.o.map((p) => p[0] + ' : ' + p[1]).join(' | ') };
    let diffLines = [];
    if (st.full) {
      diffLines = ['graph LR', '  part --> extract --> subject --> decide --> route', '  route -->|fiche| write --> refs', st.accepted ? '  route -->|create| voisine' : '  route -->|create| create', st.accepted ? '  voisine -->|trouvée| write' : '', st.accepted ? '  voisine -->|aucune| create' : '', '  create --> refs_new', '  route -->|none| rapport', '  refs & refs_new --> source --> rapport', '%% param: allow_create bool = ' + (st.allow || st.accepted ? 'true' : 'false')].filter((t) => t).map((t) => ({ text: t, kind: ' ' }));
    } else {
      if (st.allow || st.accepted) { diffLines.push({ text: '- %% param: allow_create bool = false', kind: '-' }, { text: '+ %% param: allow_create bool = true', kind: '+' }); }
      if (st.accepted) {
        diffLines.push({ text: '+ voisine["SearchNode(entity=\'Fiche\', mode=\'similar\', threshold=0.85)"]', kind: '+' }, { text: '- route -->|create| create', kind: '-' }, { text: '+ route -->|create| voisine', kind: '+' }, { text: '+ voisine -->|trouvée| write', kind: '+' }, { text: '+ voisine -->|aucune| create', kind: '+' });
      }
      const dv = { candidates: 5, threshold: 0.85, query_chars: 4000, context_title: 'Ce qui précède (déjà rangé, ne pas ranger) :' };
      Object.keys(dv).forEach((k) => { if (st.values[k] !== dv[k]) diffLines.push({ text: '+ surcharge du backend · ' + k + ' = ' + JSON.stringify(st.values[k]), kind: '+' }); });
      if (!diffLines.length) diffLines.push({ text: 'Aucune modification. Clique un nœud pour le régler, ou lis la proposition de l’archiviste.', kind: 'note' });
    }
    const diff = diffLines.map((d) => {
      const color = d.kind === '+' ? '#8fc9a8' : (d.kind === '-' ? '#d6b86a' : (d.kind === 'note' ? '#ab9dd3' : '#cac5ec'));
      const font = d.kind === 'note' ? "'IBM Plex Sans', sans-serif; font-size: 14px; line-height: 1.45" : "'JetBrains Mono', monospace; font-size: 12px; line-height: 1.55";
      return { text: d.text, style: 'font-family: ' + font + '; color: ' + color + '; white-space: pre-wrap;' };
    });
    const changed = st.allow || st.accepted || diffLines.some((d) => d.kind === '+');
    const proposal = st.accepted
      ? 'Acceptée. Le graphe a changé : la création est permise, et chaque création passe d’abord par la recherche d’une fiche voisine. Le prochain passage le prend en compte.'
      : (st.deferred
        ? 'Gardée pour plus tard. Elle reviendra dans le récapitulatif du matin, avec les sujets restés non rangés.'
        : 'Cette nuit, 3 sujets n’avaient aucune fiche proche et sont restés non rangés. Je propose d’autoriser la création, et, pour garder la mémoire petite, de chercher d’abord une fiche presque pareille (un nœud neuf, à 0,85 de similarité).');
    const filed = st.filed.map((f) => ({ how: f.how, text: f.text, tagStyle: "font-family: 'JetBrains Mono', monospace; font-size: 11px; padding: 2px 8px; border-radius: 999px; border: 1px solid " + (f.how === 'non rangé' ? '#d6b86a' : '#3c5a4b') + '; color: ' + (f.how === 'non rangé' ? '#d6b86a' : '#8fc9a8') + '; white-space: nowrap;' }));
    const cur = done.length && st.step <= seq.length ? done[done.length - 1].log : 'passe terminée, la suivante démarre';
    return Object.assign({
      nodes: G.nodes, ports: G.ports, wires: G.wires, widgets: G.widgets, probeText: G.probeText, formFields, noSubmit: (e) => e.preventDefault(),
      groupStyle: 'position: absolute; left: 340px; top: 14px; width: 850px; height: 394px; box-sizing: border-box; border: 1px dashed #34314d; border-radius: 12px;',
      groupLabel: 'pour chaque sujet', showLoopLabel: false, loopLabelStyle: '',
      sel, diff, proposal, filed,
      nowDoing: 'En ce moment : ' + cur,
      showProposalButtons: !st.accepted && !st.deferred,
      diffTitle: st.full ? 'Le graphe, en entier' : 'La modification',
      fullLabel: st.full ? 'Voir la modification' : 'Voir le .mmd',
      appliedLabel: changed ? 'appliquée sans recompiler' : 'rien à appliquer',
      appliedStyle: "font-family: 'JetBrains Mono', monospace; font-size: 11px; padding: 3px 9px; border-radius: 999px; border: 1px solid " + (changed ? '#3c5a4b' : '#34314d') + '; color: ' + (changed ? '#8fc9a8' : '#ab9dd3') + ';',
      allowLabel: (st.allow || st.accepted) ? 'Création autorisée · cliquer pour interdire' : 'Autoriser la création de fiches',
      allowStyle: 'align-self: flex-start; padding: 9px 14px; border-radius: 8px; font-size: 14px; cursor: pointer; border: 1px solid ' + ((st.allow || st.accepted) ? '#3c5a4b' : '#b763bd') + '; background: transparent; color: #ebe8f8;',
      toggleAllow: () => this.setState({ allow: !(st.allow || st.accepted), accepted: false, step: 0, filed: [], probe: null }),
      toggleFull: () => this.setState({ full: !st.full }),
      accept: () => this.setState({ accepted: true, allow: true, selected: 'dedupe', step: 0, filed: [], probe: null }),
      later: () => this.setState({ deferred: true })
    }, modeVals(this));
  }
}
</script>
</body>
</html>

````
