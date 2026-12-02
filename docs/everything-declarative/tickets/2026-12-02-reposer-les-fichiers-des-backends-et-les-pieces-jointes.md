# Reposer le parent fichiers de backend et ses descendants compatibles

- **État** : en cours, reprise le 2 décembre après refus de repose.
- **Famille** : produit
- **Gravité** : blocage de livraison ; le parent rendu empêche les deux descendants.
- **Atteignable en service** : non pour ce conflit Git ; fonctions de création et pièces jointes destinées au service.
- **Touche rag3weaver** : oui, daemon_host/create_backend_tests.rs et parcours create_backend/Lancer.
- **Pour** : everything declarative ; coordination TTY pour created-backend-param.
- **Signalé par** : pousseur23:10:51 et demande Lucie du 2 décembre.

Refus indépendant du rouge FD : ed-create-backend-files ce9940370e ne se repose
pas sur masterd3ccdd055bb8f5c5225cdbff2cbb95eebbca308b dans create_backend_tests.rs.
Le nouveau contrat master vérifie que donnees déclare/joue ses propres graphes ;
le contrat ED vérifie la copie des fichiers de l'arbre et les refus avant création.
Les deux doivent rester présents, avec les anciens tests de création/limite.

Branches distantes historiques intactes. Reprise parent sous nom neuf
ed-create-backend-files-2 depuis master frais, puis qualification des contrats
et F8 exact avant dépôt. Rouges fonctionnels historiques a1cfed7c96 et82cdda5107
conservés, pas de rouge de test inventé à partir d'un conflit Git.

Ordre : parent fichiers qualifié/déposé, puis ed-launch-pieces sur ce parent ;
TTY reçoit son SHA compatible pour reprendre created-backend-param sur sa propre
branche neuve. Deux descendants rendus par propagation, pas condamnés par une
assertion propre. ed-daily-cap suit sa bissection/passe indépendamment : aucune
modification de sa ligne de file, aucun rejeu manuel lié au FD ici.

Fin : témoins copie/refus et donnees verts sans skip ; attestation F8 sur chaque
tête déposée, pièces jointes et suite requise de leur diff ; dépôts parents explicites,
PR fusionnées et contrôle d'ancêtre avant fermeture. Pas de pose de service ni
modification des budgets, clés ou données de l'hôte vivant.
