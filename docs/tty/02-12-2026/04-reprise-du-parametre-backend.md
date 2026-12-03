# Reprise source A2 sur le nouveau parent fichiers

## Consigne et dépendance

Lucie demande de conserver les preuves de `created-backend-param`, rendu le
2 décembre23:10:51 par propagation du conflit de `ed-create-backend-files`, et
d'attendre le nouveau pin ED avant reprise. Queue/log/landed relus à luciepc :
le parent butait sur create_backend_tests.rs ; aucune assertion propre au fils
n'a été jouée ni déclarée rouge par ce retour. Les anciens journaux et branches
ne sont ni modifiés, ni effacés, ni redéposés.

ED transmet ensuite le pin SOURCE
**c5b2c5f86cd1be66be2632517a599f8f8d0c73a7**, branche `ed-create-backend-files-2`,
base d3ccdd055bb8f5c5225cdbff2cbb95eebbca308b, en autorisant la préparation du
fils sur une branche neuve. Qualification du parent4contrats/F8 encore annoncée
EN COURS, aucun ID parent accepté transmis. Cette préparation n'est donc ni une
qualification du fils ni un dépôt au pousseur.

## Branche préparée et contrôles source

Worktree d'écriture tty : `~/git_workspaces/tty/20-11-2026-index-pas-pret`.
Nouvelle branche : **cx-created-backend-param-2**.
Ticket publié AVANT les reposes :
`docs/tty/tickets/2026-12-02-reposer-le-parametre-des-backends-crees-sur-le-parent-fichiers.md`,
commit1be0c6856294c945514f95b996966c6f1c7597f3. Il relie le ticket ED du parent.

| Historique conservé | Repose poussée sur le parent neuf | Sens |
|---|---|---|
| 81c2cadb4c4f26148501edf1349c7eb99a1bc847 | 5b28f5d818ced9f8eb7277012f6dec332e9dd9a8 | témoin historique et helpers refusants prépubliés |
| c519284dccd221554d74df6d488d233b2d961daa | a2b978156b11837ac37a84575fa5ad4f9864ba87 | corps historique et raccords call/call_in |

Chaque commit poussé aussitôt, sans force ni rebase des branches historiques.
Le seul conflit de repose était dans docs/nouveautes.md : nouvelles entrées
master et entrée A2 toutes conservées, aucun choix ours/theirs du fichier entier.
Pas de conflit de code. Les fichiers created_backend_tools.rs et son témoin
sont BYTEidentiques au corps historique c519. create_backend_tests.rs ne porte
aucun diff par rapport au parent c5b : contrats donnees et fichiers préservés.
L'inclusion du module et le cfg du témoin ont été relus après application.

## Réserve nouvelle, avant toute qualification

Le parent actuel porte `Etanche::call_with`. Le vrai agent appelle cette entrée,
mais le corps historique A2 ne raccorde les backends créés que par `call` et
`call_in`. Le témoin historique appelle directement le helper et ne prouve pas
cette nouvelle entrée. La compatibilité textuelle ne vaut donc pas une preuve
d'accessibilité complète depuis l'agent.

Réserve consignée dans le ticket AVANT transmission : prépublier un témoin du
vrai chemin call_with, rouge sur SHA figé avant tout correctif, préserver le
contexte d'invocation et le refus des backends que la tâche n'a pas créés.
Pas de réparation spéculative du corps historique ni de vert emprunté.

## Reprendre

**Aucun calcul, import, test, F8 ou dépôt du fils lancé pour cette préparation.**
Pas de slot demandé, aucun worktree/target de passe modifié, aucun service touché.
Les preuves rouges historiques restent historiques ; aucun nouveau rouge ou vert
n'est revendiqué pour5b28/a2b978. Dailycap, FD et ed-launch-pieces restent séparés.

Attendre le SHA parent qualifié et son ID de dépôt accepté fournis par ED.
Vérifier ensuite sa présence et sa tête dans queue/log/landed ; si le pin source
change, préparer un nouveau nom de branche plutôt que forcer celle-ci. Qualifier
le témoin historique et le raccord call_with selon le ticket, garder les RAW
avant tout rejeu, F8 sur tête propre et e2e_tty selon la recette historique.
Seulement ensuite déposer un nouvel ID A2 avec ce vrai parent, jamais l'ancien
ed-create-backend-files. Pas de PR fusionnée/atterrissage revendiqués ici.
