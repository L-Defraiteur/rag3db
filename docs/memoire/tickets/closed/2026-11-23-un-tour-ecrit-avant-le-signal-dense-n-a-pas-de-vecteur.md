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

