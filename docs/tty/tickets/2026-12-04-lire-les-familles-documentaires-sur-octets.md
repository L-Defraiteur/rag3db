# Lire les familles documentaires sur octets autorisés

- **État** : en cours — bibliothèque/worker douze formats qualifiés ; raccord produit séparé à prouver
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


## Résultat bibliothèque et suites

Pin22cc3a47958074c4258ba7af92e75b767cda5d1f : 11/0/0 contenu +1/0/0 reconnaissance,
aucun ignoré. Les six incréments ci-dessus sont réalisés au niveau bibliothèque,
avec fixtures discriminantes et repères ; 17 réponses réelles du worker plafonné
sont conservées sur PC. PDF image non extractible, PDF mixte partiel et warnings,
paquet trompeur, alias XML et plage hostile couverts. Rapport lié :
../04-12-2026/03-lecteurs-documentaires-par-famille.md.

À reprendre par propriétaire : CP/ED outil réellement autorisé/catalogue/refus
texte, Archi arrivée de PJ/flux autorisé et isolation/transport du processus,
compositeur lockfile consommateur et F9. Aucun de ces raccords n'est livré ici.
Les fonctions par chemin historiques ne deviennent pas bornées par déduction.
OCR, autres parties DOCX/notes PPTX/rendu/macro restent hors couverture explicite.
Ticket reste en cours pour ces suites ; aucune dépendance à la réception générique
n'a empêché de prouver les lecteurs natifs.


## 4 décembre : première preuve agent, offre manquante

Sourcee6d4b603cc : 0/1/0 natif2,40s, validation-ehur7bdk. Le vrai list_files voit
le XLSX, mais aucun lecteur documentaire candidat n'est offert parmi41outils.
Aucun import ou backend de données créé. Lecture/repères/refus hors workspace et
matrice agent non joués ; arrêt au premier rouge et verdict conservé.
Rapport04-lecteur-workspace-vu-par-agent.md. C7 autorise ensuite identification du
raccord minimal avec ED (catalogue), CP (ByteRead49917 qualifié) et Archi (source de
vue/processus). Aucun runtime partagé ni nouvelle qualification modifié ici.

## Raccord workspace délégué : XLSX agent vert

Source d5072c1099, branche codex/tty-workspace-reader-witness-04dec : ED a délégué
module/offre/dispatch, confirmation C7 ; aucun patch parallèle ED. Le service
46a1e9f34f a ses deux contrôles verts, puis le même témoin agent auparavant rouge
passe 1/0/0 (2,49s), validation-2brkmb7r. Vrai list_files, sélection réelle de
read_document, VO-00018 / Stock VO / cellule ligne3 colonne0, refus hors source,
aucun backend importé/créé, source intacte. Rapport04 mis à jour avec appels et bruts
PC connected-*. ED : les deux points sont maintenant portés dans backend.rs,
source capturée sous vue d'appel avant worker, collisions intrinsèques refusées.
Reste : autres familles via agent, vues divergentes/refus de repli à caractériser,
qualification globale et installation du sidecar ; ticket non clôturé.

## Extension des familles agent : arrêt compilation

Branche isolée codex/tty-agent-document-families-04dec, témoin aa04ce1b7b,
rapport05-familles-documentaires-par-agent.md. Premier essai : E0507 capture
model_path déplacée de la fabrique Fn au callback ; rc1 validation-96z2cm8t,
aucune suite exécutée. Diagnostic et bruts conservés avant rotation. Les treize
cas prévus restent non joués ; aucun défaut parseur ni vert de famille agent déduit.
Arrêt au premier nouveau rouge, sans correction/rejeu. Aucun diff parallèle sur
le raccord ED. Vert XLSX historique d5072c1099 inchangé.

## Reprise99983 : quatre sous-cas accomplis, arrêt PDF image

E0507 corrigé par seul clone de capture ; compilation passe. TXT/MD/CSV/PDF texte
terminent leurs assertions réelles contenu/repère/refus/source intacte. Premier
blocage image.pdf : vrai NonExtractible et refus hors source observés, mais double
step_done sans report, boîte en attente superviseur. Interruption ciblée SIGINT
après sauvegarde des runs/mailbox ; validation-xj86tzex ROUGE, aucun bilan global.
Ce n'est pas un défaut parseur établi. Autres cas non joués ; pas de correction ni
rejeu après blocage. Rapport05 mis à jour avec preuves PC et première action utile.

## e46c03bb98 : assertions matrice vertes, fin du double non qualifiée

Rapport réel ajouté avant step_done, refus PDF inchangé. Suite native1/0/0 25,27s,
validation-yg_6oyky :13cas ont contenu/repère ou refus explicite, hors périmètre,
rapport et source intacte. Mais revue des outcomes : tous finissent « l'agent n'a
pas répondu », trois step_done proposés successivement. Le juge ne contrôlait pas
le motif terminal. Nouveau défaut de double/oracle conservé, arrêt sans correction
ou relance. Aucun défaut parseur/runtime attribué ; pas de vert global de parcours.
Rapport05 et diagnostic privé families-report-diagnostic.json détaillent la reprise :
assertion terminale rouge avant correction du callback. ED/raccord inchangés.

## Fin de tour isolée corrigée et qualifiée

Diagnostic affiné : deux step_done refusés faute de texte au user, puis troisième
accepté answered_nothing ; report seul ne satisfait pas la garde. Pas de défaut
runtime établi. Témoin ciblé PDF image133511851a rouge0/1/0, puis correction du
seul texte de réponse du double4a3db0a553 verte1/0/0 2,50s (validation-9qi4265u).
Oracle exige ended="fait sans plan" et un seul step_done. Vrais refus/source intacte
inchangés. Matrice complète non rejouée conformément au mandat ; rapport05 et
bruts terminal-* sur PC. Aucun fournisseur/parser/raccord ED modifié.

## Matrice avec fin de tour corrigée : première qualification complète

Source5b9f116188e11cb860c52d5ee7801f818aaa5d18, branche isolée inchangée.
1test/13cas,1/0/0 36,09s, validation-itkdud8a, rc0. Treize fins "fait sans plan",
un seul step_done chacune, source intacte13/13 ; vrais outils, contenu/repères,
refus hors source, PDF image NonExtractible et PDF mixte partial/warning vérifiés.
Première passe de cette matrice avec le correctif, distincte du vert incomplet e46c.
XLSX antérieur d5072 distinct/non rejoué ; rapport05 et bruts matrix-terminal-* PC.
Pas de nouveau rouge. Reste vues divergentes/sidecar/qualification globale, aucune
clôture d'intégration ni F9 déduit. Aucun changement de raccord ED ou parseur.
