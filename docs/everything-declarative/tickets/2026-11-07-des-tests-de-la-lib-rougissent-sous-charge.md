# Des tests de la lib rougissent sous charge

- **État** : ouvert (7 novembre 2026), pour everything declarative — correctif dans le lot du
  témoin du chat, après les vues 5, 6, 7 et 3b de l'IDE en React.
- **Gravité** : faux rouge (des témoins qui attendent une durée ou tolèrent une perte bornée, et
  que la charge de la lib entière dépasse).
- **Atteignable en service** : non (les témoins) ; ce qu'ils couvrent reste vert seul.
- **Touche rag3weaver** : oui (`src/commande.rs`, `src/daemon_host/taches/tests.rs`,
  `src/daemon_host/chat/tests.rs`, `src/daemon_host/navigateur.rs`).
- **Famille** : produit

## Ce que c'est

Dans la lib entière (1 946 tests en parallèle, 270 s à luciepc, jeu large) ou dans le lot des
témoins navigateur, certains tests rougissent **une fois sur quelques passes**, et passent seuls,
sur master comme sur le lot qui s'y pose. Ils attendent une durée fixe ou tolèrent une perte
bornée, et la charge dépasse la borne.

## Les témoins et leurs chiffres (luciepc, lib 04063ee06 épinglée, 7 novembre 2026)

