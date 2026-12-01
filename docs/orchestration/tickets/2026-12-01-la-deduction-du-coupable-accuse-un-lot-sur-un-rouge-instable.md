# La déduction du coupable accuse un lot sur un rouge instable

- **État** : ouvert (1er décembre 2026)
- **Famille** : moteur
- **Gravité** : un lot vert rendu rouge, nommé « seule cause » d'un rouge qu'il ne porte pas ; son auteur cherche un
  défaut qui n'existe pas, et le lot perd son rang.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Pour** : à attribuer
- **Signalé par** : les deux rendus « seule cause » du 30 novembre 2026, 11 h 48 et 20 h 18.

## Le constat

Depuis le 24 novembre (ticket « le coupable d'un train de deux est repris au lieu d'être rendu »), quand un train rouge
en code est coupé en deux et que sa première moitié, rejouée seule, est verte, le pousseur pousse cette moitié et rend
le dernier lot **sans le rejouer** : « le train … a rougi (…) et …, rejoué seul, est vert : ce lot en est la seule
cause ». La déduction suppose que le rouge du train est reproductible. Il ne l'est pas toujours : les témoins navigateur
ont des rouges instables.

- **11 h 48** : le train `command-edit-announced+1` est rouge aux témoins navigateur, sur
  `daemon_host::chat_moves_to_task_tests::the_report_of_the_task_comes_back_in_the_chat`
  (`src/daemon_host/navigateur.rs:441`). `command-edit-announced` rejoué seul est vert ; `closed-vocabulary-at-ingest`
  est rendu « seule cause ». Il ne touche ni l'IDE ni ce témoin (catalogue, filtres, schéma JSON, script). Redéposé à
  la **même tête** 89d515b702 à 11 h 49, il atterrit vert à 12 h 07 (PR 904) : l'accusation était fausse.
- **20 h 18** : le train `run-graph+1` est rouge aux témoins navigateur, sur
  `daemon_host::ide_par_le_flux::a_late_run_started_of_a_finished_turn_opens_no_ghost_bubble` (même ligne 441).
  `run-graph` rejoué seul est vert ; `ed-hive-d0-2` (4aadca423e) est rendu « seule cause » sans avoir été joué seul. Il
  change l'IDE (`ui/ide`) : il peut être en cause ou non ; la déduction ne le sait pas, et rien ne l'a vérifié.

## Ce qui est attendu

Un lot n'est rendu « seule cause » que sur un rouge **reproduit**. Une piste, à valider avant d'écrire le lot :

- avant de rendre par déduction, rejouer **les seuls tests en échec** du train (leurs noms sont dans les journaux de
  sa passe) sur l'arbre reposé du lot restant, quelques minutes au lieu d'une passe ;
- rouge à nouveau : le lot est rendu, comme aujourd'hui, avec le nom du test reproduit ;
- vert : le rouge du train était instable ; le lot reste en file pour sa propre passe, et le journal dit le test
  instable (pour son ticket).

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un train de deux rouge aux témoins navigateur, dont le premier lot rejoué seul est
vert et dont le test en échec est vert au second essai : le second lot n'est pas rendu, il atterrit après sa propre
passe. Le même train, dont le test échoue encore au second essai : le second lot est rendu, le test nommé.
