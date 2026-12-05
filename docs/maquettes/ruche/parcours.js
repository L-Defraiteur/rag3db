// The newcomer's journey (5 December 2026): the language of its screens. Each page declares its texts as
// window.TEXTS = {en: {...}, fr: {...}}; elements carry data-i18n (text), data-i18n-html (markup) or data-i18n-aria.
// The switch is <lr-lang-switch>, the one of all Luciform Research's sites (lang-switch.js, copied from the LR site
// by its ui/sync.sh): it keeps the choice for every site and tells the page by the event « lr-lang ».
(function () {
  const COMMON = {
    en: { machines: "My machines", plan: "My plan", signOut: "Sign out", sample: "Sample Person",
      j1: "Account", j2: "Plan", j3: "Add a machine", j4: "My machines", j5: "First opening", j6: "My plan",
      foot1: "the hive · rag3weaver, a Luciform Research product. Mock-up with sample data.", foot2: "Source-available (LRSL) · inference by nect4r" },
    fr: { machines: "Mes machines", plan: "Mon plan", signOut: "Se déconnecter", sample: "Personne d’exemple",
      j1: "Compte", j2: "Plan", j3: "Ajouter une machine", j4: "Mes machines", j5: "Première ouverture", j6: "Mon plan",
      foot1: "la ruche · rag3weaver, un produit de Luciform Research. Maquette, données d’exemple.", foot2: "Source disponible (LRSL) · inférence par nect4r" }
  };
  let lang = window.LrLang ? window.LrLang.get() : "en";
  function text(key) {
    const page = (window.TEXTS || {})[lang] || {};
    return key in page ? page[key] : COMMON[lang][key];
  }
  function apply() {
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach((e) => { e.textContent = text(e.dataset.i18n); });
    document.querySelectorAll("[data-i18n-html]").forEach((e) => { e.innerHTML = text(e.dataset.i18nHtml); });
    document.querySelectorAll("[data-i18n-aria]").forEach((e) => { e.setAttribute("aria-label", text(e.dataset.i18nAria)); });
    document.querySelectorAll("lr-lang-switch").forEach((s) => s.setAttribute("lang", lang));
    if (typeof window.onLang === "function") window.onLang(lang, text);
  }
  document.addEventListener("lr-lang", (e) => { lang = e.detail.lang; apply(); });
  window.hiveText = text;
  document.addEventListener("DOMContentLoaded", apply);
})();
