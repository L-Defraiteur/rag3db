import { forwardRef, useEffect, useImperativeHandle, useRef, useState, type ReactNode } from "react";
import { EditorContent, useEditor, type Editor } from "@tiptap/react";
import { Extension } from "@tiptap/core";
import StarterKit from "@tiptap/starter-kit";
import TaskList from "@tiptap/extension-task-list";
import TaskItem from "@tiptap/extension-task-item";
import Placeholder from "@tiptap/extension-placeholder";
import Mention from "@tiptap/extension-mention";
import { Markdown } from "@tiptap/markdown";
import { Bold, Code, Heading2, Italic, List, ListChecks, ListOrdered, Paperclip, SquareCode } from "lucide-react";
import bounds from "../../../../../templates/teammate/images.json";
import specimens from "@/lib/specimens.json";

// **The one editor of a message** (30 November 2026, Lucie: Tiptap, the MIT core only): a rich editor whose content is
// markdown (`@tiptap/markdown`), so that a ticket stays a clean `.md` in git. Two modes of one component:
// - **chat** (a thread): no toolbar, markdown typed formats itself (`**gras**`, ``` for code, `- ` for a list), Enter
//   sends, Shift+Enter goes to the line;
// - **full** (a ticket's content): the toolbar.
// Both take images and files pasted (Ctrl-V), dropped, or joined by the paperclip, as thumbnails with their name — ×
// removes, a click enlarges — within the teammate's bounds (`templates/teammate/images.json`), and `@` mentions of an
// agent, a team or a member (specimens), kept in the markdown as `[@name](mention:<id>)`, readable and stable. Colours
// from the theme's tokens only.
export type Attached = { name: string; type: string; bytes: number; width: number; height: number; url: string };
type Mentionable = { id: string; label: string; kind: string; about: string };

const B = bounds as { max_bytes: number; max_pixels: number; types: string[] };
const PEOPLE = (specimens as unknown as { mentions: Mentionable[] }).mentions;
const mib = (n: number) => `${(n / 1048576).toFixed(1).replace(".", ",")} Mio`;

function measure(url: string): Promise<{ width: number; height: number }> {
  return new Promise((ok, ko) => {
    const i = new Image();
    i.onload = () => ok({ width: i.naturalWidth, height: i.naturalHeight });
    i.onerror = () => ko(new Error("illisible"));
    i.src = url;
  });
}

/// A mention kept as `[@name](mention:<id>)` in the markdown: readable in git, resolved by an agent without guessing.
const MentionMd = Mention.extend({
  renderMarkdown: (node: { attrs?: { id?: string; label?: string } }) => `[@${node.attrs?.label ?? node.attrs?.id}](mention:${node.attrs?.id})`,
});

/// The list a typed `@` opens, drawn by React; the editor's suggestion drives it.
type Suggest = { items: Mentionable[]; index: number; rect: DOMRect | null; pick: (m: Mentionable) => void } | null;
const SuggestList = forwardRef<{ key: (e: KeyboardEvent) => boolean }, { s: NonNullable<Suggest>; setIndex: (i: number) => void }>(({ s, setIndex }, ref) => {
  useImperativeHandle(ref, () => ({
    key: (e) => {
      if (e.key === "ArrowDown") { setIndex((s.index + 1) % Math.max(1, s.items.length)); return true; }
      if (e.key === "ArrowUp") { setIndex((s.index - 1 + s.items.length) % Math.max(1, s.items.length)); return true; }
      if (e.key === "Enter" || e.key === "Tab") { const m = s.items[s.index]; if (m) s.pick(m); return true; }
      return false;
    },
  }));
  if (!s.rect) return null;
  return (
    <ul role="listbox" data-mention-list className="fixed z-[70] w-72 overflow-hidden rounded-[10px] border border-[var(--hive-border)] bg-[var(--hive-panel)] py-1 text-sm shadow-2xl"
      style={{ left: s.rect.left, top: s.rect.bottom + 6 }}>
      {s.items.length ? s.items.map((m, i) => (
        <li key={m.id}>
          <button type="button" onMouseDown={(e) => { e.preventDefault(); s.pick(m); }}
            className={`flex w-full min-w-0 items-baseline gap-2 px-3 py-1.5 text-left ${i === s.index ? "bg-[var(--hive-card-open)]" : ""}`}>
            <span className="font-semibold">@{m.label}</span>
            <span className="text-xs text-[var(--hive-text-2)]">{m.kind}</span>
            <span className="ml-auto min-w-0 truncate text-xs text-[var(--hive-text-2)]">{m.about}</span>
          </button>
        </li>
      )) : <li className="px-3 py-1.5 text-xs text-[var(--hive-text-2)]">personne de ce nom</li>}
    </ul>
  );
});

