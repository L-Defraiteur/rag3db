# Concession : premier parcours scripté dans le vrai fil IDE

Source5279599f28 : **1/0/0, 97,96s**, Commonvalidation-cs_h6t1s VERT0,
restes[]/nettoyétrue. Le vrai Composer du fil de tâche lance la demande,
les agents construisent le backend par les outils, le juge TTY partagé valide
le résultat et le ticket clos s'ouvre dans la vraie FileView. Film1920×1080,
63,48s, cinq images exportées inspectées. **Prévol réel encore incomplet** :
deux demandes auxiliaires hors profil ont été refusées avant fabrique.

[Ticket capture](../tickets/2026-12-03-filmer-la-concession-dans-le-fil-ide.md),
[profil auxiliaire](../tickets/2026-12-03-borner-les-roles-auxiliaires-du-profil-concession.md),
[juge réel sans chemin imposé](../tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).

## Source partagée, sans duplication

WorktreePC /home/lucied/git_workspaces/banc/03-12-2026-concession-ide,
branche banc/03-12-2026-concession-ide. BaseTTY4b98, helper8a4c8fc0ba6c,
docs1acd90aaf7 ; composition5bc22fe0cb puis corrections de harnais jusqu'à5279.
prepare_complete_with_host monte seulement bootstrap, deux pièces et tâche
inactive ; zéro génération avant retour/snapshot. Configuration hôte AVANTArc,
même Arc Ledger pour Scope et Metered, jeton synthétique et journal privés.
Aucun backend préconstruit ni ticket/résultat écrit par le juge.

Le module Banc réutilise Factories existant et le helper/judge_complete de TTY.
Les définitions et scripts métier sont inchangés. Oracle juge-only
attendu-sur-demande.json SHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c,
jamais copié parmi les pièces des agents. Pas de POST de lancement par le juge :
focus [data-task-thread] [data-editor], Input.insertText puis data-thread-send.
Il s'agit du ComposerTiptap du fil, /ide/teammate/mailbox et vraie boucleB2 ;
pas du chat ordinaire /ide/chat ni d'une session Ruche persistante qualifiée.

## Ce qui a réellement été joué

19retours parent : lecture des pièces, création backend, inspection XLSX,
délégation inspection, création et affectation du ticket, construction déléguée
(entité/14annonces/deux graphes), filtre limité à1, retour correctif à l'équipier,
filtre6, fiche connue et fiche prix inconnu/null, clôture puis lecture du ticket.
20générations parent et14enfant, trois AgentTurn du rôle dealer-inspector.
Leur trace et ancestor_runs sont conservés : même racineB2, pas de session
enfant durable déduite des trois tours.

Les prix/reférences sont vérifiés sur les reçus de vrais graphes et le même
oracle, pas sur une phrase de succès. Le produit affiche sa propre conclusion
« Catalogue livré : filtre prix corrigé et fiches ouvertes ; ticket clos avec
preuves ». Le juge n'ajoute pas cette phrase au fil. Il vérifie aussi la clôture
canonique et le retour correctif réellement effectué dans ce scénario scripté.

Comparaison : graph-comparison.json associe appels parent à leurs ID/arguments,
trois traces enfant, chemin attendu et chemin observé. step_done terminal est
distinct des19retours utilisés par le modèle pour décider. Le réel pourra
suivre un chemin plus court correct ; les indices fixes et le contre-exemple
obligatoire de judge_complete restent spécifiques au scénario déterministe.
L'extraction/jugement métier pour le réel fait l'objet du ticket séparé, sans
changer la donnée oracle ni imposer un script de répartition au modèle réel.

## Capture, identités et comptage

Image durable et encodeur prêts AVANT la première génération ; les34contrôles
identity_before_generate sont exacts. Deux refus supplémentaires
resolved_before_factory/unassigned concernent google/gemini-3.1-flash-lite :
aucun client correspondant construit ou généré. L'éclaireur est alors déclaré
absent par le runtime et le tour continue sans lui. Le résultat métier vert ne
qualifie donc pas encore toutes les résolutions du futur profil réel.

