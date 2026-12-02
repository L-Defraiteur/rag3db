# Qc : expiration sans défaut, rouge puis vert et lot déposé

## Reprise et dépendances

Départ explicite de Lucie le 2 décembre. Lus sur origin/master : passation
`docs/orchestration/02-12-2026/03-passation-a-codex.md`, rapport tty01 du même
jour, sections « Reprendre », « Tickets » et « Ce qui est en cours ». Premier
travail disponible : Qc, question expirée sans réponse ni défaut dite perdue.

Queue/log/landed à luciepc vérifiés, sans les réordonner :

- `listen-sees-one-or-the-other` :40349ae6e695e0ff10b091af70c97faf25060839,
  ancêtre d'origin/master ;
- `template-donnees` :a021b3b0a0d39674aba845ccb9e466327bb3666e, ancêtre
  d'origin/master ; PR1158 MERGED, mergeCommit79a16e1a68d750b1875ccb175c5a9c108adfc8cb ;
- rapport tty :PR1134 MERGED,57f1b307e211a49d96e67e47e10ecbff80f92b23,
  également ancêtre d'origin/master ;
- A2 `created-backend-param` c519284dccd221554d74df6d488d233b2d961daa
  toujours en file derrière ED `ed-create-backend-files` au relevé initial ;
  Qc n'en dépend pas. Aucun de ces lots n'a été redéposé par tty.

## Lot et contrat

Branche figée : `cx-tty-question-expiry-lost`, tête
**9a0ca0fd1aec282dcffa801a3a1e87f0d5c542ba**, poussée aussitôt et restée inchangée
au dépôt. Worktree d'écriture :
`~/git_workspaces/tty/20-11-2026-index-pas-pret`, tablette. Base du lot :
5985fe9e577cdfab56912eeca3bb048629c84c37. La présente preuve est un lot docs
séparé afin de préserver le SHA validé et son attestation.

Ticket du lot (dans cette branche, en attente d'atterrissage) :
`docs/tty/tickets/2026-12-02-une-question-expiree-sans-defaut-doit-etre-dite-perdue.md`.
Le minuteur garde une fin `statut: perdu` lorsqu'il n'a reçu ni réponse ni défaut ;
`ListenNode.errors` la rend avec `kind: lost` et la raison de l'échéance. Ni valeur
de réponse ni défaut inventé. Les refus qui empêchent de poser la question, les
annulations et les défauts appliqués conservent leurs sémantiques distinctes.
README anglais, schéma AskNode et nouveautés accompagnent le changement.

## Preuves réelles, sur SHA figés

Témoin inchangé entre rouge et correctif :
`dataflow::ask_node::tests::an_expired_question_without_a_default_is_kept_and_reported_as_lost`.
Il joue le vrai graphe AskNode → ListenNode avec une boîte, within=1s, sans réponse
ni défaut, vérifie la fin conservée, le rapport perdu, sa raison et le refus tardif.

| Source | Exécution | Résultat lu |
|---|---|---|
| 05f95a9efbb3e77f419b009ab76fb4c102b68076 | témoin seul avant correction | 0PASS/1FAIL/0ignored,1,08s : statut « échoué » au lieu de « perdu » |
| 9a0ca0fd1aec282dcffa801a3a1e87f0d5c542ba | dataflow::ask_node::tests | 7PASS/0FAIL/0ignored,2,06s, dont le témoin nommé |
| même tête | dataflow::listen_node::tests | 14PASS/0FAIL/0ignored,88,76s |
| même tête propre | scripts/check_features.sh | CHECK_FEATURES VERT 8/8 |

Pas de rejeu aveugle : le rouge nomme précisément la classification fautive,
conservée avant correction. Les refus affichés par les témoins négatifs de
`test_etat_suite_e2e.sh` sont attendus ; cette garde a conclu ETAT_SUITE_E2E VERT.
Les huit jeux de compilation ont tous leur verdict VERT, pas un échec masqué.
Pas de passe complète d'auteur : elle revient au pousseur. La table
`tools/poste/required_suites.txt` ne demande aucune suite supplémentaire pour ces
chemins (la crate tty elle-même n'est pas modifiée).

Toutes les validations à luciepc sous poste cpu, POSTE_MEM_MAX=32G,
CARGO_BUILD_JOBS=8, timeout du rouge30m/KILL30s, du groupe vert55m/KILL30s.
Target conservé : `~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate`,
worktree de passe `~/git_workspaces/tty/21-11-2026-tty-card` ; aucun lancement
dans le worktree de vérification. La file CPU a été attendue normalement.
Lib complète épinglée, identique au rouge et au vert :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.

Archives exclusives à luciepc, sous `~/.cache/rag3weaver-build/journaux-tty/` :

- `2026-12-02-question-expiry-lost-red-05f95/` : source.txt/lib.txt/rc.txt,
  witness.log, e2e-full.log et charge.tsv copiés avant le vert ; SHA witness.log
  `a432851375d5aa404184da9d6f449a448446503a2fcda7bd8004769df55f55fd` ;
- `2026-12-02-question-expiry-lost-green-9a0ca/` : source.txt/lib.txt,
  ask_node.log SHA `b7c1149ba704b7092022fe3289cfea1719352bf84d6bae5da7a158dfb6c3bda8`,
  listen_node.log SHA `01c73c26dd1cefe8ec84d09cb9732e7f5c4592cda1bbc88e198d0b137d97274a`,
  attest.log SHA `34a9bac4696c5e8eb4bd675e86fc16700c15343f9a33eb39380bf056ed008b03`,
  et un journal par jeu sous features/.

Portées conservées : rouge `validation-w6hl901p`, questions vertes
`validation-mpyglbsq`, écoute verte `validation-hqnstf9t`, dans
`~/.cache/rag3weaver-build/validations/`. Ces preuves sont celles de luciepc ;
aucune seconde copie distante n'est revendiquée.

## Dépôt et Reprendre

Le pousseur a accepté **tty-question-expiry-lost** le 2 décembre à20:50:42,
kind rust, tête9a0ca0fd1aec282dcffa801a3a1e87f0d5c542ba, témoin nommé,
suite lib, extra_suites=-, parent=-, auteur tty ; attestation propre8/8 conservée.
Au dépôt :20lots en file. **Déposé ne veut pas dire atterri** ; pas de PR fusionnée
ni de commit landed revendiqués pour ce lot. Le ticket reste ouvert jusqu'à
vérification de la passe du pousseur, de sa PR et de l'ancêtre sur origin/master.

Le worktree de passe est propre, détaché sur9a0ca0fd1aec282dcffa801a3a1e87f0d5c542ba ;
la commande de validation a terminé rc0. Aucun autre essai en fond tty, aucun
nettoyage de target/worktree, aucune intervention sur les services de Lucie.

Prochain contrôle : queue/log/landed et la boîte tty du pousseur ; diagnostiquer
un éventuel rouge avant toute relance, conserver ses journaux, ne pas déplacer
les autres lots. Après l'atterrissage, fermer le ticket avec son vrai SHA landed.
La suite Qc « perdu au redémarrage/reprise durable » est consignée séparément
dans `docs/tty/tickets/2026-12-02-reprendre-les-runs-a-questions-apres-redemarrage.md`
du lot. Questions humaines dans « Depuis ta dernière visite » et témoin par vrai
hôte restent à faire ; véhicules/cellules/terminal viennent ensuite. La décision
SelectRecordsNode/relations et les gestes réservés à Lucie restent en attente.