export function Composer({ text, onText, images, onImages, placeholder, rows = 3, big, footer, mode = "chat", onSend }: {
  text: string; onText: (t: string) => void; images: Attached[]; onImages: (i: Attached[]) => void;
  placeholder?: string; rows?: number; big?: boolean; footer?: ReactNode; mode?: "chat" | "full"; onSend?: () => void;
}) {
  const [refused, setRefused] = useState<string[]>([]);
  const [over, setOver] = useState(false);
  const [seen, setSeen] = useState<Attached | null>(null);
  const [suggest, setSuggest] = useState<Suggest>(null);
  // **The place of the « @ » says the intent** (Lucie, 30 November 2026): leading the message, it contacts that agent or
  // person — the message goes to them, their answer comes back; anywhere else, it is a mere reference.
  const [contact, setContact] = useState<string | null>(null);
  const list = useRef<{ key: (e: KeyboardEvent) => boolean }>(null);
  const latest = useRef(images);
  latest.current = images;
  const send = useRef(onSend);
  send.current = onSend;
  const file = useRef<HTMLInputElement>(null);

  const take = async (files: File[]) => {
    const added: Attached[] = [];
    const why: string[] = [];
    for (const f of files) {
      const name = f.name || `image-${latest.current.length + added.length + 1}.${(f.type.split("/")[1] || "png").replace("jpeg", "jpg")}`;
      if (f.size > B.max_bytes) { why.push(`${name} : ${mib(f.size)}, au-delà de ${mib(B.max_bytes)}`); continue; }
      if (!f.type.startsWith("image/")) { added.push({ name, type: f.type || "fichier", bytes: f.size, width: 0, height: 0, url: URL.createObjectURL(f) }); continue; }
      if (!B.types.includes(f.type)) { why.push(`${name} : le format ${f.type} n'est pas pris (${B.types.map((t) => t.split("/")[1]).join(", ")})`); continue; }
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

  // Chat: Enter sends (outside a list or a code block), Shift+Enter goes to the line.
  const ChatKeys = Extension.create({
    name: "chatKeys",
    addKeyboardShortcuts() {
      return {
        Enter: ({ editor }) => {
          if (mode !== "chat" || editor.isActive("codeBlock") || editor.isActive("bulletList") || editor.isActive("orderedList") || editor.isActive("taskList")) return false;
          send.current?.();
          return true;
        },
        "Shift-Enter": ({ editor }) => editor.commands.setHardBreak(),
      };
    },
  });

  const editor = useEditor({
    extensions: [
      StarterKit,
      TaskList,
      TaskItem.configure({ nested: true }),
      Placeholder.configure({ placeholder: placeholder ?? "" }),
      Markdown,
      ChatKeys,
      MentionMd.configure({
        HTMLAttributes: { class: "hive-mention" },
        suggestion: {
          items: ({ query }: { query: string }) => PEOPLE.filter((p) => p.label.toLowerCase().startsWith(query.toLowerCase())).slice(0, 8),
          render: () => ({
            onStart: (p: { items: Mentionable[]; command: (a: { id: string; label: string }) => void; clientRect?: (() => DOMRect | null) | null }) =>
              setSuggest({ items: p.items, index: 0, rect: p.clientRect?.() ?? null, pick: (m) => p.command({ id: m.id, label: m.label }) }),
            onUpdate: (p: { items: Mentionable[]; command: (a: { id: string; label: string }) => void; clientRect?: (() => DOMRect | null) | null }) =>
              setSuggest({ items: p.items, index: 0, rect: p.clientRect?.() ?? null, pick: (m) => p.command({ id: m.id, label: m.label }) }),
            onKeyDown: (p: { event: KeyboardEvent }) => (p.event.key === "Escape" ? (setSuggest(null), true) : list.current?.key(p.event) ?? false),
            onExit: () => setSuggest(null),
          }),
        },
      }),
    ],
    content: text,
    contentType: "markdown",
    editorProps: {
      attributes: { class: `hive-editor px-3.5 py-3 focus:outline-none ${big ? "text-[15px]" : "text-sm"}`, style: `min-height: ${rows * 1.6}rem`, "data-editor": mode },
      handlePaste: (_view, e) => { const files = [...(e.clipboardData?.files ?? [])]; if (!files.length) return false; void take(files); return true; },
      handleDrop: (_view, e) => { const files = [...((e as DragEvent).dataTransfer?.files ?? [])]; if (!files.length) return false; void take(files); setOver(false); return true; },
    },
    onUpdate: ({ editor }) => {
      onText((editor as Editor & { getMarkdown: () => string }).getMarkdown());
      const first = editor.getJSON().content?.[0]?.content?.[0] as { type?: string; attrs?: { label?: string; id?: string } } | undefined;
      setContact(first?.type === "mention" ? String(first.attrs?.label ?? first.attrs?.id ?? "") : null);
    },
  });

  // A text set back to empty by the page (a message sent) empties the editor; typing never comes back here.
  useEffect(() => {
    if (editor && text === "" && !editor.isEmpty) editor.commands.clearContent();
  }, [editor, text]);

  const remove = (i: number) => {
    URL.revokeObjectURL(images[i].url);
    onImages(images.filter((_, k) => k !== i));
  };
  useEffect(() => () => latest.current.forEach((i) => URL.revokeObjectURL(i.url)), []);

  const tool = (label: string, on: boolean, act: () => void, icon: ReactNode) => (
    <button type="button" title={label} aria-label={label} aria-pressed={on} onMouseDown={(e) => { e.preventDefault(); act(); }}
      className={`rounded-[6px] p-1.5 ${on ? "bg-[var(--hive-card)] text-[var(--hive-text)]" : "text-[var(--hive-text-2)] hover:text-[var(--hive-text)]"}`}>{icon}</button>
  );
  const e = editor;
  return (
    <div data-component="Composer" data-mode={mode}
      onDragOver={(ev) => { if ([...ev.dataTransfer.items].some((i) => i.kind === "file")) { ev.preventDefault(); setOver(true); } }}
      onDragLeave={() => setOver(false)}
      className={`min-w-0 rounded-[10px] border bg-[var(--hive-page)] ${over ? "border-[var(--hive-action)]" : "border-[var(--hive-border)]"}`}>
      {mode === "full" && e ? (
        <div className="flex flex-wrap items-center gap-0.5 border-b border-[var(--hive-border)] px-2 py-1" data-toolbar>
          {tool("gras", e.isActive("bold"), () => e.chain().focus().toggleBold().run(), <Bold className="size-4" />)}
          {tool("italique", e.isActive("italic"), () => e.chain().focus().toggleItalic().run(), <Italic className="size-4" />)}
          {tool("code", e.isActive("code"), () => e.chain().focus().toggleCode().run(), <Code className="size-4" />)}
          {tool("titre", e.isActive("heading", { level: 2 }), () => e.chain().focus().toggleHeading({ level: 2 }).run(), <Heading2 className="size-4" />)}
          {tool("liste", e.isActive("bulletList"), () => e.chain().focus().toggleBulletList().run(), <List className="size-4" />)}
          {tool("liste numérotée", e.isActive("orderedList"), () => e.chain().focus().toggleOrderedList().run(), <ListOrdered className="size-4" />)}
          {tool("liste de tâches", e.isActive("taskList"), () => e.chain().focus().toggleTaskList().run(), <ListChecks className="size-4" />)}
          {tool("bloc de code", e.isActive("codeBlock"), () => e.chain().focus().toggleCodeBlock().run(), <SquareCode className="size-4" />)}
        </div>
      ) : null}
      {contact ? (
        <div data-contact-chip className="flex flex-wrap items-center gap-2 border-b border-[var(--hive-border)] px-3.5 py-1.5 text-xs">
          <span className="rounded-full bg-[var(--hive-action)] px-2 py-0.5 font-semibold text-[var(--hive-page)]">contacter @{contact}</span>
          <span className="text-[var(--hive-text-2)]">le message lui part ; sa réponse te reviendra, ici et dans « Pour toi »</span>
        </div>
      ) : null}
      <EditorContent editor={editor} />
      {suggest ? <SuggestList ref={list} s={suggest} setIndex={(i) => setSuggest({ ...suggest, index: i })} /> : null}
      {images.length ? (
        <ul className="flex flex-wrap gap-2 px-3.5 pb-3" data-attached>
          {images.map((im, i) => (
            <li key={im.url} className="group relative w-24 min-w-0">
              <button type="button" onClick={() => im.width && setSeen(im)} title={`${im.name}${im.width ? ` · ${im.width} × ${im.height}` : ""} · ${mib(im.bytes)}`} className="flex h-16 w-24 items-center justify-center overflow-hidden rounded-[7px] border border-[var(--hive-border)]">
                {im.width ? <img src={im.url} alt={im.name} className="h-full w-full object-cover" /> : <span className="px-1 text-center font-[family-name:var(--hive-font-mono)] text-[10px] text-[var(--hive-text-2)]">{im.name.split(".").pop()}</span>}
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
      <div className="flex flex-wrap items-center gap-2 border-t border-[var(--hive-border)] px-2.5 py-1.5 text-xs text-[var(--hive-text-2)]">
        <button type="button" data-attach title="joindre une image ou un fichier" aria-label="joindre" onClick={() => file.current?.click()} className="rounded-[6px] p-1.5 hover:bg-[var(--hive-card)] hover:text-[var(--hive-text)]"><Paperclip className="size-4" /></button>
        <input ref={file} type="file" multiple hidden onChange={(ev) => { void take([...(ev.target.files ?? [])]); ev.target.value = ""; }} />
        <span className="min-w-0">{mode === "chat" ? "Entrée envoie, Maj+Entrée va à la ligne · " : ""}@ pour mentionner · colle ou glisse une image ({mib(B.max_bytes)} au plus)</span>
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
