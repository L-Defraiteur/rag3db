import { useEffect, useState } from "react";
import { onFlux, requestIndexTerminalHistory } from "@/lib/host";

// **L'avancement des index, par le flux** (Lucie, 8 novembre 2026 à 16 h 30 et 16 h 31 :
// une barre qui avance, son pourcentage ; « par SSE, pas par polling ») : le dernier
// `IndexProgress` de chaque dépôt (par son manifeste, la clé du flux), oublié à son
// `RepoIndexed`. L'hôte ne publie qu'un avancement qui bouge : rien depuis
// `FIGE_MS` se dit « figé depuis N min ». Le flux coupé se dit aussi. Aucun composant ne
// relit l'hôte : une horloge locale fait seulement vieillir « figé depuis ».
export type Avancement = { phase: string; fait: number; total: number; pourcent: number; debit: number | null; unite: string; recu: number };

const parManifeste = new Map<string, Avancement>();
// Legacy callers follow a manifest; execution cards must never borrow another run's state.
const cle = (manifest: string, execution?: string | null) => execution ? JSON.stringify([manifest, execution]) : manifest;
/// La fin du dernier index de chaque dépôt, dite en mots (`RepoIndexed`).
export type FinDIndex = { ok: boolean; texte: string; historique?: boolean };
const finis = new Map<string, FinDIndex>();
function terminalText(e: Record<string, unknown>, historique = false): FinDIndex {
  const counts = [typeof e.fichiers === "number" ? `${e.fichiers} fichiers` : null, typeof e.symboles === "number" ? `${e.symboles} symboles` : null].filter(Boolean).join(", ");
  return { ok: e.ok === true, historique,
    texte: e.ok === true ? `terminé${counts ? " : " + counts : ""}${e.reste ? ` — vecteurs en dette : ${e.reste}` : ""}` : `en échec : ${String(e.erreur ?? "raison inconnue")}` };
}

const abonnes = new Set<() => void>();
let fluxOuvert = true;
let historique: "pending" | "complete" | "gap" | "unavailable" | "epoch" = "pending";
const prevenir = () => abonnes.forEach((f) => f());

onFlux((d) => {
  const e = d.evenement ?? {};
  if (d.sujet === "index-history" && e.kind === "IndexTerminalHistory") {
    const snapshot = e.snapshot as { state: typeof historique; frames: {data:string;id:string}[] };
    historique = snapshot.state;
    if (historique === "epoch") { finis.clear(); parManifeste.clear(); }
    for (const frame of snapshot.frames ?? []) {
      try {
        const event = JSON.parse(frame.data), terminal = event.evenement;
        if (event.sujet !== "repos" || typeof event.backend !== "string" || terminal?.kind !== "RepoIndexed" || typeof terminal.execution_id !== "string" || !terminal.execution_id) continue;
        const key = cle(event.backend, terminal.execution_id);
        if (!finis.has(key)) {
          finis.set(key, terminalText(terminal, true));
          parManifeste.delete(key);
        }
      } catch { /* no matching valid terminal, no conclusion */ }
    }
    prevenir();
  } else if (d.sujet === "flux") {
    fluxOuvert = e.kind === "ouvert";
    prevenir();
  } else if (e.kind === "IndexProgress") {
    const keys = [d.backend, ...(typeof e.execution_id === "string" && e.execution_id ? [cle(d.backend, e.execution_id)] : [])];
    for (const key of keys) {
    if (key !== d.backend && finis.has(key)) continue; // a terminal is final for this execution
    finis.delete(key);
    parManifeste.set(key, {
      phase: String(e.phase ?? ""),
      fait: Number(e.fait ?? 0),
      total: Number(e.total ?? 0),
      pourcent: Number(e.pourcent ?? 0),
      debit: typeof e.debit === "number" ? e.debit : null,
      unite: String(e.unite ?? ""),
      recu: Date.now(),
    });
    }
    prevenir();
  } else if (e.kind === "RepoIndexed") {
    const keys = [d.backend, ...(typeof e.execution_id === "string" && e.execution_id ? [cle(d.backend, e.execution_id)] : [])];
    for (const key of keys) {
    parManifeste.delete(key);
    finis.set(key, terminalText(e));
    }
    prevenir();
  }
});

/// Le seuil du « figé » : deux minutes sans avancement ; un témoin le raccourcit.
const figeMs = () => (window as unknown as { __ideFigeMs?: number }).__ideFigeMs ?? 120_000;

/// L'avancement d'un dépôt (par son manifeste), s'il en court un, et l'état du flux.
export function useAvancement(manifeste?: string, execution?: string | null): { a: Avancement | null; fige: number | null; fluxOuvert: boolean } {
  const [, rendre] = useState(0);
  useEffect(() => {
    const f = () => rendre((n) => n + 1);
    abonnes.add(f);
    const horloge = window.setInterval(f, Math.min(15_000, Math.max(250, figeMs() / 4)));
    return () => {
      abonnes.delete(f);
      window.clearInterval(horloge);
    };
  }, []);
  const a = manifeste && execution !== null ? (parManifeste.get(cle(manifeste, execution)) ?? null) : null;
  const depuis = a ? Date.now() - a.recu : 0;
  return { a, fige: a && depuis >= figeMs() ? Math.floor(depuis / 60_000) : null, fluxOuvert };
}

/// La fin du dernier index d'un dépôt, s'il en a fini un depuis l'ouverture de la page.
export function useFinDIndex(manifeste?: string, execution?: string | null): FinDIndex | null {
  const [, rendre] = useState(0);
  useEffect(() => {
    const f = () => rendre((n) => n + 1);
    abonnes.add(f);
    if (manifeste && execution) requestIndexTerminalHistory();
    return () => {
      abonnes.delete(f);
    };
  }, [manifeste, execution]);
  return manifeste && execution !== null ? (finis.get(cle(manifeste, execution)) ?? null) : null;
}

export function useIndexHistoryStatus() {
  const [, render] = useState(0);
  useEffect(() => { const f = () => render((n) => n + 1); abonnes.add(f); return () => { abonnes.delete(f); }; }, []);
  return historique;
}

/// L'avancement en mots : « vecteurs 60 % (600/1000 morceaux) · 410 morceaux/s ».
export function avancementText(a: Avancement, fige: number | null, ouvert: boolean): string {
  const debit = a.debit != null && fige == null ? ` · ${a.debit} ${a.unite}/s` : "";
  const f = fige != null ? ` · figé depuis ${fige} min` : "";
  const coupe = ouvert ? "" : " · flux coupé";
  return `${a.phase} ${a.pourcent} % (${a.fait}/${a.total} ${a.unite})${debit}${f}${coupe}`;
}