| témoin | où il rougit | ce qu'il attend | seul |
|---|---|---|---|
| `commande::tests::en_fond_un_journal_au_dela_du_plafond_garde_la_fin_et_le_dit` | la lib entière (1 rouge sur 2 passes) | `fin.octets_stdout` entre 300 000 et 330 000 (`commande.rs:1512`) : la troncature perd « au plus quelques Ko », plus sous charge | 2/2 verts master 2d3ecad1e, 2/2 verts lot |
| `daemon_host::taches::tests::la_base_principale_n_est_jamais_ecrite_par_la_tache` | la lib entière (1 rouge sur 2 passes) | « la tâche n'a pas indexé en 60 s » (`taches/tests.rs:92`) : une durée | 2/2 verts master, 2/2 verts lot |
| `backend::tests::a_failed_batch_is_undone_without_poisoning_the_catalog` | la lib entière, ce poste, 7 nov. 21 h 33 (lib 17a094d12, sources 7cd11e5fa, `MOTEUR_ANCIEN=1`, target rebâti à neuf) | — (vu une fois, cause non lue) | vert seul sous 17a094d12 et sous 7cd11e5fa ; lib entière seule ensuite : 1988 verts |
| `backend::tests::stopping_cuts_a_long_reaction_and_the_restart_resumes_it` | la même passe | l'arrêt d'une réaction longue (voir les tickets fermés du 11 et du 19 octobre) | vert seul sous les deux libs |
| `daemon_host::chat::tests::le_chat_se_mene_et_s_arrete_dans_la_page` | l'étape navigateur, à la première exécution après un bâti | voir [son ticket](../../tickets/closed/2026-11-07-le-temoin-du-chat-dans-la-page-rougit-a-la-premiere-execution-apres-un-bati.md) | 5/7 lot, 5/5 master |
| `le_chat_se_mene_et_s_arrete_dans_la_page`, le tour lent | la lib entière (25 octobre) | voir [le ticket du 25 octobre](2026-10-25-le-temoin-du-chat-rougit-encore-sur-le-tour-lent.md), même famille | — |
| `dataflow::reactor::tests::each_runs_per_ring_and_debounce_waits_for_quiet` | la lib entière, le portable, 8 nov. 9 h 50 (lib dadbf0041, base 0768770d7) | « réveillé 29.979054ms après le dernier envoi » (`reactor.rs:636`) : une durée ; forme attendue, une horloge injectée, comme la sonde de débit (fermée le 8 novembre) ; pour everything declarative | vert dans la lib entière juste avant |
| le témoin des vues de l'IDE | le lot des témoins navigateur | voir [son ticket](../../tickets/closed/2026-10-25-le-temoin-des-vues-de-l-ide-rougit-sous-le-lot.md) ; le harnais attend l'appel en vol depuis bb0f4d9c0 | 2/2 seul |
| `e2e_lectures::le_creux_se_surligne_par_le_chemin_de_l_hote` | e2e_lectures, le portable, 8 nov. 14 h 37 (lib cbc06c3e1, `MOTEUR_ANCIEN=1`, lot ide-symbole-cite) | « le service creux n'a pas répondu en 1000 ms » (`e2e_lectures.rs:1350`) : le tunnel 7979 (le service de luciepc) répondait en 2,1 s, 7980 et 7981 en 0,02 s ; relevé par archi | 24/24 au passage suivant, 7979 à 0,02 s |
| `e2e_lectures::le_creux_se_surligne_par_le_chemin_de_l_hote`, de nouveau | e2e_lectures, luciepc, 13 nov. 17 h 53 (lib 207701bb2, lot journal-apres-arret sur 4a8607e43, charge 16,7 sur 24 cœurs, trois autres lourds dont un bâti de la lib) | « le service creux n'a pas répondu en 1000 ms » (`e2e_lectures.rs:1324`) ; le lot ne touche ni le surlignage ni les services ; relevé par recherche | 27/27 à la passe précédente du même commit, 17 h 42 |
| `daemon_host::worktrees::tests::a_progress_card_reaches_the_page_and_never_the_model` | la lib entière, luciepc, 14 nov. 13 h 20 (lib 0c41f9fe6, lot surveillant-2 sur 42b233d28, charge moyenne 26 à 31, lib en 112 s au lieu d'une cinquantaine) | « la vraie passe de vecteurs a atteint la barrière : Timeout » (`worktrees.rs:1977`) : une durée ; le lot ne touche qu'un fichier de test des vecteurs et un ticket ; relevé par recherche (un autre symptôme du même test au ticket d'embarquement du 12 novembre) | 3/3 seul juste après, même binaire, 4 à 6 s |
| `daemon_host::symboles_cites::tests::un_symbole_cite_se_resout_par_l_index_sans_ouvrir_de_depot` (36aced578, archi) | la lib entière, luciepc, 8 nov. 16 h 05 (lib cbc06c3e1, `MOTEUR_ANCIEN=1`, tour du pas 3 de M4 sur 0f9f5445a) : « le catalogue est tenu par une écriture : les liens viendront au rendu suivant » (`symboles_cites.rs:147`) ; et **seul**, 8 nov. 16 h 21, 7878 saturé par deux index de worktree lancés depuis le portable (wt-react5, essai-atelier, ~111 000 morceaux chacun par le tunnel) et les passes d'ED et de recherche : « double n'est pas indexé en 60 s » (`symboles_cites.rs:127`), freshness `writing: true` | une écriture de fond finie, puis l'index en 60 s : la même famille, la charge de 7878 | rouge seul sous la file de 7878 ; à rejouer seul 7878 libre ; correctif ED f7248fbae (relire tant que `why` dit « catalogue tenu », 10 s au plus) |
| `daemon_host::taches::tests::la_base_principale_n_est_jamais_ecrite_par_la_tache` | la lib entière, luciepc, 8 nov. vers 15 h (lib cbc06c3e1, `MOTEUR_ANCIEN=1`, lot codeparsers/locales-js, charge 33 à 36 sur 24 cœurs, 911 s, 45 tests au-delà de 60 s) | « la tâche n'a pas indexé en 60 s » : une durée (la file de 7878, c7) ; relevé par codeparsers | vert seul, 6,96 s, même binaire, charge 33 |
| `watch::tests::a_quiet_scan_of_the_engine_tree_costs_less_than_a_listing` | la même passe | `left: 1, right: 0` (`watch/tests.rs:341`) ; la montre sur `../..` (7 464 fichiers) démarre en 82 s : une durée | vert seul, 2,60 s, même binaire, charge 32 |
| les trois `daemon_host::symboles_cites::tests::*` et `la_base_principale_n_est_jamais_ecrite_par_la_tache` | la lib entière, luciepc, 8 nov. 16 h 27 (rejeu court du lot codeparsers/locales-js, 1 750 s), puis seuls à 16 h 50 et 17 h 21 | **attente disque luciepc** : « n'est pas indexé en 60 s » jusqu'à 17 h 10 (le NVMe à 98 % sous les TRIM `discard=async`, 151 840 extents) ; à 17 h 21 (TRIM coupé, NVMe encore occupé, 31,5 ms par flush), les quatre seuls en 84 s, deux au-delà de 60 s, PSI io « some » avg60 15 → 27, et `un_symbole_cite_se_resout_par_l_index_sans_ouvrir_de_depot` rouge à `symboles_cites.rs:147` : « le catalogue est tenu par une écriture » (le témoin attend l'index, pas la fin de l'écriture ; correctif f7248fbae, everything declarative) ; relevé par codeparsers | 3/4 verts seuls à 17 h 21 ; 0/4 sous les TRIM, master comme lot |

## La règle du jour (c7, 7 novembre 2026)

Une passe où l'un de ces témoins seul rougit se compte en nommant ce ticket, et le témoin se
rejoue **une fois seul** avant de pousser ; un rouge qui tient seul n'est pas la charge, c'est une
régression, et il se donne à la session du lot qui l'a apportée. Pas de `known_red` pour eux.

## Ce qu'il faut pour le fermer

Le même correctif que pour le témoin du chat : chaque témoin attend sa condition **par un
repère** (le journal tronqué, la tâche indexée, le flux ouvert), jamais une durée, et dit les
secondes quand il abandonne ; la borne de perte du journal se mesure sur ce que la commande a
écrit après la dernière troncature, pas sur un total. Rouge d'abord sous charge (la lib entière),
dans le lot du témoin du chat, après la vue 3b.

**Le binaire de la lib mort sans résumé** (ce poste, 7 nov. 21 h 33, la même passe) : après ces deux rouges, le binaire de tests de la lib s'est arrêté sept minutes après son départ, sans ligne `test result` ni panique au journal ; plusieurs tests étaient « running for over 60 seconds ». La lib entière rejouée seule juste après, au même code et sous la même lib : 1988 verts, 26 s. Non reproduit ; à surveiller : un deuxième cas dirait s'il s'agit d'un arrêt du processus (signal, mémoire) plutôt que d'un faux rouge de durée. Ce que le poste dit de cet instant (le portable, pas luciepc : la passe tournait ici) : le journal du noyau, de 21 h 30 à 21 h 36, ne montre ni arrêt par manque de mémoire, ni signal du noyau, ni vidage mémoire du binaire de tests (`journalctl -k`, `coredumpctl`) ; le seul vidage de la fenêtre est `plasma-discover` (SIGABRT, 21 h 32 m 44 s), sans lien. Sur le poste à ce moment : la passe seule sous `poste lourd` (une place), et la copie par `scp` de la lib 7cd11e5fa depuis luciepc (21 h 33). La charge elle-même n'a pas été relevée : le journal de charge de `run_e2e.sh` ne couvre pas l'étape de la lib. Pour le second cas : relever `uptime` et la mémoire libre au départ et à la fin de l'étape de la lib, et le code de sortie de `cargo test` (un signal se lit dans `$?` au-delà de 128).

## Corrigé le 19 novembre 2026 (ED) : le journal plafonné d'une commande en fond

`commande::tests::en_fond_un_journal_au_dela_du_plafond_garde_la_fin_et_le_dit`. Ce n'était pas seulement le témoin :
**`plafonner` perdait sans les compter les octets écrits entre la lecture de la fin et la troncature**, et une commande
qui finissait dans cette fenêtre perdait sa fin, celle que le journal doit garder.

- Le témoin le rend déterministe : un retard de 50 ms dans cette fenêtre (`PLAFONNER_RETARD_MS`, `cfg(test)`).
- ROUGE sur b610560e51 : 260 051 octets comptés pour 330 000 écrits.
- Le correctif relit juste avant la troncature ce qui s'est écrit, garde les `garde` derniers octets et compte le
  reste comme perdu. Ne passent plus à travers que les quelques octets écrits entre cette relecture et la
  troncature elle-même.
- La borne du témoin se resserre (plus de 325 000 au lieu de plus de 300 000). La fin est gardée, et les 52 tests de
  `commande` sont verts.

**Reste à faire** : les autres témoins du tableau, d'abord `taches::tests::la_base_principale_n_est_jamais_ecrite_par_la_tache`
(une attente de 60 s, à remplacer par un repère).
## Corrigé le 19 novembre 2026 (ED) : la tâche qui n'indexait pas « en 60 s »

`daemon_host::taches::tests::la_base_principale_n_est_jamais_ecrite_par_la_tache` attendait que `usages` trouve
`main.rs`, en interrogeant toutes les 200 ms, et abandonnait après 60 s. Sous la charge de la lib entière, l'index
de la tâche prenait plus. Il attend maintenant **le repère** : la dernière ligne du journal d'index (terminée,
échouée ou arrêtée), qui est le contrat du module. Il lit ensuite `usages` une seule fois, sur un index fini. Sa
seule borne est une limite de sûreté de 600 s, qui dit ses secondes quand elle abandonne.

**Pas de rouge déterministe** pour ce changement : il faudrait ralentir l'index de plus d'une minute. Le témoin passe
seul en 2 s ; le juge est la lib entière sous charge, chez le pousseur.

**Restent** les autres lignes du tableau.


## Occurrence P0 r4 du 3 décembre, 09:37 : page rendue, attente modèle/flux

Relevé de t0w3r-main à la demande de Lucie, sans nouveau run :
`daemon_host::chat::tests::le_chat_se_mene_et_s_arrete_dans_la_page` est le seul rouge
sur 117 témoins navigateur de `4dfbd27d20` (base b0ca44922d, moteur 2589c50f6).
La condition #model attendu ET #lien « flux : ouvert » reste fausse en 20s de calme.
Cette fois la vue est RENDUE, document complete, app.js et chat à 200, en_vol=[] et
erreurs=[]. Les valeurs exactes de chaque terme DOM/état worker ne sont pas relevées.
Ce n'est donc pas la signature des tickets fermés de page vide/app.js absent,
ni une preuve de retour du tour lent ou de la relecture tardive. Cause fine non établie.

Le pousseur a obtenu trois verts isolés sur le même commit (17,40 / 17,41 / 17,40s),
a conservé P0 en file à 09:38:53 puis repris automatiquement avec magasin à 09:39.
Ces verts n'effacent pas le brut et ne prouvent pas à eux seuls une cause de charge.
Aucun rejeu manuel, changement de délai ni correction UI demandé ou exécuté ici.

Preuves et suivi courant : [rapport P0 existant](../../t0w3r/02-12-2026/09-preuves-et-depot-systemdreadnode.md).
Archive PC `~/.cache/rag3weaver-build/archives/t0w3r-p0-r4-browser-20261203-093702/`,
29 fichiers vérifiés par SHA256SUMS : passe entière terminée, trois relances automatiques,
sorties et instantanés pusher. Le lot P0 et sa tête restent inchangés.

Le présent ticket conserve son périmètre ED. Le [recoupement déjà documenté par recherche](../../rag3weaver-archi/tickets/2026-11-23-le-champ-de-saisie-n-a-parfois-pas-le-focus-a-l-ouverture.md)
nomme recherche porteur du témoin et ED en appui main/host/worker ; ce relevé leur est
rattaché au titre de ces rôles, sans attribuer à leur ancien défaut une identité causale
non prouvée. La prochaine preuve discriminante relève séparément #model, #lien et les
transitions du flux dans leur diagnostic ; aucune expérience nouvelle n'est lancée ici.