34réservations/34settlements synthétiques, zéro engagement ouvert, même registre
privé pour les deux fabriques et B2 ; noms réellement facturés
concession-orchestrator-double et concession-inspector-double. Les sorties
représentent382tokens aux tarifs de fixture, pas une dépense réelle.
L'alias dealer-test-only dans usage AgentTurn est distingué du nom client/modèle
vérifié par les gardes et du slug du registre. 500ms de lecture par callback
local sont ajoutées pour ce film : aucune mesure de latence d'un vrai modèle.

## Images et temps de lecture

Export natif contrôlé par ffprobe, pas un agrandissement. Images décodées du
fichier exporté à3/18/30/45/55s inspectées : demande lisible, outils parent,
clôture visible et ticket réellement ouvert. Durées mesurées : demande5,08s,
résultat10,12s, ticket clos10,07s. Repères approximatifs dans le film :
1,4–6,5s ;40,3–50,5s ;50,7–60,8s (base mtime de la première image, pas temps exact).

Limites précises : streams_events=false n'expose pas l'acteur/les outils enfant
live ; le film ne les invente pas. Les tables des graphes ne sont pas dépliées
dans cette prise et les lignes JSON des preuves du ticket dépassent
horizontalement FileView. Le film n'est donc pas une preuve d'UI catalogue
complète ni de persistance Ruche. Rouge historique359ni3e1 conservé séparément.

Export PC uniquement :
/home/lucied/.cache/rag3weaver-build/démos/2026-12-03/08-concession-outils-reels-HD-scripte.webm,
SHA256109ab0b5d3c1a7512cd80045b19772a6ac5a76ad4c74d5069f6aa4ad01eca0a5.
Fichiers lecture.md et temps.json voisins. Aucun export vers tablette ; son
ancien dossier démos n'est pas réutilisé. Aucune écriture dans l'arbre principal.

## Vérifications et refus conservés

- 5bc : prévol arrêté, sous-module absent du nouveau worktree, aucune génération.
- 126 : import Banc erroné, refus compilationE0432, aucune génération.
- 96fd : compilation puis0/1/0 29,37s, attente textarea inexistant ; fil Tiptap
  bien présent mais aucun envoi. Correction vers le vrai éditeur.
- 5279 : premier completIDE1/0/0, source/oracle/gardes et corpus conservés.
- Contrôles sur5279 : live3/0/0 7,72s +helper3/0/0 24,80s. Un filtre de suite
  capture a sélectionné0test, il n'est pas compté comme couverture.
- Filtre corrigé : capture5/0/0 1,78s ; puis mêmes5/0/0 1,68s avec chemin de
  preuve persistant explicite, pour garder les diagnostics après fermeture des
  dossiers temporaires. Pas dix tests uniques : cinq cas. Scope finalutez86ab
  VERT0/restes[]/nettoyétrue. Refus sans image/encodeur/stockage ou capture perdue
  observent zéro appel ; leurs JSON/films/images persistants sont conservés.

Onze contrôles complémentaires uniques, aucun ignoré, aucun F9 global composé,
dépôt, intégration ou levée de persistance prêtés à ces résultats.

## Preuves, coût et reprise

R=~/.cache/rag3weaver-build surPC. Index sept racines
R/banc-concession-proof-index-20261203/index.json,
SHA256eef7950e486d5fff8f02a73217e3b6b457759acb9dafa0fab1a1685c7f1a59f0.
Manifest du complet1570pièces/219980299octets,
0650eafb43a6de2fcffe7bc149e5512a514a7e7ede4a4e33d28e674f699b0129.
Régressions et refus sont séparés, tmp de bases/worktrees transitoires explicitement
exclus ; aucune base rouverte par le collecteur. Nouvelles preuves uniques surPC,
aucune suppression ou copie tablette.

Hash du registre réel de campagne identique avant/après les quatre tentatives :
**0nouveaupayé**, coût A17 antérieur conservé. Pas d'audit global ajouté.
Conserver garde modèle/région, 10USD/jour toutes démos, monthly_cap et borne0,10USD
de la tentative réelle avant tout Vertex. TTY qualifie le rôle small/scout dédié
sur son helper ; Banc garde le wrapper et la séparation des juges. Pas de
nouveau replay du film5279 tant qu'aucun delta qualifié ne le justifie.
