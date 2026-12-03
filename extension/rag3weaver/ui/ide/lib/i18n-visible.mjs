// The IDE's migration guard: real JSX syntax, including visible attributes and label objects.
import ts from "typescript";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const attributes = new Set(["title", "placeholder", "aria-label"]);
const technicalText = new Set(["rag3weaver-backend ide --open"]);
export function findVisibleLiterals(source, filename) {
  const file = ts.createSourceFile(filename, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const found = [];
  const literal = (text, node) => {
    text = text.replace(/\s+/gu, " ").trim();
    if (/\p{L}/u.test(text) && !technicalText.has(text))
      found.push({ file: filename, line: file.getLineAndCharacterOfPosition(node.getStart(file)).line + 1, text });
  };
  const expression = (node) => {
    if (!node) return;
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) literal(node.text, node);
    else if (ts.isTemplateExpression(node)) {
      literal(node.head.text, node.head);
      for (const span of node.templateSpans) literal(span.literal.text, span.literal);
    } else if (ts.isConditionalExpression(node)) {
      expression(node.whenTrue); expression(node.whenFalse);
    } else if (ts.isParenthesizedExpression(node)) expression(node.expression);
    else if (ts.isBinaryExpression(node)) { expression(node.left); expression(node.right); }
    // Calls (including t), identifiers and property reads are not authored visible literals.
  };
  const visit = (node) => {
    if (ts.isJsxText(node)) literal(node.text, node);
    else if (ts.isJsxAttribute(node) && attributes.has(node.name.getText(file))) {
      const value = node.initializer;
      if (value && ts.isJsxExpression(value)) expression(value.expression);
      else expression(value);
    } else if (ts.isJsxExpression(node) && !ts.isJsxAttribute(node.parent)) expression(node.expression);
    else if (ts.isPropertyAssignment(node) && ["label", "title", "placeholder", "aria-label"].includes(node.name.getText(file).replace(/^['"]|['"]$/g, ""))) expression(node.initializer);
    ts.forEachChild(node, visit);
  };
  visit(file);
  return found;
}

export function checkVisibleText(root) {
  const pending = JSON.parse(readFileSync(join(root, "lib/i18n-pending.json"), "utf8"));
  if (new Set(pending).size !== pending.length) throw new Error("duplicate pending view");
  const files = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path) : path.endsWith(".tsx") ? [path] : [];
  });
  const sources = [...files(join(root, "src")), ...files(join(root, "lib"))];
  const names = new Set(sources.map((p) => relative(root, p)));
  for (const name of pending) if (!names.has(name)) throw new Error(`pending view no longer exists: ${name}`);
  return sources.filter((p) => !pending.includes(relative(root, p)))
    .flatMap((p) => findVisibleLiterals(readFileSync(p, "utf8"), relative(root, p)));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const violations = checkVisibleText(resolve(dirname(fileURLToPath(import.meta.url)), ".."));
  for (const row of violations) console.error(`${row.file}:${row.line}: untranslated visible text: ${row.text}`);
  if (violations.length) process.exitCode = 1;
  else console.log("VISIBLE_TEXT_GUARD GREEN: migrated views contain no authored visible literals");
}
