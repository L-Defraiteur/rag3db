import { LANGUAGES, useI18n, type Language } from "@/lib/i18n";

/** Each language in its own name and flag: the person reads it whatever the current language. */
const FLAGS: Record<Language, { flag: string; name: string }> = {
  en: { flag: "🇬🇧", name: "English" },
  fr: { flag: "🇫🇷", name: "Français" },
};

/** **The language flags** of the IDE's header (Lucie, 2 December 2026): a click switches without reloading. */
export function LanguageFlags() {
  const { lang, setLang, t } = useI18n();
  return (
    <div role="group" aria-label={t("language.label")} data-language-flags className="flex items-center gap-0.5">
      {LANGUAGES.map((l) => (
        <button
          key={l}
          type="button"
          lang={l}
          aria-pressed={lang === l}
          aria-label={FLAGS[l].name}
          title={t("language.switch", { name: FLAGS[l].name })}
          data-lang={l}
          onClick={() => setLang(l)}
          className={`rounded-[6px] px-1.5 py-0.5 text-base leading-none ${lang === l ? "bg-[var(--hive-border)]" : "opacity-60 hover:opacity-100"}`}
        >
          <span aria-hidden>{FLAGS[l].flag}</span> <span>{FLAGS[l].name}</span>
        </button>
      ))}
    </div>
  );
}
