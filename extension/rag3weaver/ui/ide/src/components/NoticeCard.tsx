import { BellRing, ExternalLink } from "lucide-react";

// **The teammate's notice, as a card** (29 November 2026, tty's ticket): the line `{from, kind: notice, text, link}` a
// teammate (or the host) writes during a turn to tell the user an action is done — a server started and its address.
// Apart from the answer, as the thread of the mock-ups sets what leaves the conversation (`Fil.dc.html`): a framed
// card, the green of a done action, its text, and its link as a button when it is an address. Markers of a witness:
// `.notice-card[data-from]`.

export type Notice = { from?: string; text?: string; link?: string | null; at?: number | string };

const isAddress = (l: string) => /^https?:\/\//.test(l);

export function NoticeCard({ notice }: { notice: Notice }) {
  const link = typeof notice.link === "string" ? notice.link.trim() : "";
  const at = notice.at ? new Date(Number(notice.at)) : null;
  return (
    <div className="notice-card my-2 flex flex-col gap-1.5 rounded-lg border border-emerald-500/50 bg-emerald-500/10 px-3 py-2 text-sm" data-from={notice.from ?? ""} role="status">
      <div className="flex items-center gap-2 text-xs text-muted-foreground">
        <BellRing className="size-3.5 text-emerald-500" aria-hidden="true" />
        <span>{notice.from === "host" ? "L'hôte te prévient" : "L'agent te prévient"}</span>
        {at && !Number.isNaN(at.getTime()) ? <span>· {at.toLocaleTimeString()}</span> : null}
      </div>
      <p className="m-0 break-words">{notice.text}</p>
      {link ? (
        isAddress(link) ? (
          <a href={link} target="_blank" rel="noopener noreferrer" className="inline-flex w-fit items-center gap-1.5 rounded-md border border-emerald-500/50 px-2 py-0.5 text-xs font-medium hover:bg-emerald-500/15">
            <ExternalLink className="size-3.5" aria-hidden="true" /> {link}
          </a>
        ) : (
          <code className="w-fit rounded bg-muted px-1.5 py-0.5 text-xs">{link}</code>
        )
      ) : null}
    </div>
  );
}
