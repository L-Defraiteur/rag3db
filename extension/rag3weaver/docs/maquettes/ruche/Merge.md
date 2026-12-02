# Merge — page de la maquette

Source de la page `Merge.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Le gestionnaire de merge</title>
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
<div style="width: 1440px; height: 920px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 32px 40px; display: flex; flex-direction: column; gap: 20px;">
  <header style="display: flex; align-items: flex-end; justify-content: space-between; gap: 16px;">
    <div style="display: flex; flex-direction: column; gap: 6px;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">Gestionnaire de merge · un agent par PR</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 32px; font-weight: 700;">PR #18 — le nœud Scatter, prête à merger</h1>
    </div>
    <div style="display: flex; gap: 10px;">
      <button type="button" style="padding: 10px 16px; border-radius: 8px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 14px; cursor: pointer;">Demander un ajout</button>
      <button type="button" style="padding: 10px 18px; border-radius: 8px; border: none; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 14px; cursor: pointer;">Merger</button>
    </div>
  </header>

  <div style="display: flex; gap: 20px; flex-grow: 1; min-height: 0;">
    <section aria-labelledby="pr" style="flex: 0 0 470px; display: flex; flex-direction: column; gap: 14px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <h2 id="pr" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 600;">La PR</h2>
      <div style="display: flex; flex-direction: column; gap: 6px; font-size: 14px;">
        <span>Branche <span style="font-family: 'JetBrains Mono', monospace; color: #cac5ec;">feature/scatter-sop</span> → <span style="font-family: 'JetBrains Mono', monospace; color: #cac5ec;">main</span></span>
        <span style="color: #ab9dd3;">Tickets : #42 (le nœud Scatter), #43 (le sélecteur « + Nœud »)</span>
        <span style="color: #ab9dd3;">6 fichiers · +412 −38 · CI verte</span>
      </div>
      <div style="display: flex; flex-direction: column; gap: 8px;">
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: #ab9dd3;">Les concernés</span>
        <div style="display: flex; gap: 8px; flex-wrap: wrap;">
          <span style="padding: 6px 10px; border-radius: 999px; border: 1px solid #34314d; font-family: 'JetBrains Mono', monospace; font-size: 13px;">@codeur · équipe Feature</span>
          <span style="padding: 6px 10px; border-radius: 999px; border: 1px solid #34314d; font-family: 'JetBrains Mono', monospace; font-size: 13px;">@relecteur-2 · reviewers</span>
        </div>
      </div>
      <div style="display: flex; flex-direction: column; gap: 8px;">
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: #ab9dd3;">La boucle de revue</span>
        <div style="display: flex; gap: 10px; font-size: 13px;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">tour 1</span><span>2 bloquants : densité négative acceptée, test manquant</span></div>
        <div style="display: flex; gap: 10px; font-size: 13px;"><span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">correctifs</span><span>borne à 0, test « densité nulle » ajouté</span></div>
        <div style="display: flex; gap: 10px; font-size: 13px;"><span style="font-family: 'JetBrains Mono', monospace; color: #8fc9a8;">tour 2</span><span>approuvé, une remarque mineure notée</span></div>
      </div>
      <div style="margin-top: auto; display: flex; flex-direction: column; gap: 6px; padding: 12px; border-radius: 10px; background: #241f35;">
        <span style="font-size: 12px; color: #ab9dd3;">Ce que l'agent de merge peut faire</span>
        <span style="font-size: 13px;">chercher lui-même dans l'index, écrire à @codeur ou @relecteur-2, et demander un ajout quand tu lui en donnes le mot</span>
      </div>
    </section>

    <section aria-labelledby="chat" style="flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 12px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <div style="display: flex; justify-content: space-between; align-items: center;">
        <h2 id="chat" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 600;">Avec l'agent de merge</h2>
        <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; color: #ab9dd3;">{{status}}</span>
      </div>
      <div style="flex-grow: 1; display: flex; flex-direction: column; gap: 10px; overflow: hidden;">
        <sc-for list="{{messages}}" as="m" hint-placeholder-count="5">
          <div style="{{m.wrapStyle}}">
            <span style="font-family: 'JetBrains Mono', monospace; font-size: 11px; color: #ab9dd3;">{{m.who}}</span>
            <div style="{{m.bubbleStyle}}">{{m.text}}</div>
          </div>
        </sc-for>
      </div>
      <form style="display: flex; gap: 10px;" onSubmit="{{send}}">
        <label for="msg" style="position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0);">Écrire à l'agent de merge</label>
        <input id="msg" value="{{draft}}" onChange="{{type}}" placeholder="Demande une précision, ou un ajout…" style="flex-grow: 1; padding: 12px 14px; border-radius: 10px; border: 1px solid #34314d; background: #110f1b; color: #ebe8f8; font-size: 15px;">
        <button type="submit" style="padding: 12px 18px; border-radius: 10px; border: none; background: #b763bd; color: #110f1b; font-weight: 600; font-size: 15px; cursor: pointer;">Envoyer</button>
      </form>
    </section>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"speed":{"editor":"range","default":1.8,"min":0.6,"max":4,"step":0.2,"unit":"s"},"$preview":{"width":1440,"height":920}}'>
const SCRIPT = [
  { who: 'agent de merge', text: 'Résumé de la PR #18 : le nœud Scatter (#42) et son entrée dans le sélecteur « + Nœud » (#43). 6 fichiers, CI verte.' },
  { who: 'agent de merge', text: 'La revue a tourné deux fois. Tour 1 : deux bloquants (une densité négative acceptée, un test manquant). Le codeur a borné la densité à 0 et ajouté le test « densité nulle ». Tour 2 : approuvé.' },
  { who: 'agent de merge', text: 'Une remarque mineure reste notée : le paramètre seed n’est pas exposé dans le panneau d’inspection. Rien ne bloque le merge.' },
  { who: 'toi', text: 'Le scatter marche aussi sur un maillage sans attribut de densité ?' },
  { who: 'agent de merge', text: 'Je regarde dans l’index : scatterNode.ts:57 retombe sur une densité uniforme quand l’attribut manque. Je demande confirmation à @codeur.' },
  { who: '@codeur', text: 'Oui, densité uniforme. Le test « sans attribut » est dans scatterNode.test.ts:88.' },
  { who: 'agent de merge', text: 'Confirmé, avec son test. Veux-tu que je demande l’exposition de seed avant le merge, ou on merge et on ouvre un ticket ?' }
];
const STYLES = {
  'toi': { wrap: 'display: flex; flex-direction: column; gap: 4px; align-items: flex-end;', bubble: 'max-width: 70%; padding: 10px 14px; border-radius: 12px 12px 2px 12px; background: #3a2a48; border: 1px solid #b763bd; font-size: 14px; line-height: 1.45;' },
  'agent de merge': { wrap: 'display: flex; flex-direction: column; gap: 4px; align-items: flex-start;', bubble: 'max-width: 78%; padding: 10px 14px; border-radius: 12px 12px 12px 2px; background: #241f35; border: 1px solid #34314d; font-size: 14px; line-height: 1.45;' },
  'other': { wrap: 'display: flex; flex-direction: column; gap: 4px; align-items: flex-start; padding-left: 24px;', bubble: 'max-width: 70%; padding: 10px 14px; border-radius: 12px 12px 12px 2px; background: #1f2a26; border: 1px solid #3c5a4b; font-size: 14px; line-height: 1.45;' }
};
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { shown: 0, extra: [], draft: '', busy: false }; }
  componentDidMount() { this.schedule(); }
  componentWillUnmount() { clearTimeout(this.timer); clearTimeout(this.reply); }
  schedule() {
    const ms = Math.round((this.props.speed ?? 1.8) * 1000);
    this.timer = setTimeout(() => {
      if (this.state.shown < SCRIPT.length) { this.setState({ shown: this.state.shown + 1 }); this.schedule(); }
    }, ms);
  }
  renderVals() {
    const all = SCRIPT.slice(0, this.state.shown).concat(this.state.extra).slice(-7);
    const messages = all.map((m) => {
      const s = STYLES[m.who] || STYLES.other;
      return { who: m.who, text: m.text, wrapStyle: s.wrap, bubbleStyle: s.bubble };
    });
    const typing = this.state.busy || (this.state.shown < SCRIPT.length);
    return {
      messages,
      draft: this.state.draft,
      status: typing ? 'écrit…' : 'prêt',
      type: (e) => this.setState({ draft: e.target.value }),
      send: (e) => {
        e.preventDefault();
        const text = this.state.draft.trim();
        if (!text) return;
        this.setState({ extra: this.state.extra.concat([{ who: 'toi', text }]), draft: '', busy: true });
        this.reply = setTimeout(() => {
          this.setState({ busy: false, extra: this.state.extra.concat([{ who: 'agent de merge', text: 'Noté. Je cherche dans l’index et je demande à @codeur ou @relecteur-2 si besoin ; je reviens vers toi ici.' }]) });
        }, 1400);
      }
    };
  }
}
</script>
</body>
</html>

````
