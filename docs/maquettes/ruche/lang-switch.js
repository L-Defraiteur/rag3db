// from luciformresearch-site ui/lang-switch.js @ 6deba250a8 — do not edit here; edit ui/lang-switch.js and run ui/sync.sh
// <lr-lang-switch> — the one language switch of Luciform Research's sites: the text link of the LR site's navigation
// (« Français » on an English page, « English » on a French one), styled by each page like its other navigation links. No framework; a custom element
// any page can use: the LR site (Next), nect4r's console (Vite + React), the hive's static landing, t0w3r, the IDE.
//
//   <lr-lang-switch lang="en"></lr-lang-switch>                  in place: tells the page (event "lr-lang") to switch
//   <lr-lang-switch lang="en" href="/fr/pricing/"></lr-lang-switch>  a site with a page per language: goes there
//
// The choice is remembered for every site of ours at once: a cookie lr_lang on .luciformresearch.com (one year), or
// localStorage elsewhere (localhost, *.pages.dev). LrLang.get() gives the language a page should open in: the choice,
// else the browser's language, else English.
(() => {
  const ZONE = "luciformresearch.com";
  const KEY = "lr_lang";
  const LABEL = { en: "Français", fr: "English" }; // the link shows the other language, in that language
  const ours = () => location.hostname === ZONE || location.hostname.endsWith("." + ZONE);

  const LrLang = {
    get() {
      const c = document.cookie.match(/(?:^|;\s*)lr_lang=(en|fr)\b/);
      if (c) return c[1];
      try { const s = localStorage.getItem(KEY); if (s === "en" || s === "fr") return s; } catch (e) { /* none */ }
      return (navigator.language || "en").toLowerCase().startsWith("fr") ? "fr" : "en";
    },
    set(lang) {
      if (ours()) document.cookie = `${KEY}=${lang}; Domain=${ZONE}; Path=/; Max-Age=31536000; SameSite=Lax; Secure`;
      try { localStorage.setItem(KEY, lang); } catch (e) { /* none */ }
    },
  };
  window.LrLang = LrLang;

  class LrLangSwitch extends HTMLElement {
    static get observedAttributes() { return ["lang", "href"]; }
    connectedCallback() { this.render(); }
    attributeChangedCallback() { if (this.isConnected) this.render(); }
    render() {
      const lang = this.getAttribute("lang") === "fr" ? "fr" : "en";
      const other = lang === "fr" ? "en" : "fr";
      // A link already rendered by the page (a server-rendered site, hydrated by React) is kept as it is — changing it
      // would break the hydration; only its click is taken. Otherwise the element makes it.
      const given = this.querySelector("a[data-lr]");
      const a = given || this.querySelector("a") || this.appendChild(document.createElement("a"));
      a.onclick = (ev) => {
        LrLang.set(other);
        if (!this.getAttribute("href")) {
          ev.preventDefault();
          this.dispatchEvent(new CustomEvent("lr-lang", { detail: { lang: other }, bubbles: true }));
        }
      };
      if (given) return;
      a.textContent = LABEL[lang];
      a.lang = other;
      a.hreflang = other;
      a.href = this.getAttribute("href") || "#";
      // No style of its own: it is a link of the navigation, styled by the page like the links beside it.
    }
  }
  if (!customElements.get("lr-lang-switch")) customElements.define("lr-lang-switch", LrLangSwitch);
})();
