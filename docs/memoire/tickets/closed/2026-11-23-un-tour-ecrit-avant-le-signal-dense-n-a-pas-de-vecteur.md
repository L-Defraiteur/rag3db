# Un tour écrit avant le signal dense n'a pas de vecteur

- **État** : corrigé (2 décembre 2026), branche `cx-memoire-turn-backfill-r3` (repose du lot validé r2).
- **Famille** : produit
- **Gravité** : faible aujourd'hui. Le rappel automatique ne cherche que dans les tours mis en jachère après sa pose :
  ceux-là sont embarqués. Un tour plus ancien reste trouvable par ses mots, pas par son sens.
- **Atteignable en service** : oui, pour une mémoire écrite quand `Turn` ne déclarait que bm25 et qui passe au gabarit
  livré (où `Turn` déclare `vector` depuis le 23 novembre 2026). C'est le cas de la mémoire longue de Lucie le jour où
  son manifeste suit le binaire.
- **Touche rag3weaver** : oui. Une entité qui gagne un signal à la réouverture ne rattrape pas les lignes déjà posées.
- **Signalé** : le 23 novembre 2026, par un témoin du lot qui donne le signal dense à `Turn`.

## Ce qu'on voit

Une base rouverte sous un gabarit dont `Turn` déclare `vector` se charge. Un tour écrit après la réouverture se trouve
par le seul signal vectoriel ; un tour écrit avant ne se trouve pas par lui. `check_proposal` le dit déjà à sa façon :
un changement d'entité demande une migration.

## Ce qu'il faudrait

Une migration déclarée, ou un rattrapage au chargement, qui embarque les lignes d'une entité qui vient de gagner le
signal vectoriel, en tâche de fond et sous le régime GPU. Le témoin
`a_memory_written_before_the_vector_signal_reopens_and_embeds_its_new_turns` passe alors à « le tour écrit avant se
trouve par le sens ».

## Ce que la sonde a établi (2 décembre 2026)

Une base relevée avant et après la réouverture : le tour écrit sous bm25 seul **a bien son chunk**, avec la colonne du
modèle courant (`_embed_hash__bge_m3`) vide. La dette existait donc en base. Mais même une recherche stricte, qui
exige le dense, ne la soldait pas : la porte du rattrapage (`peut_devoir_un_embarquement`) restait fermée.

## La cause

`noter_la_dette_du_modele_courant` compte les chunks sans vecteur **une fois, à l'initialisation**, sur les tables à
vecteurs connues à ce moment. Les entités d'un backend s'enregistrent après : une entité qui vient de gagner le signal
vectoriel n'était jamais regardée, et rien ne disait qu'elle devait.

## Le correctif

À l'enregistrement d'une entité à signal vectoriel, le même `COUNT` sur ses chunks (`note_the_debt_of_the_entity`) :
s'il en reste sans vecteur du modèle courant, la porte du rattrapage s'ouvre, et la prochaine recherche qui exige le
dense (ou le drain sous le régime GPU) les embarque.

## Les témoins (vus rouges d'abord, sur master)

`tests/e2e_archiviste/turn_backfill.rs` : le tour écrit avant le signal dense se trouve par le seul signal vectoriel
sous la consistance stricte, et garde son vecteur ensuite (consistance éventuelle).


## Refus du pousseur, nuit du 2 au 3 décembre

Sur instruction de Lucie : diagnostic et archivage seulement ; aucun rejeu,
redépôt produit, changement de borne ou modification du code. Lot auteur
`cx-memoire-turn-backfill-r3`, source `583d804e2f259dea27e4831d6d2bd65d009258e9`.
Train reposé `ab51b41a3f`, base `d076b4f280`, journal luciepc
`~/.cache/rag3weaver-build/pusher-20261202-234706-250-memoire-turn-backfill/lib.log`.
Lib : **3531 réussites, 4 échecs, 146 ignorés** (pas des verts),284.25s.

| témoin daemon_host::worktrees::tests | signature directement présente |
|---|---|
| a_first_call_does_not_wait_for_a_debt_of_vectors | COPY ScopeContent_CHUNKED_FROM : Too many open files ; plein texte non prêt en120s ; base à rouvrir au Drop |
| owed_vectors_are_caught_up_on_open_when_the_manifest_declares_it | Lucivy meta.json : Os code24/TooManyOpenFiles, échecs Library/File/ScopeContent ; plein texte non prêt en120s |
| a_worktree_whose_first_index_was_cut_resumes_it | index non fini en60s ; pas d'errno24 dans son propre bloc |
| a_progress_card_reaches_the_page_and_never_the_model | show_progress : aucun worktree attaché rag3db-essai ; Null au lieu d'index_progress ; pas d'errno24 dans son propre bloc |

