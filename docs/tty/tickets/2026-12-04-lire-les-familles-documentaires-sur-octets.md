# Lire les familles documentaires sur octets autorisés

- **État** : en cours — reconnaissance XLSX rouge publiée, lecteurs par familles à qualifier
- **Famille** : produit
- **Gravité** : pièces jointes non exploitables sans extraction réelle et repères source
- **Atteignable en service** : oui, bibliothèque ; accessibilité produit reste une preuve séparée
- **Touche rag3weaver** : oui, docparsers uniquement
- **Pour** : tty ; CP/Archi/ED gardent leurs raccords
- **Signalé par** : Lucie via orchestration, 4 décembre

Liens : contrat docs/everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md ;
ticket docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md.

## Incréments et preuves exigées

1. Reconnaissance XLSX : corriger 5c36a8239a sans parser les feuilles, budgets source et XML.
2. Texte/Markdown : UTF8 strict, lignes/paragraphes, pas de rendu actif ni liens suivis.
3. CSV et tableurs XLSX/XLSM/XLS/XLSB/ODS : réemploi calamine/csv, cellules et feuilles,
   valeur discriminante lue ; aucun calcul de formule ni exécution de macro.
4. PDF texte : lecteur lopdf déjà employé dans les témoins pdf.rs ; pages ; PDF sans
   texte => non extractible explicitement, OCR distinct et non déclenché.
5. DOCX/ODT : réemploi ZIP/XML, paragraphes, espaces et entités ; aucune ressource externe.
6. PPTX : ordre des slides depuis présentation/rels, texte et numéro de diapo.

Chaque famille exige fixture valide, contenu observé, repère source, négatifs,
limites d'entrée/décompression/sortie et refus explicites. Les limites physiques
et le raccord par outil autorisé ne sont pas déduits d'un test bibliothèque.
Aucun provider/déploiement. Source intacte ; aucun fichier CP/Archi/ED modifié.

## Reprendre

PC : /home/lucied/git_workspaces/tty/04-12-2026-format-probe, branche
codex/tty-format-probe-04dec. Target privé target-tty-format-probe-04dec.
Premier rouge 5c36a8239a et ses bruts conservés. Reconnaissance : uniquement
conteneur OOXML, pas promesse de validité de toutes les cellules.
