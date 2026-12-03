# Un fil auxiliaire peut fermer le journal du témoin encore actif

- **État** : fermé le 3 décembre 2026 après intégration et ascendance vérifiées (PR1229).
- **Famille** : produit
- **Gravité** : journal agent absent malgré tours et résultats reçus
- **Atteignable en service** : non pour l'ownership de fixture ; journal d'agent à qualifier séparément
- **Touche rag3weaver** : oui, daemon_host et journal des runs
- **Pour** : archi ; Banc garde son témoin IDE et ses preuves
- **Signalé par** : Banc le 3 décembre, rapport docs/banc/03-12-2026/02-raccord-b2-au-parcours-ide-garde.md publié ab3c81ff85

## Rouge conservé et propriété à éprouver

Banc016892e8bb :12/1/0,49.64s, validation-y2i8apz_ROUGE101/restes[]/nettoyé.
Le refus enfant cap0 a0HTTP/0ligne enfant, mais son journal agent reste pending
avec5tours dont step_done ok, debut/finNULL, aucune partition agent durable.
Catalog et publication default/default. Le scope tenant et le Scope de ressources
B2 sont distincts : aucun défaut B2 ou changement de cellule n'est déduit.
Archive Banc762fichiers PC/local réhash0écart, manifestede9088a8d380474ca3176fb3884e2072f1eae886178e601d9e6f7851f7e32bb0.

La lecture source donne une autre piste : watched_by_its_witness inscrit le même
host dans le TLS de chaque fil appelant start_teammate. La fin d'un auxiliaire
peut alors appeler shutdown sur l'hôte du témoin encore actif, et journal.vider
met ferme=true. noter(bus) refuse ensuite les événements, alors qu'ajouter(chat)
continue d'enrichir pending. Le début et la fin absents sont compatibles avec
ce mécanisme, sans preuve de sa chronologie dans le rouge IDE déjà acquis.

Lot isolé neuf depuis master d4a3b27e25, branche cx-archi-witness-owner-03dec-r1.
Deux témoins CPU à publier et jouer avant correction : le fil qui ne possède pas
l'hôte ne le ferme pas en terminant ; un vrai Agent démarré ensuite garde ses
RunStarted/RunFinished dans le journal malgré les ajouts directs du chat.
La fermeture du vrai propriétaire et ses descripteurs doivent rester qualifiées.

## Frontières et suite

Aucune modification Scope B2/compteur/provider/UI/ancre ni rejeu du train.
ED conserve Thread.tsx et son témoin d'ancre ; seule la zone cfgtest du registre
WitnessHosts et un module CPU dédié sont réservés ici. Toute nouvelle source
sera qualifiée sous poste32G et transmise à Banc pour un nouveau couple exact.
Pas de disparition d'un rouge initial ni d'attribution automatique au mécanisme.

## Rouge CPU déterministe avant correction

Source13c185d999 :2 échecs fonctionnels/0 succès/0 ignoré,2.01s ;
validation-lwrc43bs ROUGE101/restes[]/nettoyétrue. Le fil propriétaire reste
vivant et garde l'Arc ; un autre fil appelle le vrai start_teammate puis finit.
L'hôte est alors marqué shut_down ; les événements du vrai Agent qui suit ne
produisent aucun journal durable après2s, contrairement aux ajouts directs.
Journal archi-witness-owner-13c1-red.log conservé PC/local avant correction.
Ce mécanisme de fixture est prouvé ; sa causalité dans le rouge IDE Banc reste
à confirmer par son nouveau couple, sans réattribuer rétroactivement les traces.

## Correctif et qualification publiés

Source f8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a : OnceLockThreadId en
cfgtest/Unix/code conserve le premier fil propriétaire ; un auxiliaire ne
s'inscrit plus comme propriétaire de fermeture.13/0/0 incluent2nouveaux,
10journal etFDoriginal,8.35s ; validation-te3oo73x VERT0/restes[]/nettoyétrue.
Attestation exacte tête/arbre propre : check_features9/9/code0.
Preuves28fichiers deuxhôtes, manifeste
4f71d478580c4f9fcf38b8f53f0ed3e479eef387b698b90dfd9e257ce0db8970.

Rapport ../03-12-2026/02-journal-et-proprietaire-du-temoin.md : frontières,
source, anciens rouges, archives et Reprendre. Nouveau couple Banc4cc3793906
13/0/0 puis2/0/0 et journaux agent durables ; qualification finale de sa
correction de double scout b56 en cours, non déduite. Dépôt/intégration de ce
lot non annoncés ; ticket reste ouvert jusqu'à atterrissage vérifié.

## Dépôt et bilan final, sans clôture anticipée

Dépôt confirmé par Lucie/orchestration : archi-witness-owner-03dec en queue,
sourcef8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a, témoin CPU/lib et F9exact.
Banc52e2e8eea5 publie sourceb56ef59dc5,13/0/0 avec2journaux agent durables,
aucun agent pending ni erreur scout ;619preuves2hôtes, manifeste
ee3620736eb583dba778c7a3321755025530dd1df4d1b010dcb9ea51fc3466b3.
Ticket toujours ouvert jusqu'à intégration et ascendance vérifiées, aucun
atterrissage ni clôture ou provider réel déduits de ce dépôt/bilan.

## Clôture après intégration vérifiée — 3 décembre 2026

Après fetch, `origin/master` pointe sur
`b0ca44922d47ec182a5ede11d3d0b58493c8e5fb`. Sa ligne `landed.tsv` pour
`archi-witness-owner-03dec` associe la source
`f8b31dab7a8fc9ec9f509655a23dfe5e67c3b13a` à cette tête. Le lot est absent
de `queue.tsv`. Le commit ownership intégré par PR1229 est
`369946a23f70fccee78e918452f63b8470eed9fe`, parent direct de cette tête ;
les deux ascendances sont vérifiées dans Git. La source d'auteur et le
commit reposé sont distingués : aucune identité de SHA n'est supposée.

Preuves de qualification conservées : deux rouges CPU avant correctif,
puis 13/0/0 (deux nouveaux, dix journaux, fermeture FD originale), scope
`validation-te3oo73x` VERT0 sans reste et nettoyé ; F9 exact source
`f8b31dab7a`, 9/9, SHA du journal
`0af467fc8138ae8340bd794c517227308bfa43f62561fd8f16f3514b9c4a5acd`.
Archive locale `~/.cache/rag3weaver-build/archi-witness-owner-proofs-v1`,
copie PC `archi-witness-owner-proofs-copy-v1`, 28 fichiers et manifeste
`4f71d478580c4f9fcf38b8f53f0ed3e479eef387b698b90dfd9e257ce0db8970`.
Le bilan Banc final cité plus haut complète ces preuves sur doubles gardés.

Cette clôture porte uniquement sur la propriété de fermeture des hôtes
de témoins. Les anciens rouges restent conservés ; leur chronologie
historique n'est pas réattribuée. Aucun nouveau test ni rejeu pour cette
clôture documentaire. Le combiné carte/ancre reste à l'arbitrage distinct,
sans dépôt supplémentaire ; ses tickets restent ouverts. B2/provider réel,
arrêt physique et reprise durable ne sont pas qualifiés par cette clôture.