Les signatures FD des deux premiers sont explicites ; attribuer la cause des
deux autres à la même fuite exige davantage que leur présence dans la même
lib. Le vieux ticket progress_card du22novembre concernait l'arrivée à une
barrière (Timeout), pas ce retour d'outil sans worktree attaché. Ne pas les
confondre. Le rapprochement précis avec le ticket de fermeture des fixtures d'Archi
et ses limites d'attribution est consigné plus bas.

Le pousseur a décidé à00:03:39 de garder le lot : quatre témoins verts seuls
x3, puis seconde passe automatique avec declare-schema sur `b3a848b1e6`,
base `c728b7c878`. Les répertoires relance1/2/3 ne conservent chacun que le
dernier témoin (owed_vectors,1/0/0) : le helper du pousseur réutilise le même
nom de journal pour les quatre tests d'une répétition. Le journal du pousseur
atteste le résultat agrégé ; ces trois fichiers seuls ne sont pas douze
preuves détaillées indépendantes. Les octets restants sont conservés tels quels.

Seconde passe automatique : lib3536/0/146, navigateur115/0/0 ; train annoncé
VERT à00:20:52, garde POUSSE à00:21:58. Ligne landed présente pour la source
583d804e2f ; intégration `00a7e28bc9cf4f14c17cfc1e6290e7daf24d40e7`,
PR1193, poussée à00:21:59. Après fetch, merge-base --is-ancestor de cette
intégration vers origin/master rend0 ; correction intégrée dans
`4750036d07be10d2ca08ea96b60856e96fdae6e9`, appel et définition présents.
Ce vert clôt le passage du backfill, pas la cause du rouge historique ni le
lot de fermeture des fixtures d'Archi, qui reste distinct.

Archive initiale immuable sur les deux hôtes :
`~/.cache/rag3weaver-build/cx-preuves-memoire-backfill-refus-03dec-2026/`,
34fichiers réempreintés et comparés, manifeste SHA256
`958000b9a36c0d3981e60d1c2f8dfcd6fbff26b20d14d9d91439a54995b2bb81`.
Ancien rouge conservé, non repeint par les succès ultérieurs.

### Rapprochement précis avec le ticket FD d'Archi

Référence originale lue et figée :
`docs/tickets/2026-12-02-les-temoins-d-equipier-laissent-leurs-bases-ouvertes.md`
au SHA `8cc3d8d365552536405fb5fee767b13ed513c0d7` (branche Codeparsers,
pas encore atterrie). Elle démontre des hôtes de fixtures conservés par
leurs fils, ouverts par chat_qui_code::hote/depot_inscrit, sans shutdown.
CSV de COPY impossibles à ouvrir, témoins voisins verts seuls x3 : même
famille de signature que les deux blocs errno24 de notre train.
Le recoupement ne prouve pas quelle fixture du train ab51 détenait les FD.

La mesure478FD/241déjà effacés/limite700 appartient exclusivement à cette
expérience d'origine, pas à ab51, qui n'a pas capturé son nombre de FD ni sa
limite. Aucun de ces nombres n'est réattribué à notre lib.

Qualification de la correction d'Archi :
`docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md`
au SHA `4e634b1a2e39050a492414b7e1f0bc14ae8b84c6`. Son refus navigateur
est une carte d'accord réouverte par une réponse HTTP dépassée, distincte
de progress_card/show_progress ici. Le ticket corrigé du22novembre
`docs/tickets/closed/2026-11-22-la-carte-de-progression-tombe-sous-la-charge.md`
porte encore une autre signature : délai d'arrivée à la barrière contrôlée.
Aucune causalité exclusive ni déblocage du lot FD ne se déduit de ces liens.
Archi confirme cette distinction dans le fil du3décembre.

### Archive finale et transmission

Après le verdict et l'intégration :59fichiers copiés/réempreintés sur les
deux hôtes,0écart ; le manifeste
dans `docs/memoire/03-12-2026/01-backfill-refus-fd.md` reproduit le bloc
brut dont le SHA256 est
`5c1265ae9daddc7df034f048ff6a0870468493730422268f5df69602f740bed8`.
Il comprend le rouge, les traces d'isolement encore disponibles, la seconde
passe verte, les snapshots de la file/landed/log, les deux tickets FD figés
et la preuve JSON d'ascendance. Les instantanés initiaux restent conservés.

Les dépendants à informer sont Archi (rappel des anciens tours) et
l'orchestration ; le propriétaire du pousseur est aussi destinataire de la
limite d'archivage des relances. Le ticket reste corrigé sur la preuve du
backfill intégré, pas sur une prétendue correction de toutes les causes FD.
Ce complément est documentaire : ni modification du lot en cours, ni rejeu,
redépôt du produit ou migration d'une mémoire réelle.
