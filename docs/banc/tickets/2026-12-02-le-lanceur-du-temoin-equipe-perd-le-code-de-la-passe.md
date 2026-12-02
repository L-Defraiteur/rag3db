# Le lanceur du témoin équipe perd le code de la passe

- **État** : ouvert, constaté à la reprise du 2 décembre 2026
- **Famille** : produit
- **Gravité** : réponse fausse ; un appelant peut voir rc0 après un témoin rouge
- **Atteignable en service** : non, harnais de validation du banc à luciepc
- **Touche rag3weaver** : oui, qualification du témoin équipe par le script privé temoin-equipe.sh
- **Pour** : banc
- **Signalé par** : lecture du lanceur avant le rejeu, reprise du rapport banc du 2 décembre

## Constat

Le fichier ~/.cache/rag3weaver-build/temoin-equipe.sh de luciepc utilise set -u, puis joue Cargo dans un sous-shell redirigé. Après ce sous-shell, il affiche code=$?, lance grep/head/cut puis echo FIN. Il ne rend jamais le code mémorisé par exit : un rc101 du test est visible dans le texte mais l'appelant obtient normalement le rc0 du dernier echo. Constat de code, pas nouvelle exécution du lanceur défectueux.

Il fait aussi checkout --force dans son ancien worktree sans vérifier préalablement son état. Ne pas l'utiliser pour reprendre un lot potentiellement modifié.

## Mesure de reprise et fin attendue

La reprise utilise un worktree de sonde neuf et propre, aucun checkout forcé, un journal propre et le superviseur qui rend réellement le code de sa commande. Le code est conservé séparément ; aucune lecture de rc0 seul ne remplace running1test/result/verdict.

Pour fermer : version de lanceur entretenue et testée rouge puis vert sur un processus inoffensif rendant un code non nul, propagation identique jusqu'à l'appelant, contrôle dirty avant toute commutation et preuve que le worktree modifié reste intact. Pas de modification manuelle des copies de gardes du poste ; le présent ticket n'autorise aucun rejeu lourd supplémentaire.
