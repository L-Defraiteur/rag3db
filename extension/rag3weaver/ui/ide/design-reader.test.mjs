import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { createServer } from "node:http";
import { once } from "node:events";
import { join } from "node:path";
import { chromium } from "playwright-core";

// Run against the served bundle without starting a daemon or requiring a design compiler.
async function openReader(t) {
  const browser = await chromium.launch({ executablePath: process.env.CHROME_BIN });
  t.after(() => browser.close());
  const page = await browser.newPage();
  page.setDefaultTimeout(4000);
  const assets = new URL("../../templates/ide/app/", import.meta.url);
  const requests = [];
  const mime = { "app.js": "text/javascript", "app.css": "text/css", "logo.webp": "image/webp", "favicon.png": "image/png" };
  const host = createServer(async (req, res) => {
    requests.push(req.url);
    const asset = req.url.slice(5);
    if (req.url === "/ide/" || req.url === "/ide/design") {
      res.writeHead(200, { "Content-Type": "text/html" });
      res.end(await readFile(new URL("index.html", assets)));
    } else if (Object.hasOwn(mime, asset)) {
      res.writeHead(200, { "Content-Type": mime[asset] });
      res.end(await readFile(new URL(asset, assets)));
    } else {
      res.writeHead(503).end();
    }
  });
  host.listen(0, "127.0.0.1");
  await once(host, "listening");
  t.after(() => host.close());
  await page.goto(`http://127.0.0.1:${host.address().port}/ide/`);
  await page.getByRole("navigation").waitFor();
  const tab = page.getByRole("navigation").getByRole("link", { name: "Design", exact: true });
  assert.equal(await tab.count(), 1, "Design is reachable from the hive navigation");
  await tab.click();
  assert.equal(await tab.getAttribute("aria-current"), "page");
  return { page, requests };
}

test("Ruche opens a local design, isolates its interactive pages and downloads the original", async (t) => {
  const { page, requests } = await openReader(t);
  const input = page.getByLabel("Ouvrir un export HTML");
  const download = page.getByRole("link", { name: "Télécharger" });
  const preview = page.locator("main iframe");
  const marker = '<META content="1" name="hive-design">';
  const html = `<!doctype html>\r\n<html><head>${marker}</head><body>
    <button onclick="this.textContent='Page suivante'">Suivant</button>
    <iframe srcdoc="<button onclick=&quot;this.textContent='Activé'&quot;>Activer</button>"></iframe>
    </body></html>`;
  const upload = (name, source) => input.setInputFiles({ name, mimeType: "text/html", buffer: Buffer.from(source) });
  await upload("équipe.html", html);
  await download.waitFor();
  assert.equal(await preview.getAttribute("sandbox"), "allow-scripts");
  const design = page.frameLocator("main iframe").frameLocator("iframe");
  await design.getByRole("button", { name: "Suivant" }).click();
  await design.getByRole("button", { name: "Page suivante" }).waitFor();
  assert.equal(await design.locator("body").evaluate(() => self.origin), "null");
  const child = design.frameLocator("iframe");
  await child.getByText("Activer").click();
  await child.getByText("Activé").waitFor();
  assert.equal(await child.locator("body").evaluate(() => self.origin), "null");

  const saved = page.waitForEvent("download");
  await download.click();
  const file = await saved;
  assert.equal(file.suggestedFilename(), "équipe.html");
  assert.deepEqual(await readFile(await file.path()), Buffer.from(html));

  for (const [name, source] of [
    ["texte.txt", html],
    ["ancien.html", "<meta name=hive-design content=2>"],
    ["commentaire.html", `<!-- ${marker} --><img src="/rejected-image">`],
    ["script.html", `<script>const text = '${marker}'</script>`],
  ]) {
    await upload(name, source);
    await page.getByRole("alert").waitFor();
    assert.equal(await preview.count(), 0, name);
    assert.equal(await download.count(), 0, name);
  }
  assert.ok(!requests.includes("/rejected-image"));
  await upload("équipe.html", html);
  await download.waitFor();
});

// When supplied, exercise the compiler's real self-contained exports in the same built UI.
const exportsDir = process.env.DESIGN_EXPORTS_DIR;
if (exportsDir) {
  for (const name of ["ruche", "nect4r", "t0w3r"]) {
    test(`all srcdoc boards in ${name}.html render inside the IDE`, async (t) => {
      const { page } = await openReader(t);
      const path = join(exportsDir, name + ".html");
      await page.getByLabel("Ouvrir un export HTML").setInputFiles(path);
      const viewer = page.frameLocator("main iframe").frameLocator("iframe");
      const select = viewer.locator("#boards");
      await select.waitFor();
      const names = await select.locator("option").evaluateAll((opts) => opts.map((o) => o.value));
      assert.ok(names.length > 0);
      for (const [index, board] of names.entries()) {
        if (index > 0) {
          const loaded = page.waitForEvent("framenavigated", (frame) => frame.url() === "about:srcdoc" && frame.parentFrame()?.url().startsWith("data:"));
          await select.selectOption(board);
          await loaded;
        }
        const frame = viewer.frameLocator("iframe#board[srcdoc]");
        await frame.locator("body > :not(script,style)").first().waitFor({ state: "attached" });
        await viewer.locator("iframe#board").waitFor({ state: "visible" });
        assert.ok((await frame.locator("body").innerText()).trim(), board);
        assert.equal(await frame.locator("body").evaluate(() => self.origin), "null", board);
        assert.equal(await viewer.locator("#error").isVisible(), false, board);
      }
      const saved = page.waitForEvent("download");
      await page.getByRole("link", { name: "Télécharger" }).click();
      const file = await saved;
      assert.deepEqual(await readFile(await file.path()), await readFile(path));
      t.diagnostic(`${names.length} boards rendered with opaque origins, original bytes downloaded`);
    });
  }
}
