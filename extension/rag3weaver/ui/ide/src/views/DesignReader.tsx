import { useEffect, useRef, useState } from "react";
import { Download, FolderOpen } from "lucide-react";
import { Button } from "@/components/ui/button";

type OpenDesign = { name: string; preview: string; download: string };

// The trusted outer frame constrains the design's own frame navigations as well as its resources.
// The data document and its interactive subpages inherit the policy and the opaque sandbox.
const policy = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; frame-src data:; base-uri 'none'; form-action 'none'";
function previewDocument(html: string) {
  return `<!doctype html><meta http-equiv="Content-Security-Policy" content="${policy}">
    <style>html,body,iframe{width:100%;height:100%;margin:0;border:0;display:block}</style>
    <iframe title="Design" sandbox="allow-scripts" referrerpolicy="no-referrer"
      src="data:text/html;charset=utf-8,${encodeURIComponent(html)}"></iframe>`;
}

export function DesignReader() {
  const picker = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const [design, setDesign] = useState<OpenDesign | null>(null);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!file) return;
    let active = true;
    let download: string | undefined;
    async function open(selected: File) {
      if (!/\.html?$/i.test(selected.name)) throw new Error("Choisis un export HTML (.html ou .htm).");
      const html = await selected.text();
      if (!active) return;
      // Parse in a document without a browsing context. Nothing from the file joins the IDE's DOM.
      const doc = document.implementation.createHTMLDocument("");
      doc.documentElement.innerHTML = html;
      if (!doc.head?.querySelector(':scope > meta[name="hive-design"][content="1"]')) {
        throw new Error("Ce fichier ne contient pas le marqueur d’un export Design de la Ruche.");
      }
      const preview = previewDocument(html);
      // A download URL belonging to the IDE must never serve active HTML, even if opened directly.
      download = URL.createObjectURL(selected.slice(0, selected.size, "application/octet-stream"));
      setDesign({ name: selected.name, preview, download });
    }
    open(file).catch((e) => active && setError(e instanceof Error ? e.message : "Lecture du fichier impossible."));
    return () => {
      active = false;
      if (download) URL.revokeObjectURL(download);
    };
  }, [file]);

  return (
    <section className="space-y-4">
      <h1 className="font-[family-name:var(--hive-font-title)] text-2xl font-semibold">Design</h1>
      <p className="text-sm text-muted-foreground">Ouvre un export HTML local pour le parcourir et en transmettre une copie.</p>
      <div className="flex flex-wrap items-center gap-3">
        <input ref={picker} type="file" accept=".html,.htm,text/html" hidden aria-label="Ouvrir un export HTML"
          onChange={(event) => {
            const next = event.target.files?.[0];
            if (!next) return;
            event.target.value = "";
            setError("");
            setDesign(null);
            setFile(next);
          }} />
        <Button onClick={() => picker.current?.click()}><FolderOpen aria-hidden />Ouvrir un export HTML</Button>
        {design && <Button asChild variant="outline"><a href={design.download} download={design.name}><Download aria-hidden />Télécharger</a></Button>}
        <span role="status" className="min-w-0 break-all text-sm text-muted-foreground">{design?.name ?? (file && !error ? "Lecture…" : "")}</span>
      </div>
      {error && <p role="alert" className="text-sm text-destructive">{error}</p>}
      {design && <iframe title={`Aperçu de ${design.name}`} sandbox="allow-scripts" referrerPolicy="no-referrer"
        srcDoc={design.preview} className="h-[75dvh] w-full rounded-md border bg-white" />}
    </section>
  );
}
