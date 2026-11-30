import { useState } from "react";
import { AppShell, Badge, Board, BoardColumn, Card, EmptyState, FilterChips, PageGrid, Panel, SectionHeader, Soon, Specimen, StepStrip, ThreadMessage } from "@/components/hive";
import { MagnetScroll } from "@/components/hive/MagnetScroll";

/// The magnet scroll, with a button that adds a message: scroll up, add one, the pill appears.
function MagnetDemo() {
  const [lines, setLines] = useState(5);
  return (
    <div className="space-y-2" data-magnet-demo>
      <MagnetScroll tick={lines} className="h-48 rounded-[8px] border border-[var(--hive-border)] p-2">
        <div className="space-y-1">
          {Array.from({ length: lines }, (_, i) => <ThreadMessage key={i} time={`08:${String(i % 60).padStart(2, "0")}`}>Message n° {i + 1} du fil.</ThreadMessage>)}
        </div>
      </MagnetScroll>
      <button type="button" data-magnet-add onClick={() => setLines((n) => n + 1)} className="rounded-[7px] border border-[var(--hive-border)] px-2.5 py-1 text-xs">Ajouter un message</button>
    </div>
  );
}

// **The reference of the hive's components** (`/ide/composants`, 29 November 2026): every shared component, in every
// variant, as the pages assemble them. It is the living reference a page is written against, and its witness checks it
// at 1280 and 2560 px. The texts are examples of the reference page itself, not the content of a page.
export function Components() {
  const [chips, setChips] = useState<Record<string, boolean>>({ moteur: true, produit: false });
  return (
    <div className="space-y-6">
      <h1 className="font-[family-name:var(--hive-font-title)] text-3xl font-bold">Les composants de la ruche</h1>
      <Section name="AppShell">
        <div className="overflow-hidden rounded-[var(--hive-radius)] border border-[var(--hive-border)]">
          <AppShell tabs={[{ id: "ruche", label: "Ruche", href: "#" }, { id: "workflows", label: "Workflows", href: "#" }, { id: "memoire", label: "Mémoire", soon: true }, { id: "parametres", label: "Paramètres", href: "#" }]} active="ruche" right={<span className="text-xs text-[var(--hive-text-2)]">la droite de l'en-tête</span>} />
        </div>
      </Section>
      <Section name="PageGrid">
        <div className="rounded-[var(--hive-radius)] border border-dashed border-[var(--hive-border)] p-3">
          <PageGrid left={<Zone>gauche · 280 px</Zone>} centre={<Zone>centre · 1fr</Zone>} right={<Zone>droite · 320 px</Zone>} />
        </div>
      </Section>
      <Section name="Panel">
        <div className="grid gap-3 [grid-template-columns:repeat(auto-fit,minmax(16rem,1fr))]">
          <Panel title="Un panneau" aside="une étiquette">Son contenu.</Panel>
          <Panel title="Attend ton oui · 2" tone="wait">Le panneau de ce qui attend.</Panel>
          <Panel title="Les règles" tone="action">Le panneau d'une action.</Panel>
        </div>
      </Section>
      <Section name="SectionHeader">
        <SectionHeader right={<a href="#" className="text-xs">un lien</a>}>Projets</SectionHeader>
      </Section>
      <Section name="Card">
        <div className="grid gap-3 [grid-template-columns:repeat(auto-fit,minmax(16rem,1fr))]">
          <Card>Une carte.</Card>
          <Card open>Une carte ouverte.</Card>
          <Card compact>Une carte compacte.</Card>
        </div>
      </Section>
      <Section name="Badge">
        <div className="flex flex-wrap gap-2">
          <Badge state="en-cours">en cours</Badge>
          <Badge state="attend">t'attend</Badge>
          <Badge state="propose">propose</Badge>
          <Badge state="pret">prêt</Badge>
          <Badge state="a-prendre">à prendre</Badge>
          <Badge state="urgent">urgent</Badge>
        </div>
      </Section>
      <Section name="Soon">
        <Soon id="exemple" label="Une fonction à venir" what="Ce qu'elle fera." />
      </Section>
      <Section name="Specimen">
        <Specimen id="exemple"><Card>Un contenu d'exemple, faute de vraies données.</Card></Specimen>
      </Section>
      <Section name="FilterChips">
        <FilterChips chips={Object.entries(chips).map(([id, on]) => ({ id, label: id, on }))} onToggle={(id) => setChips({ ...chips, [id]: !chips[id] })} />
      </Section>
      <Section name="StepStrip">
        <StepStrip steps={[{ label: "lire", state: "done" }, { label: "décider", state: "done" }, { label: "écrire", state: "current" }, { label: "relire", state: "todo" }]} />
      </Section>
      <Section name="ThreadMessage">
        <div className="space-y-1">
          <ThreadMessage time="08:41">Une ligne du fil, avec son heure.</ThreadMessage>
          <ThreadMessage time="08:40">Une autre, plus ancienne.</ThreadMessage>
        </div>
      </Section>
      <Section name="MagnetScroll">
        <MagnetDemo />
      </Section>
      <Section name="EmptyState">
        <EmptyState />
      </Section>
      <Section name="Board">
        <Board columns={4}>
          <BoardColumn id="a" title="À faire" count={1}><Card compact>Une carte.</Card></BoardColumn>
          <BoardColumn id="b" title="En cours" count={0}><EmptyState /></BoardColumn>
          <BoardColumn id="c" title="À relire" count={0}><EmptyState /></BoardColumn>
          <BoardColumn id="d" title="Prêt à merger" count={0}><Soon label="bientôt" what="Ce que la colonne attend." /></BoardColumn>
        </Board>
      </Section>
      <Section name="BoardColumn">
        <div className="max-w-xs"><BoardColumn id="seule" title="Une colonne" count={0}><EmptyState /></BoardColumn></div>
      </Section>
    </div>
  );
}

function Section({ name, children }: { name: string; children: React.ReactNode }) {
  return (
    <section className="min-w-0 space-y-2" data-reference={name}>
      <SectionHeader>{name}</SectionHeader>
      {children}
    </section>
  );
}

function Zone({ children }: { children: React.ReactNode }) {
  return <div className="rounded-[8px] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-3 text-sm text-[var(--hive-text-2)]">{children}</div>;
}
