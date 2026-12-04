# Passation nect4r-2 — 4 décembre 2026

Pause demandée par Lucie ; reprise prévue le 5 décembre au matin. Travail exclusivement sur luciepc.
Aucun nouveau travail produit, build, essai ou appel payant pendant cette sauvegarde.

## Réalisé depuis la précédente passation

Aucun changement produit depuis la clôture du raccord paliers/Money. Le 3 décembre, vérification en lecture seule :
PR nect4r 37 confirmée fusionnée, ticket clos présent sur origin/master, aucun ticket ouvert nect4r-2.
État local conservé dans `~/.cache/rag3weaver-build/nect4r-2-tiers-money-logs/reprise-2026-12-03.txt`.
Le 4 décembre, vérification des worktrees propres, des SHA distants et des verrous ; cette passation est le seul nouveau lot.

Le raccord livré reste nect4r PR 37, fusion `729dfeb1132b401a5543b27a5d4d94596011433a` : pin rag3weaver,
paliers ordinaires LiteLLM, Tariff::rates sur le prompt complet, Money scale 6 à arrondi supérieur unique,
validation stricte des tables et diff hebdomadaire des paliers. Pin coordonné avec Embarquement :
`364a49362e3ab019ad8336fbcdb1045600192d48`.

## Tests réellement exécutés et limites

Aucun test ni build exécuté le 3 ou le 4 décembre par cette session. Ne pas présenter ces vérifications comme une nouvelle qualification.
Preuves antérieures : témoins poussés rouges `ac7e7e8`, puis `f9f5887` ; suite complète locale verte (89 tests avant
les deux témoins complémentaires), puis six témoins paliers/monnaie verts, aucun ignoré.
CI privée verte sur `224e4eaaec9ed97dc5c5f01314a9063254e71630`, run `46970344965`, jobs test et console,
y compris les tests Rust avec console embarquée. Aucun déploiement ni appel fournisseur réel.
Les variantes de classe de service et durée de cache ne sont pas assimilées aux paliers ordinaires.
Cette qualification ne couvre pas les modifications ultérieures des autres propriétaires.

## Ticket, WIP et dépendances

Ticket terminé : `docs/tickets/closed/2026-12-02-integrer-les-paliers-et-money-dans-nect4r.md`.
Suivi documentaire intégré par PR rag3db 1180, commit posé `6f6bb0c93ff1f960b5427b43c69680dc99d02bbc`.
Aucun WIP produit de cette session. La suite historique des sessions des appels dépend des lots 3/5
(données tenant, journal et réservation) d’Embarquement ; leur disponibilité doit être redemandée au propriétaire,
pas déduite de l’ancien rapport. L’arbitrage devise Tenant/Key n’a pas été trouvé dans les contrats relus le 2 décembre :
aucun défaut EUR/USD/provider ne peut être déduit du pin. Ce sujet a été signalé à Arbre pour le ticket lot 3 d’Embarquement.
La tâche hebdomadaire des prix et les autres opérations réservées à Lucie restent à sa décision.

## Reprendre sur luciepc

- Dépôt nect4r : `/home/lucied/git_workspaces/nect4r` ; ne pas changer son arbre principal.
- Worktree raccord : `/home/lucied/git_workspaces/nect4r-2/2026-12-02-tiers-money`.
  Branche `nect4r-2/02-12-2026-tiers-money`, HEAD et SHA distant vérifiés le 4 décembre :
  `224e4eaaec9ed97dc5c5f01314a9063254e71630`, arbre propre.
- Ancien worktree paliers rag3db : `/home/lucied/git_workspaces/nect4r-2/2026-12-02-tariff-tiers`.
  Branche `nect4r-2/02-12-2026-tariff-tiers-3`, HEAD `e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8`, arbre propre.
  Ce lot est déjà intégré (PR 1173) : ne pas le redéposer.
- Branche de clôture documentaire distante vérifiée : `nect4r-2/02-12-2026-integration-status`,
  `b11b830c3640d74610278b2391f57ade9e14c76c`.
- Worktree de cette passation : `/home/lucied/git_workspaces/nect4r-2/2026-12-04-passation`,
  branche `nect4r-2/04-12-2026-passation`. Son SHA final se lit par `git log -1` et `git ls-remote origin`.
- Target nect4r conservé : `/home/lucied/.cache/rag3weaver-build/target-nect4r-2-tiers-money`.
- Ancien target paliers : `/home/lucied/.cache/rag3weaver-build/target-nect4r-2-rag3db`.

## Preuves locales et sauvegarde

À conserver sur PC : `/home/lucied/.cache/rag3weaver-build/nect4r-2-tiers-money-logs/` :
`red.log`, `red-diff.log`, `pin.log`, `green.log`, `money.log`, `ci.log`, `pr-body.md`, `reprise-2026-12-03.txt`.
Ancienne attestation paliers : `/home/lucied/.cache/rag3weaver-build/nect4r-2-tiers-cf.log`.
Aucun secret, vidéo, target ou contenu privé n’est ajouté au lot documentaire. Aucun fichier ni worktree supprimé.
Aucun changement publiable restant dans les deux worktrees produit contrôlés. Les preuves hors Git sont les restes
locaux intentionnels sur PC ; aucune copie vers tablette. Le worktree documentaire antérieur sur tablette reste
conservé et n’est pas utilisé pour cette passation.

## Commandes, verrous et première action utile

Aucune commande longue de cette session encore active. Au contrôle du 4 décembre, `poste --qui` indique
poste libre, zéro lourd et aucune mesure ; aucun verrou de cette session à libérer.

À la reprise autorisée, lire cette passation et le ticket clos, puis vérifier auprès d’Embarquement les dépendances
3/5 et le ticket précis de la suite des sessions. S’il n’y a pas de travail disponible attribué à nect4r-2,
consigner l’attente ; ne pas rejouer la passe du raccord déjà fusionné.
Cette branche est seulement poussée : aucune fusion, aucun dépôt en file pour la sauvegarde du 4 décembre.
