// **The IDE's languages** (2 December 2026, Lucie: English by default, French by a flag). The language is the
// person's, kept by the host (English until they choose) (`GET`/`POST /ide/preferences {lang}`, ED's route), followed by every open window (the
// `preferences` state on the stream); localStorage only caches it for the first render. A view calls `t()`.
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import en from "../locales/en.json";
import fr from "../locales/fr.json";
import { onEtat } from "@/lib/host";
import { formatMoney, formatPercent, isLanguage, pickLanguage, translate, type Catalogues, type Language } from "@/lib/i18n-core";

export { LANGUAGES, type Language } from "@/lib/i18n-core";

export const CATALOGUES: Catalogues = { en, fr };
const CACHE = "rag3weaver.lang";

type Source = { read: () => Promise<Language | null>; write: (lang: Language) => Promise<void> };

/** The host's preference; a host without the route says so once, and the choice lives for the session. */
let source: Source = {
  read: async () => {
    const r = await fetch("/ide/preferences");
    if (r.status === 404) throw new Error("not served");
    const v = (await r.json()) as { ok?: boolean; result?: { lang?: unknown } };
    return v.ok && isLanguage(v.result?.lang) ? v.result.lang : null;
  },
  write: async (lang) => {
    const r = await fetch("/ide/preferences", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ lang }) });
    if (r.status === 404) throw new Error("not served");
    const v = (await r.json()) as { ok?: boolean; error?: string };
    if (!v.ok) throw new Error(v.error ?? "refused");
  },
};

/** Where the language is read and kept: the host's preference by default (a witness may set its own). */
export function setLangSource(read: Source["read"], write: Source["write"]): void {
  source = { read, write };
}

type I18n = {
  lang: Language;
  setLang: (lang: Language) => void;
  t: (key: string, params?: Record<string, string | number>) => string;
  money: (micro: number, currency: string) => string;
  percent: (percent: number) => string;
};

const I18nContext = createContext<I18n | null>(null);

function firstGuess(): Language {
  let cached: string | null = null;
  try {
    cached = localStorage.getItem(CACHE);
  } catch {
    cached = null;
  }
  return pickLanguage({ person: cached });
}

export function I18nProvider({ children }: { children: ReactNode }) {
  const [lang, setLangState] = useState<Language>(firstGuess);

  const adopt = useCallback((next: Language) => {
    setLangState(next);
    try {
      localStorage.setItem(CACHE, next);
    } catch {
      // A browser without storage: the host keeps the choice anyway.
    }
  }, []);

  useEffect(() => {
    let live = true;
    source.read().then(
      (kept) => {
        if (live && kept) adopt(kept);
      },
      () => console.info("[i18n] the host keeps no language preference yet (/ide/preferences): the choice lives for this session"),
    );
    // Another window chose: this one follows.
    const off = onEtat<{ lang?: unknown }>("preferences", null, (etat) => {
      if (isLanguage(etat?.lang)) adopt(etat.lang);
    });
    return () => {
      live = false;
      off();
    };
  }, [adopt]);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const setLang = useCallback(
    (next: Language) => {
      adopt(next);
      source.write(next).catch((e: Error) => console.info(`[i18n] the language is not kept by the host (${e.message}): it lives for this session`));
    },
    [adopt],
  );

  const value = useMemo<I18n>(
    () => ({
      lang,
      setLang,
      t: (key, params) => translate(CATALOGUES, lang, key, params),
      money: (micro, currency) => formatMoney(micro, currency, lang),
      percent: (p) => formatPercent(p, lang),
    }),
    [lang, setLang],
  );
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18n {
  const v = useContext(I18nContext);
  if (!v) throw new Error("useI18n outside of I18nProvider");
  return v;
}
