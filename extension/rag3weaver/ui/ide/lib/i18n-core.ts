// **The IDE's languages, without React** (2 December 2026): what lib/i18n.tsx and its witness (lib/i18n.test.mjs)
// share. Catalogues are flat (`view.thing`), the same keys in every language, with `{name}` parameters.

export const LANGUAGES = ["en", "fr"] as const;
export type Language = (typeof LANGUAGES)[number];
export type Catalogue = Record<string, string>;
export type Catalogues = Record<Language, Catalogue>;

export function isLanguage(v: unknown): v is Language {
  return typeof v === "string" && (LANGUAGES as readonly string[]).includes(v);
}

/**
 * The person's choice (kept by the host), else English (Lucie, 2 December 2026: English by default, French by a flag).
 * The browser's languages are not read: on a French machine they would turn the default French.
 */
export function pickLanguage(from: { person?: string | null }): Language {
  return isLanguage(from.person) ? from.person : "en";
}

/** `key` in `lang`, its `{name}` filled; a key missing there falls back on English and `log` says so. */
export function translate(
  catalogues: Catalogues,
  lang: Language,
  key: string,
  params: Record<string, string | number> = {},
  log: (line: string) => void = (line) => console.warn(line),
): string {
  let text = catalogues[lang][key];
  if (text === undefined) {
    log(`[i18n] missing key ${key} in ${lang}; the English text replaces it`);
    text = catalogues.en[key] ?? key;
  }
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in params ? String(params[name]) : whole));
}

/** An amount in micro-units, in its currency, the way `lang` writes it; below a cent, four decimals. */
export function formatMoney(micro: number, currency: string, lang: Language): string {
  const amount = micro / 1_000_000;
  const small = amount !== 0 && Math.abs(amount) < 0.01;
  return new Intl.NumberFormat(lang, { style: "currency", currency, minimumFractionDigits: 2, maximumFractionDigits: small ? 4 : 2 }).format(amount);
}

/** A whole percentage the way `lang` writes it: 36% in English, 36 % in French. */
export function formatPercent(percent: number, lang: Language): string {
  return new Intl.NumberFormat(lang, { style: "percent", maximumFractionDigits: 0 }).format(percent / 100);
}
