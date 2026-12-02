# Reprise tty du 2 décembre au soir

Départ explicite de Lucie reçu après lecture sur origin/master de
`docs/orchestration/02-12-2026/03-passation-a-codex.md` et du rapport tty01,
sections « Reprendre », « Ce qui est en cours » et « Tickets ». Ce départ lève
la pause du rapport ; les coupons et recettes du 17 novembre ne sont pas repris.

## Dépendances et ressources vérifiées

Queue/log/landed du pousseur lus à luciepc : `listen-sees-one-or-the-other`
atterri sur40349ae6e695e0ff10b091af70c97faf25060839 et `template-donnees` sur
a021b3b0a0d39674aba845ccb9e466327bb3666e ; ces objets sont dans origin/master
de la reprise. A2 `created-backend-param` c519284dccd221554d74df6d488d233b2d961daa
reste en file, parent `ed-create-backend-files`, sans redépôt ni modification.
Le travail Qc n'en dépend pas. Aucun vérificateur verif.sh/verif-test.sh actif
au relevé initial ; les deux worktrees de passe/vérification étaient propres.
Le pousseur tourne, des rouges de trains ont déjà été isolés : pas de rejeu
aveugle ni d'intervention sur ses lots.

## Premier lot Qc : échéance sans réponse ni défaut

Ticket : `docs/tty/tickets/2026-12-02-une-question-expiree-sans-defaut-doit-etre-dite-perdue.md`.
Worktree d'écriture inchangé : `~/git_workspaces/tty/20-11-2026-index-pas-pret`,
branche neuve `cx-tty-question-expiry-lost`, base master
5985fe9e577cdfab56912eeca3bb048629c84c37. Témoin prépublié et poussé sur
05f95a9efbb3e77f419b009ab76fb4c102b68076, code produit non modifié avant rouge.

Le vrai graphe AskNode → ListenNode pose une question avec within=1s, sans
default ni réponse. Il vérifie la fin conservée « perdu », le rapport lost,
la raison d'expiration sans résultat inventé et le refus d'une réponse tardive.

Passe rouge sur SHA figé à luciepc, worktree
`~/git_workspaces/tty/21-11-2026-tty-card`, target conservé
`~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate`.
Journaux exclusifs :
`~/.cache/rag3weaver-build/journaux-tty/2026-12-02-question-expiry-lost-red-05f95/`.
POSTE_MEM_MAX=32G, poste cpu, timeout30m/KILL30s, CARGO_BUILD_JOBS=8,
RAG3DB_LIB lu dans lib-des-passes et copié dans lib.txt. Au premier relevé,
le témoin attend sa place CPU : journal vide, aucun résultat revendiqué.
Un seul essai, pas de lancement dans le worktree de vérification.

## Suite et décisions préservées

Après le rouge exact : correction de la fermeture par le minuteur et de la
lecture de cette fin par ListenNode ; témoin vert et régressions questions,
écoute, registre. Attestation check_features sur la tête propre, dépôt au
pousseur ; passe complète par lui, pas doublée par l'auteur. Vérifier la PR
fusionnée et le commit landed ancêtre d'origin/master avant de dire atterri.

Les questions perdues au redémarrage et la reprise durable des runs ont leur
ticket distinct : `docs/tty/tickets/2026-12-02-reprendre-les-runs-a-questions-apres-redemarrage.md`.
L'affichage des questions humaines dans « Depuis ta dernière visite » et le
témoin par vrai hôte restent la suite Qc du rapport01 ; aucun de ces points
n'est déclaré livré par le témoin d'expiration. Les véhicules, cellules et
terminal viennent après Qc. La règle SelectRecordsNode/relations et les gestes
réservés à Lucie restent en attente.
