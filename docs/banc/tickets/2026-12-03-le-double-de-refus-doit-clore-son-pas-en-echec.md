# Le double de refus doit clore son pas en échec

- **État** : ouvert
- **Famille** : produit
- **Gravité** : cohérence du témoin de refus, pas un défaut constaté du parcours réel A17
- **Atteignable en service** : non, réponse du double local de banc
- **Touche rag3weaver** : oui, fixture two_agent_ide_tests
- **Pour** : banc
- **Signalé par** : inspection source pendant le bilan A17 réel, 3 décembre 2026

## Constat

Dans `two_agent_ide_tests.rs::orchestrator`, la branche sans retour d’analyste dit « aucun résultat n’est qualifié » mais construit encore `step_done(succeeded=true)`. Le témoin de refus de budget vérifie zéro appel enfant, absence de rapport et message d’échec, sans vérifier ce booléen. La réussite du contrôle de garde ne constitue donc pas une clôture métier honnête de la tâche de cette ancienne fixture.

Ce double est le modèle scripté, pas un juge autorisé à changer l’état du produit. Le corriger dans sa réponse, jamais en réécrivant la boîte ou le journal après coup. Ne pas prêter cette inconsistance au premier essai réel : le vrai modèle a livré A17 et déclaré sa réussite, preuves indépendantes du rapport07.

## Travail attendu et fin

Acquérir un rouge exigeant l’échec explicite du pas dans boîte/journal lorsque le budget enfant refuse, tout en préservant zéro appel enfant, zéro rapport, film et retour lisible. Faire déclarer l’échec par le double lui-même ; garder la réussite dans le parcours qui livre effectivement le rapport. Requalifier ces deux parcours sans modèle réel. Le parcours concession strict de TTY reste distinct et ne doit pas hériter de ce faux succès.
