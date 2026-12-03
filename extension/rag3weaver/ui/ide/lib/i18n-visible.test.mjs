// The L0 contract: inspect JSX with the TypeScript parser, not a grep over source text.
import assert from "node:assert/strict";
import { findVisibleLiterals } from "./i18n-visible.mjs";

for (const source of [
  '<p>Bonjour</p>',
  '<input title="Ouvrir" placeholder="Chercher" aria-label="Nom" />',
  '<p>{ready ? "Prêt" : "En attente"}</p>',
  '<p>{`Nouvel essai dans ${n} s`}</p>',
  'const tabs = [{id: "home", label: "Accueil", href: "/ide/"}];',
]) assert.ok(findVisibleLiterals(source, "fixture.tsx").length > 0, source);
for (const source of [
  '<p>{t("shell.loading")}</p>',
  '<input title={t("shell.theme")} placeholder={t("shell.search")} aria-label={t("shell.name")} />',
  '<p>{agent.content}</p>',
  '<span id="flux" data-state="ouvert" className="text-primary">{t("shell.stream")}</span>',
  '<code>rag3weaver-backend ide --open</code>',
  '<p>{t("shell.count", {n: items.length})}</p>',
  '// <p>Not a JSX node</p>\nconst selector = "[aria-label=Nom]";',
]) assert.deepEqual(findVisibleLiterals(source, "fixture.tsx"), [], source);
assert.equal(findVisibleLiterals('<p>First line\nSecond line</p>', 'fixture.tsx')[0].line, 1);
console.log('VISIBLE_TEXT_GUARD_TESTS GREEN: JSX text, attributes, expressions and labels; technical values and translated/content expressions preserved');
