# Provenance du catalogue : révocation et remplacement qualifiés

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Source **afb68ac644de862f4d2c1ed7a6e070543d1a0879**, branche
`codex/ed-agent-catalog-provenance-04dec`, WT PC ed/04-12-2026-agent-catalog-provenance.
Aucun paid/déploiement/enqueue. Les premiers rouges c020/ccbc restent intacts.

## Provenance et correction au bon endroit

Chemin Agent.rs attribué à ED dans la coordination Archi94b4 (aucun correctif
concurrent Archi). Aucun patch catalogue/lecteur TTY importé ou modifié ; TTY conserve
ses raccords. Source dynamique : ToolBox::tool_defs. Apports explicites réels :
with_gen_options, with_postures, with_messaging. L'ancien commentaire with_tool_def
était périmé, cette méthode n'existe pas dans cette version.

Auparavant un ancien ToolDef absent du catalogue frais était classé ajoutes et
réannoncé. Désormais Agent suit une liste d'apports explicites et les noms déjà
observés du catalogue dynamique pendant sa propre durée de vie. Une copie de
GenOptions n'en fait pas des apports permanents. Les apports manuels authentiques
sont conservés ; les fonctions dialogue/messagerie explicitement enregistrées ne
sont pas perdues quand les réglages de génération sont remplacés.

Avant chaque génération : catalogue frais puis apports explicites sans doublon,
priorité inchangée au contrat dynamique actuel en collision. Un nom retiré disparaît,
un nom/schéma remplacé prend sa définition courante. L'historique privé mémorise les
noms, pas les anciens schémas ; coût d'état borné à la vie de cet Agent et aux noms
qu'il a observés. GenOptions n'est pas une nouvelle politique d'exécution : garde et
handler d'outil inchangés. Aucun filtre de secours/exception dans l'indice.

Audit13chemins protégés OID/mode identiques àc020 : indice/glue/store, lectures,
adaptateurs/Backend/teammate/IDE/templates/docparsers. Seul Agent et ses témoins changent
hors documentation. Ni Scope/metering/exécution, ni quota ou droits publics changés.

## Rouge avant correctif

Nouveaux témoins publiés **70901119f0e76ea6491c85dee140ab9132fcff40**.
Contrôle de remplacement joué sur CPU : **0/1/0**,rc101 ; la génération annonce
replacement avec initial retiré encore présent. Diagnostic conservé AVANT correctif,
même cause que la révocation c020. Ce rouge ne remplace ni ne repeint celui d'arrivée
f275, ni les anciens défauts de montage. Aucun échec inconnu pendant le vert suivant.

## Qualification sur la tête exacte

Sur **afb68ac644**, **69/0/0**, sans ignoré :

- **5CPU provenance** : remplacement de nom, remplacement de schéma sous même nom,
  ajout explicite conservé ET exécuté, copie d'options sans outil dynamique permanent,
  ajouts natifs dialogue/messagerie conservés. Vraies générations Agent/CallbackLlm,
  garde de ToolBox de fixture exécutée, pas de fournisseur ni oracle métier ;
- **37régressions CPU Agent** ;
- **1révocation native avec adaptateur** : deuxième génération tools=[], notices=0,
  catalogue de garde vide et ancien appel toujours refusé ;
- **1texte** trompeusement nommé xlsx : vraie pièce/tour, aucun indice XLSX ; puis
  **1XLSX** : vraie réception du workspace, sonde TTY et indice visible. Action
  backend_templates effectivement offerte avec empreinte du contrat de cette génération,
  pas un lecteur absent ni un backend/import imposé ;
- **3contrôles adaptateur** (options/retrait/version/None/Function, absence d'état,
  racines refusées), **10Store**, **11frontière pure**.

Les contrôles de remplacement et ajouts exécutent le vrai Agent mais utilisent une
ToolBox d'épreuve : pas une modification de rôles en production revendiquée. Révocation
réelle de cette garde corrélée avec les outils/avis effectivement remis au modèle.
Les captures d'arrivée passent par le vrai post_to_teammate et le vrai tour, sans
notice ajoutée par le juge ; CallbackLlm arrête volontairement après capture, pas une
livraison métier ou adoption spontanée. Tokens/coût fournisseur non mesurés.

Scope final **VERT/code0/restes[]/nettoyé**. Target **8 419 332 096octets** ; SDK2589
quatre pins avant/après conformes. Tickets961verts, diff/arbre propres. Pas de F9/lib
entière/global/navigateur ou autre famille de lecteur qualifiée par ces69juges.

## Reprise et reçus

[Manifeste](agent-catalog-provenance-manifest.json) : **61fichiers**, SHA256
`3be73642c3b952a37c997db3666342da7560c32b0cf9d5bd928bddf2982d2579`, sous `/home/lucied/.cache/rag3weaver-build/journaux-ed` (PC uniquement). Préfixes
agent-catalog-provenance-20261204-red-v1 et -green-v1 ; protégés13chemins et relecture
offline des captures incluses. Aucun transfert vers tablette ni opération de file.
Le lecteur TTY d5072c1099 est un lot distinct non composé : ne pas déduire son offre
ou sa qualification dans cette tête, qui garde l'indice de découverte si autorisé.
