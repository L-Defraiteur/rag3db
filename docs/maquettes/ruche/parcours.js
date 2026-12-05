// The newcomer's journey (5 December 2026): the language of its screens. Each page declares its texts as
// window.TEXTS = {en: {...}, fr: {...}}; elements carry data-i18n (text), data-i18n-html (markup) or data-i18n-aria.
// The language link is the LR site's: a plain link naming the other language (« Français » / « English »). The
// choice is the home page's too (localStorage « hive-lang »), so the whole journey follows it.
(function () {
  const COMMON = {
    en: { other: "Français", machines: "My machines", plan: "My plan", signOut: "Sign out", sample: "Sample Person",
      j1: "Account", j2: "Plan", j3: "Add a machine", j4: "My machines", j5: "First opening", j6: "My plan",
      foot1: "the hive · rag3weaver, a Luciform Research product. Mock-up with sample data.", foot2: "Source-available (LRSL) · inference by nect4r" },
    fr: { other: "English", machines: "Mes machines", plan: "Mon plan", signOut: "Se déconnecter", sample: "Personne d’exemple",
      j1: "Compte", j2: "Plan", j3: "Ajouter une machine", j4: "Mes machines", j5: "Première ouverture", j6: "Mon plan",
      foot1: "la ruche · rag3weaver, un produit de Luciform Research. Maquette, données d’exemple.", foot2: "Source disponible (LRSL) · inférence par nect4r" }
  };
  let lang = "en";
  try { if (localStorage.getItem("hive-lang") === "fr") lang = "fr"; } catch (e) { /* none */ }
  function text(key) {
    const page = (window.TEXTS || {})[lang] || {};
    return key in page ? page[key] : COMMON[lang][key];
  }
  function apply() {
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach((e) => { e.textContent = text(e.dataset.i18n); });
    document.querySelectorAll("[data-i18n-html]").forEach((e) => { e.innerHTML = text(e.dataset.i18nHtml); });
    document.querySelectorAll("[data-i18n-aria]").forEach((e) => { e.setAttribute("aria-label", text(e.dataset.i18nAria)); });
    document.querySelectorAll(".lang-link").forEach((a) => {
      a.textContent = COMMON[lang].other;
      a.lang = a.hreflang = lang === "fr" ? "en" : "fr";
    });
    if (typeof window.onLang === "function") window.onLang(lang, text);
  }
  document.addEventListener("click", (e) => {
    const a = e.target.closest && e.target.closest(".lang-link");
    if (!a) return;
    e.preventDefault();
    lang = lang === "fr" ? "en" : "fr";
    try { localStorage.setItem("hive-lang", lang); } catch (err) { /* none */ }
    apply();
  });
  window.hiveText = text;
  document.addEventListener("DOMContentLoaded", apply);
})();
