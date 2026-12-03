// The witness of the IDE's languages (2 December 2026, Lucie: the whole IDE in English by default, French by a flag).
// Played by `node build.mjs --check`, so it never stays aside: node reads the TypeScript without a bundler.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { formatMoney, formatPercent, pickLanguage, translate } from "./i18n-core.ts";

const here = dirname(fileURLToPath(import.meta.url));
const read = (lang) => JSON.parse(readFileSync(join(here, "..", "locales", `${lang}.json`), "utf8"));
const en = read("en");
const fr = read("fr");
const flat = (s) => s.replace(/\s/g, " ");

// The same keys in English and French, and no empty text.
assert.deepEqual(Object.keys(fr).sort(), Object.keys(en).sort(), "fr.json and en.json differ in their keys");
for (const [lang, cat] of [["en", en], ["fr", fr]]) for (const [k, v] of Object.entries(cat)) assert.ok(String(v).trim(), `${lang}: ${k} is empty`);

// Every key the IDE names (t("…") in src/ and lib/) has its text.
const files = (dir) => readdirSync(dir).flatMap((n) => (statSync(join(dir, n)).isDirectory() ? files(join(dir, n)) : /\.(tsx?|mjs)$/.test(n) ? [join(dir, n)] : []));
const named = new Set();
for (const f of [...files(join(here, "..", "src")), ...files(here)]) {
  // Synthetic source strings in test modules are not served application code.
  if (f.endsWith(".test.mjs")) continue;
  for (const m of readFileSync(f, "utf8").matchAll(/\bt\(\s*["'`]([a-z][a-z0-9_.]*)["'`]/g)) named.add(m[1]);
}
const missing = [...named].filter((k) => !(k in en));
assert.deepEqual(missing, [], `keys named in the IDE without a text: ${missing.join(", ")}`);

// {name} parameters; a key missing in French falls back on English and the log says so; an unknown key is itself.
const said = [];
const log = (line) => said.push(line);
const cats = { en: { "x.hello": "Hello {name}", "x.only_en": "Only in English" }, fr: { "x.hello": "Bonjour {name}" } };
assert.equal(translate(cats, "fr", "x.hello", { name: "Lucie" }, log), "Bonjour Lucie");
assert.equal(translate(cats, "fr", "x.only_en", {}, log), "Only in English");
assert.ok(said.some((l) => l.includes("x.only_en") && l.includes("fr")), "the fallback is said in the log");
assert.equal(translate(cats, "en", "x.nowhere", {}, log), "x.nowhere");

// The language: the person's choice kept by the host, else English — never the browser's (a French machine would
// turn the default French; Lucie: English by default, French by a flag).
assert.equal(pickLanguage({ person: "fr" }), "fr");
assert.equal(pickLanguage({ person: null }), "en");
assert.equal(pickLanguage({ person: "xx" }), "en");

// Amounts and percentages the way each language writes them (the defects most often met on nect4r's console).
assert.equal(formatMoney(315_500_000, "EUR", "en"), "€315.50");
assert.equal(flat(formatMoney(315_500_000, "EUR", "fr")), "315,50 €");
assert.equal(formatMoney(4_200, "EUR", "en"), "€0.0042");
assert.equal(formatPercent(36, "en"), "36%");
assert.equal(flat(formatPercent(36, "fr")), "36 %");

console.log("VERT : les langues de l'IDE — mêmes clés en anglais et en français, aucune clé nommée sans texte, repli dit au journal, montants selon la langue");
