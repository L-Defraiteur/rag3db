import { useEffect, useRef, useState, type ReactNode } from "react";
import bounds from "../../../../../templates/teammate/images.json";

// **The one editor of a message** (30 November 2026, Lucie: « coller une image dans le fil de commentaires d'un ticket,
// et directement dans sa création ou l'édition de son contenu »): a text, and images pasted (Ctrl-V) or dropped onto it,
// shown as thumbnails with their name — removed by ×, enlarged by a click. Several per message. The bounds are the
// teammate's table, `templates/teammate/images.json`: an image past them is refused, with the reason. Shared by the
// thread's box, the new ticket's dialog and a ticket's comment box. Colours from the theme's tokens only.
export type Attached = { name: string; type: string; bytes: number; width: number; height: number; url: string };

const B = bounds as { max_bytes: number; max_pixels: number; types: string[] };
const mib = (n: number) => `${(n / 1048576).toFixed(1).replace(".", ",")} Mio`;

/// The image's size in pixels, read from the file.
function measure(url: string): Promise<{ width: number; height: number }> {
  return new Promise((ok, ko) => {
    const i = new Image();
    i.onload = () => ok({ width: i.naturalWidth, height: i.naturalHeight });
    i.onerror = () => ko(new Error("illisible"));
    i.src = url;
  });
}

export function Composer({ text, onText, images, onImages, placeholder, rows = 3, big, footer }: {
  text: string; onText: (t: string) => void; images: Attached[]; onImages: (i: Attached[]) => void;
  placeholder?: string; rows?: number; big?: boolean; footer?: ReactNode;
}) {
  const [refused, setRefused] = useState<string[]>([]);
  const [over, setOver] = useState(false);
  const [seen, setSeen] = useState<Attached | null>(null);
  const latest = useRef(images);
  latest.current = images;

  const take = async (files: File[]) => {
    const added: Attached[] = [];
    const why: string[] = [];
    for (const f of files) {
      const name = f.name || `image-${latest.current.length + added.length + 1}.${(f.type.split("/")[1] || "png").replace("jpeg", "jpg")}`;
      if (!B.types.includes(f.type)) { why.push(`${name} : le format ${f.type || "inconnu"} n'est pas pris (${B.types.map((t) => t.split("/")[1]).join(", ")})`); continue; }
      if (f.size > B.max_bytes) { why.push(`${name} : ${mib(f.size)}, au-delà de ${mib(B.max_bytes)}`); continue; }
      const url = URL.createObjectURL(f);
      try {
        const { width, height } = await measure(url);
        if (width * height > B.max_pixels) { URL.revokeObjectURL(url); why.push(`${name} : ${width} × ${height} pixels, au-delà de ${(B.max_pixels / 1e6).toFixed(1).replace(".", ",")} millions`); continue; }
        added.push({ name, type: f.type, bytes: f.size, width, height, url });
      } catch {
        URL.revokeObjectURL(url);
        why.push(`${name} : l'image ne se lit pas`);
      }
    }
    setRefused(why);
    if (added.length) onImages([...latest.current, ...added]);
  };
  const remove = (i: number) => {
    URL.revokeObjectURL(images[i].url);
    onImages(images.filter((_, k) => k !== i));
  };
  useEffect(() => () => latest.current.forEach((i) => URL.revokeObjectURL(i.url)), []);

  return (
    <div data-component="Composer"
      onDragOver={(e) => { if ([...e.dataTransfer.items].some((i) => i.kind === "file")) { e.preventDefault(); setOver(true); } }}
      onDragLeave={() => setOver(false)}
      onDrop={(e) => { const files = [...e.dataTransfer.files]; if (files.length) { e.preventDefault(); setOver(false); void take(files); } }}
      className={`min-w-0 rounded-[10px] border bg-[var(--hive-page)] ${over ? "border-[var(--hive-action)]" : "border-[var(--hive-border)]"}`}>
      <textarea value={text} onChange={(e) => onText(e.target.value)} rows={rows} placeholder={placeholder}
        onPaste={(e) => { const files = [...e.clipboardData.files].filter((f) => f.type.startsWith("image/")); if (files.length) { e.preventDefault(); void take(files); } }}
        className={`block w-full resize-y bg-transparent px-3.5 py-3 placeholder:text-[var(--hive-text-2)] focus:outline-none ${big ? "text-[15px]" : "text-sm"}`} />
      {images.length ? (
        <ul className="flex flex-wrap gap-2 px-3.5 pb-3" data-attached>
          {images.map((im, i) => (
            <li key={im.url} className="group relative w-24 min-w-0">
              <button type="button" onClick={() => setSeen(im)} title={`${im.name} · ${im.width} × ${im.height} · ${mib(im.bytes)}`} className="block h-16 w-24 overflow-hidden rounded-[7px] border border-[var(--hive-border)]">
                <img src={im.url} alt={im.name} className="h-full w-full object-cover" />
              </button>
              <button type="button" onClick={() => remove(i)} aria-label={`retirer ${im.name}`} data-remove-image
                className="absolute right-1 top-1 rounded-full bg-[var(--hive-page)] px-1.5 text-xs leading-5 text-[var(--hive-text)] opacity-90 hover:opacity-100">×</button>
              <div className="truncate pt-0.5 font-[family-name:var(--hive-font-mono)] text-[10.5px] text-[var(--hive-text-2)]">{im.name}</div>
            </li>
          ))}
        </ul>
      ) : null}
      {refused.length ? (
        <ul className="space-y-0.5 px-3.5 pb-2 text-xs text-[var(--hive-wait)]" role="alert" data-refused-images>
          {refused.map((r) => <li key={r}>refusée : {r}</li>)}
        </ul>
      ) : null}
      <div className="flex flex-wrap items-center gap-2 border-t border-[var(--hive-border)] px-3.5 py-2 text-xs text-[var(--hive-text-2)]">
        <span>colle ou glisse une image ici · {B.types.map((t) => t.split("/")[1]).join(", ")} · {mib(B.max_bytes)} au plus</span>
        <span className="ml-auto flex items-center gap-2">{footer}</span>
      </div>
      {seen ? (
        <button type="button" onClick={() => setSeen(null)} aria-label="fermer l'aperçu" data-image-preview
          className="fixed inset-0 z-[60] flex cursor-zoom-out flex-col items-center justify-center gap-2 bg-[var(--hive-page)]/85 p-8 backdrop-blur-[2px]">
          <img src={seen.url} alt={seen.name} className="max-h-[85vh] max-w-[90vw] rounded-[8px] border border-[var(--hive-border)]" />
          <span className="font-[family-name:var(--hive-font-mono)] text-xs text-[var(--hive-text-2)]">{seen.name} · {seen.width} × {seen.height} · {mib(seen.bytes)}</span>
        </button>
      ) : null}
    </div>
  );
}
