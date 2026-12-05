// Sonde de l'essai T0 : ce que la page de l'IDE trouve sous WebKitGTK. Injectée avant tout script de la page, à chaque
// document ; ne poste qu'une fois, depuis la page de l'IDE (pas la page d'entrée qui redirige).
(() => {
  if (window.__t0) return;
  const t0 = (window.__t0 = { erreurs: [], csp: [], rejets: [] });
  addEventListener("error", (e) => t0.erreurs.push(String(e.message || e.error || e) + " @ " + (e.filename || "") + ":" + (e.lineno || "")));
  addEventListener("unhandledrejection", (e) => t0.rejets.push(String(e.reason && (e.reason.stack || e.reason))));
  addEventListener("securitypolicyviolation", (e) => t0.csp.push(e.violatedDirective + " " + e.blockedURI));
  const relever = async () => {
    const attendre = (ms) => new Promise((r) => setTimeout(r, ms));
    let flux = null;
    for (let i = 0; i < 40; i++) {
      flux = window.__ide?.flux?.readyState ?? null;
      if (flux === 1) break;
      await attendre(500);
    }
    let releveFlux = null;
    try { releveFlux = window.__ide?.fluxReleve ? await Promise.race([window.__ide.fluxReleve(), attendre(3000).then(() => "pas de réponse en 3 s")]) : "absent"; } catch (e) { releveFlux = "erreur : " + e; }
    let gpu = null;
    try { gpu = navigator.gpu ? (await navigator.gpu.requestAdapter()) ? "adaptateur" : "navigator.gpu sans adaptateur" : "absent"; } catch (e) { gpu = "erreur : " + e; }
    const polices = [...(document.fonts || [])].map((f) => f.family + ":" + f.status);
    const nav = performance.getEntriesByType("navigation")[0];
    const r = {
      adresse: location.href,
      ua: navigator.userAgent,
      charge_ms: nav ? Math.round(nav.loadEventEnd || nav.domComplete) : null,
      dom: { titre: document.title, enfants_de_body: document.body?.children.length ?? 0, texte: (document.body?.innerText || "").slice(0, 400) },
      api: {
        SharedWorker: typeof SharedWorker, EventSource: typeof EventSource, WebSocket: typeof WebSocket, BroadcastChannel: typeof BroadcastChannel,
        clipboard: !!navigator.clipboard, clipboard_read: !!navigator.clipboard?.read, ResizeObserver: typeof ResizeObserver, structuredClone: typeof structuredClone,
        OffscreenCanvas: typeof OffscreenCanvas, webgl2: !!document.createElement("canvas").getContext("webgl2"), gpu,
      },
      flux: { readyState: flux, releve: releveFlux },
      polices: { chargees: polices.filter((p) => p.endsWith(":loaded")).length, en_tout: polices.length, echouees: polices.filter((p) => p.endsWith(":error")) },
      erreurs: t0.erreurs, rejets: t0.rejets, csp: t0.csp,
      depart_coquille_ms: __DEPART_MS__,
    };
    try { await fetch("http://127.0.0.1:__PORT__/releve", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(r) }); } catch (e) { console.error("essai T0 : relevé non posté", e); }
  };
  const lancer = () => { if (location.pathname.startsWith("/ide") && !location.pathname.startsWith("/ide/entrer")) setTimeout(relever, 1500); };
  if (document.readyState === "complete") lancer(); else addEventListener("load", lancer);
})();
