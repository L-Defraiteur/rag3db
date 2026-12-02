import { useEffect, useState } from "react";
import { Folder, FileText } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { displayName, call, type HostState } from "@/lib/host";
import { fileLink } from "@/views/File";
import { SearchBox } from "@/components/SearchBox";

// **L'arbre d'un backend** (page 08, vue 7) : les dossiers puis les fichiers sous
// un préfixe, chacun avec ses lignes, « modifié depuis l'index » ou « non indexé ».
// Repère gardé : les `#vue li a` sont, dans l'ordre, les dossiers (`nom/`) puis
// les fichiers.
type Entry = { path: string; lines?: number | null; stale?: boolean; indexed?: boolean };
// The listing at depth 1, like `ls` (2 December 2026): the folders where it stops, each with its files counted at every
// depth, then the folder's own files.
type Listing = { about: string; dirs: { path: string; files: number }[]; entries: Entry[]; total: number; listed: number; returned: number };
const enc = (s: string) => s.split("/").map(encodeURIComponent).join("/");

export function Tree({ id, dir, state }: { id: string; dir: string; state: HostState }) {
  const backend = state.backends.find((b) => b.id === id);
  const prefix = dir ? (dir.endsWith("/") ? dir : dir + "/") : "";
  const [r, setR] = useState<Listing | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (!backend) return;
    (call(backend.manifest, "list_files", { path_prefix: prefix, depth: "1", limit: 2000, format: "json" }) as Promise<Listing>).then(setR).catch((e: Error) => setError(e.message));
  }, [backend?.manifest, prefix]);
  if (!backend) return <p className="text-destructive">dépôt inconnu : {id}</p>;
  const folders = new Map<string, number>((r?.dirs ?? []).map((d) => [d.path.slice(prefix.length).replace(/\/$/, ""), d.files]));
  const files: Entry[] = [...(r?.entries ?? [])];
  const parts = prefix.split("/").filter(Boolean);
  return (
    <>
      <p id="fil" className="text-xs text-muted-foreground mb-3">
        <a href={`/ide/code/${id}/arbre/`} className="hover:underline">{displayName(backend)}</a>
        {parts.map((p, i) => <span key={i}>{" / "}<a href={`/ide/code/${id}/arbre/${enc(parts.slice(0, i + 1).join("/"))}/`} className="hover:underline">{p}</a></span>)}
      </p>
      <SearchBox key={prefix} id={id} dir={prefix} />
      <h1 className="text-xl font-semibold mb-2 font-mono">{prefix || "/"}</h1>
      {error ? <p className="text-destructive" role="alert">{error}</p> : null}
      {r ? (
        <>
          {r.listed > r.returned ? <p className="note text-xs text-muted-foreground">{r.returned} entrées montrées sur {r.listed} dans ce dossier.</p> : null}
          <ul className="liste grid gap-0.5 text-sm">
            {[...folders.entries()].sort().map(([d, n]) => (
              <li key={`d:${d}`} className="flex items-center gap-2">
                <Folder className="size-3.5 text-muted-foreground" aria-hidden />
                <a href={`/ide/code/${id}/arbre/${enc(prefix + d)}/`} className="hover:underline">{d + "/"}</a>
                <span className="meta text-xs text-muted-foreground">{n} fichier{n > 1 ? "s" : ""}</span>
              </li>
            ))}
            {files.sort((a, b) => a.path.localeCompare(b.path)).map((e) => (
              <li key={e.path} className="flex items-center gap-2">
                <FileText className="size-3.5 text-muted-foreground" aria-hidden />
                <a href={fileLink(id, e.path)} className="hover:underline">{e.path.slice(prefix.length)}</a>
                <span className="meta text-xs text-muted-foreground">{e.lines != null ? `${e.lines} lignes` : ""}</span>
                {e.stale ? <Badge variant="outline" className="pastille">modifié depuis l'index</Badge> : e.indexed === false ? <Badge variant="outline" className="pastille">non indexé</Badge> : null}
              </li>
            ))}
          </ul>
        </>
      ) : error ? null : (
        <p className="note text-muted-foreground">Chargement…</p>
      )}
    </>
  );
}
