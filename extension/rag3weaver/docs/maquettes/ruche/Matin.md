# Matin — page de la maquette

Source de la page `Matin.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Le matin</title>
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
<div style="min-height: 960px; box-sizing: border-box; background: #110f1b; color: #ebe8f8; font-family: 'IBM Plex Sans', 'Noto Sans', sans-serif; padding: 40px 48px; display: flex; flex-direction: column; gap: 28px;">
  <header style="display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 16px;">
    <div style="display: flex; flex-direction: column; gap: 6px;">
      <span style="font-family: 'JetBrains Mono', monospace; font-size: 12px; letter-spacing: 0.16em; text-transform: uppercase; color: #cac5ec;">8 h 00 · tisserande</span>
      <h1 style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 40px; font-weight: 700; line-height: 1.1; text-wrap: balance;">Tes agents ont travaillé toute la nuit. Voici ce qu'ils ont fait.</h1>
    </div>
    <div style="display: flex; flex-direction: column; align-items: flex-end; gap: 4px;">
      <span style="font-size: 12px; color: #ab9dd3;">Coût de la nuit</span>
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 28px; font-weight: 700;">[COÛT]</span>
    </div>
  </header>

  <section aria-labelledby="attend" style="display: flex; flex-direction: column; gap: 12px; padding: 20px; border-radius: 14px; background: #1a1827; border: 1px solid #d6b86a;">
    <h2 id="attend" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 20px; font-weight: 600; color: #d6b86a;">Attend ton oui</h2>
    <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 16px; padding: 14px; border-radius: 10px; background: #241f35;">
      <div style="flex: 1 1 420px; display: flex; flex-direction: column; gap: 4px;">
        <span style="font-weight: 600;">Support · correcteur : mettre Three.js à jour (0.187.0)</span>
        <span style="font-size: 14px; color: #ab9dd3;">Sa raison : le repli WebGL corrige l'écran blanc sur les machines sans WebGPU. Le juge : à confirmer, la mise à jour touche le package.json.</span>
      </div>
      <div style="display: flex; gap: 8px;">
        <button type="button" style="padding: 10px 18px; border-radius: 8px; border: 1px solid #34314d; background: transparent; color: #ebe8f8; font-size: 14px; cursor: pointer;">Non</button>
        <button type="button" style="padding: 10px 18px; border-radius: 8px; border: none; background: #8fc9a8; color: #110f1b; font-weight: 600; font-size: 14px; cursor: pointer;">Oui</button>
      </div>
    </div>
  </section>

  <div style="display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px;">
    <article style="display: flex; flex-direction: column; gap: 12px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 700; color: #cac5ec;">Feature</span>
      <span style="font-size: 14px;">Le nœud Scatter est fini : densité par attribut, graine, nombre de points. Ses tests passent.</span>
      <div style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; color: #ab9dd3;">
        <span>Branche <span style="font-family: 'JetBrains Mono', monospace; color: #ebe8f8;">feature/scatter-sop</span></span>
        <span>Tickets fermés : #42, #43</span>
        <span>Relu par : relecteur, deux remarques traitées</span>
      </div>
      <a href="#" style="font-size: 14px;">Voir le diff et les raisons</a>
    </article>

    <article style="display: flex; flex-direction: column; gap: 12px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 700; color: #b763bd;">Support</span>
      <span style="font-size: 14px;">Cinq tickets traités, un en attente de ton oui (ci-dessus).</span>
      <div style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; color: #ab9dd3;">
        <span>#38 l'écran blanc : cause trouvée, correctif prêt</span>
        <span>#39 à #41 : fermés, avec un test chacun</span>
        <span>#44 : bloqué, il manque un fichier de modèle 3D</span>
      </div>
      <a href="#" style="font-size: 14px;">Voir les tickets</a>
    </article>

    <article style="display: flex; flex-direction: column; gap: 12px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
      <span style="font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 700; color: #d6b86a;">Produit</span>
      <span style="font-size: 14px;">Le scénario de la démo est écrit, à partir des tickets fermés cette nuit.</span>
      <div style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; color: #ab9dd3;">
        <span>Fichier <span style="font-family: 'JetBrains Mono', monospace; color: #ebe8f8;">docs/demo/scenario.md</span></span>
        <span>L'archiviste a rangé la nuit en 7 fiches</span>
      </div>
      <a href="#" style="font-size: 14px;">Lire le scénario</a>
    </article>
  </div>

  <section aria-labelledby="memoire" style="display: flex; flex-direction: column; gap: 10px; padding: 18px; border-radius: 14px; background: #1a1827; border: 1px solid #34314d;">
    <h2 id="memoire" style="margin: 0; font-family: 'Chakra Petch', sans-serif; font-size: 18px; font-weight: 600;">Ce que l'équipe a appris cette nuit</h2>
    <div style="display: flex; gap: 10px; font-size: 14px;"><span style="color: #8fc9a8;">fiche</span><span>Le viewport tombe sur WebGL quand WebGPU n'a pas d'adaptateur : <span style="font-family: 'JetBrains Mono', monospace; color: #ab9dd3;">src/engine/Engine.ts</span></span></div>
    <div style="display: flex; gap: 10px; font-size: 14px;"><span style="color: #8fc9a8;">fiche</span><span>Un nœud de géométrie fige ses normales dans l'attribut N du maillage</span></div>
    <div style="display: flex; gap: 10px; font-size: 14px;"><span style="color: #8fc9a8;">fiche</span><span>Le Scatter lit sa densité dans un attribut de sommet, pas dans une texture</span></div>
  </section>
<p style="margin: 0; position: absolute; left: 590px; top: 680px">https://cocoindex.io/</p><p style="margin: 0; position: absolute; left: 731px; top: 665px">https://cocoindex.io/</p></div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":960}}'>
class Component extends DCLogic {
  renderVals() { return {}; }
}
</script>
</body>
</html>

````
