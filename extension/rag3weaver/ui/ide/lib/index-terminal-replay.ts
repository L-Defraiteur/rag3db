// A single bounded HTTP history window beside the existing shared live subscription.
// This is ephemeral observation, not durable state or an authority for another execution.
export type TerminalFrame = { data: string; id: string };
export type TerminalSnapshot = { state: "pending" | "complete" | "gap" | "unavailable" | "epoch"; frames: TerminalFrame[] };
export class IndexTerminalReplay {
  private frames = new Map<string, TerminalFrame>();
  private state: TerminalSnapshot["state"] = "pending";
  private epoch: string | null = null;
  private liveBeats = 0;
  private replayBeats = 0;
  private requested = false;
  private attempted = false;
  private gap = false;
  private replay: EventSource | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  constructor(private changed: (snapshot: TerminalSnapshot) => void) {}
  snapshot(): TerminalSnapshot { return { state: this.state, frames: [...this.frames.values()] }; }
  request(): TerminalSnapshot {
    this.requested = true;
    this.start();
    return this.snapshot();
  }
  host(raw: string) {
    let epoch: string;
    try { epoch = String(JSON.parse(raw).epoch ?? ""); } catch { return; }
    if (!epoch) return;
    if (this.epoch !== null && this.epoch !== epoch) {
      this.stop(); this.frames.clear(); this.state = "epoch";
      this.liveBeats = 0; this.epoch = epoch; this.publish();
      // Do not turn a renewed host into an implicit retry or an old verdict.
      this.attempted = true;
      return;
    }
    this.epoch = epoch;
    this.liveBeats++;
    this.start(); this.finishIfOverlapped();
  }
  live(data: string, id: string) {
    try { if (JSON.parse(data).evenement?.kind === "EventsMissed") this.missed(); } catch { /* unreadable */ }
    this.remember(data, id);
  }
  missed() { this.gap = true; if (this.state !== "epoch") this.state = "gap"; this.publish(); }
  private remember(data: string, id: string): boolean {
    if (!this.epoch || data.length > 65536) return false;
    try {
      const d = JSON.parse(data), e = d.evenement;
      if (d.sujet !== "repos" || typeof d.backend !== "string" || e?.kind !== "RepoIndexed" || typeof e.execution_id !== "string" || !e.execution_id) return false;
      const key = JSON.stringify([d.backend, e.execution_id]);
      if (this.frames.has(key)) return false; // exact replay/live duplicate, never another run's last verdict
      if (this.frames.size >= 2048) this.frames.delete(this.frames.keys().next().value as string);
      this.frames.set(key, { data, id });
      return true;
    } catch { return false; }
  }
  private start() {
    if (!this.requested || this.attempted || !this.epoch) return;
    this.attempted = true;
    const epoch = this.epoch;
    const s = new EventSource("/ide/flux?sujets=repos&depuis=0");
    this.replay = s;
    this.timer = setTimeout(() => { if (this.replay === s) { this.stop(); this.state = "unavailable"; this.publish(); } }, 35000);
    s.addEventListener("host", (event) => {
      if (this.replay !== s) return;
      let observed = "";
      try { observed = String(JSON.parse((event as MessageEvent).data).epoch ?? ""); } catch { /* unknown */ }
      if (observed !== epoch || this.epoch !== epoch) {
        this.stop(); this.frames.clear(); this.state = "epoch"; this.publish(); return;
      }
      this.replayBeats++;
      this.finishIfOverlapped();
    });
    s.addEventListener("lacune", () => { if (this.replay === s) { this.gap = true; this.state = "gap"; this.publish(); } });
    s.onmessage = (event) => {
      if (this.replay === s && this.epoch === epoch && this.remember(event.data, event.lastEventId)) this.publish();
    };
    s.onerror = () => { if (this.replay === s) { this.stop(); this.state = "unavailable"; this.publish(); } };
  }
  private finishIfOverlapped() {
    // The initial host frame precedes history; the next heartbeat is queued after
    // registration/replay under the host's subscriber lock. Both streams must be
    // registered before closing history, so live covers the handover without a gap.
    if (this.replay && this.liveBeats >= 2 && this.replayBeats >= 2) {
      this.stop(); this.state = this.gap ? "gap" : "complete"; this.publish();
    }
  }
  private publish() { this.changed(this.snapshot()); }
  private stop() { this.replay?.close(); this.replay = null; if (this.timer) clearTimeout(this.timer); this.timer = null; }
  close() { this.stop(); }
}
