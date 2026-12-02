// **The IDE's front with hot reload** (29 November 2026, Lucie: « possible d'avoir du hot reload sur le front ? »): a
// development server for the design phase. esbuild and tailwind watch the sources into `.dev/` (ignored by git); the
// server answers the bundle's three files from there, and passes every other request to a running host (the API, the
// pages, the stream). A changed sheet is swapped in place; changed code reloads the page. Nothing is written into
// templates/ide/app: the committed bundle stays `node build.mjs`'s.
//
//   node dev.mjs [--port 7992] [--host http://127.0.0.1:7991]
import { context } from "esbuild";
import { spawn } from "node:child_process";
import { createServer, request as httpRequest } from "node:http";
import { mkdirSync, readFileSync, watch, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { fontCss } from "./fonts.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const arg = (name, dflt) => { const i = process.argv.indexOf(name); return i > 0 ? process.argv[i + 1] : dflt; };
const port = Number(arg("--port", "7992"));
const upstream = new URL(arg("--host", "http://127.0.0.1:7991"));
const out = join(here, ".dev");
mkdirSync(out, { recursive: true });

// **What changed, by a counter the page asks for** (30 November 2026): each tab used to hold an event stream here, a
// long connection; with the IDE's own shared stream, five tabs reached the browser's six connections to an origin, and
// a new request (the host's state) waited for ever. A tab now asks every second, by a short request that holds nothing.
const version = { js: 0, css: 0 };
const tell = (what) => { version[what === "css" ? "css" : "js"]++; };

const reloadOnEnd = { name: "reload", setup(b) { b.onEnd((r) => { if (!r.errors.length) { console.log(`[dev] ${b.initialOptions.outfile.split("/").pop()} rebâti`); tell("js"); } }); } };
const common = { bundle: true, target: "es2022", sourcemap: "inline", logLevel: "warning", absWorkingDir: here, plugins: [reloadOnEnd] };
const app = await context({ ...common, entryPoints: [join(here, "src/main.tsx")], format: "esm", jsx: "automatic", define: { "process.env.NODE_ENV": '"development"' }, outfile: join(out, "app.js") });
const worker = await context({ ...common, entryPoints: [join(here, "lib/flux-worker.ts")], format: "iife", outfile: join(out, "flux-worker.js") });
await Promise.all([app.watch(), worker.watch()]);

const tw = spawn(join(here, "node_modules/.bin/tailwindcss"), ["-i", join(here, "src/app.css"), "-o", join(out, "app.css"), "--watch=always", "--cwd", here], { stdio: ["ignore", "inherit", "inherit"] });
process.on("exit", () => tw.kill());
let cssTimer;
const watchCss = () => watch(out, (_, f) => { if (f === "app.css") { clearTimeout(cssTimer); cssTimer = setTimeout(() => tell("css"), 80); } });
watchCss();

const fonts = fontCss(here);
const live = `<script>(() => { let seen = null; const ask = async () => { try { const v = await (await fetch("/ide/__dev", { cache: "no-store" })).json(); if (seen && v.js !== seen.js) return location.reload(); if (seen && v.css !== seen.css) { const l = document.querySelector('link[href^="/ide/app.css"]'); if (l) l.href = "/ide/app.css?t=" + Date.now(); } seen = v; } catch {} setTimeout(ask, 1000); }; ask(); })();</script>`;

// The pages the IDE routes itself, served as its index by the host's `/ide/`; and the images of the bundle.
const pages = new Set(["/ide/design", "/ide/composants", "/ide/workflows", "/ide/memoire", "/ide/parametres", "/ide/matin", "/ide/depuis", "/ide/fil"]);
const images = { "/ide/logo.webp": "image/webp", "/ide/favicon.png": "image/png" };
const own = { "/ide/app.js": ["app.js", "text/javascript; charset=utf-8"], "/ide/flux-worker.js": ["flux-worker.js", "text/javascript; charset=utf-8"], "/ide/app.css": ["app.css", "text/css; charset=utf-8"] };

createServer((req, res) => {
  const path = (req.url ?? "/").split("?")[0];
  if (path === "/ide/__dev") {
    res.writeHead(200, { "Content-Type": "application/json", "Cache-Control": "no-store" });
    res.end(JSON.stringify(version));
    return;
  }
  if (own[path] && existsSync(join(out, own[path][0]))) {
    let body = readFileSync(join(out, own[path][0]));
    if (path === "/ide/app.css") body = Buffer.concat([body, Buffer.from(fonts)]);
    res.writeHead(200, { "Content-Type": own[path][1], "Cache-Control": "no-cache" });
    res.end(body);
    return;
  }
  if (images[path]) {
    res.writeHead(200, { "Content-Type": images[path], "Cache-Control": "no-cache" });
    res.end(readFileSync(join(here, "../../templates/ide/app", path.slice(5))));
    return;
  }
  if (pages.has(path) || path.startsWith("/ide/fil/")) req.url = "/ide/";
  // Everything else is the host's: the API, the stream, the pages (an HTML page gets the reload script).
  const p = httpRequest({ hostname: upstream.hostname, port: upstream.port, path: req.url, method: req.method, headers: { ...req.headers, host: upstream.host } }, (up) => {
    const html = (up.headers["content-type"] ?? "").startsWith("text/html");
    if (!html) {
      res.writeHead(up.statusCode ?? 502, up.headers);
      up.pipe(res);
      return;
    }
    const chunks = [];
    up.on("data", (c) => chunks.push(c));
    up.on("end", () => {
      const text = Buffer.concat(chunks).toString("utf8").replace("</body>", `${live}</body>`);
      const headers = { ...up.headers };
      delete headers["content-length"];
      res.writeHead(up.statusCode ?? 200, headers);
      res.end(text);
    });
  });
  p.on("error", (e) => { res.writeHead(502, { "Content-Type": "text/plain; charset=utf-8" }); res.end(`l'hôte ${upstream.href} ne répond pas : ${e.message}`); });
  req.pipe(p);
}).listen(port, "127.0.0.1", () => console.log(`[dev] http://127.0.0.1:${port}/ide/ — à chaud ; l'hôte : ${upstream.href}`));
