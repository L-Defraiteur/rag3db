# Lire les tickets du tableau de projet par les outils agent

- **État** : en cours — inspection et témoin d’accès, aucune qualification de démo
- **Famille** : produit
- **Gravité** : blocage de la démo interne « Qu’est-ce qui est prêt à être déployé ? » si le tableau reste inaccessible aux agents
- **Atteignable en service** : à établir depuis le catalogue et les appels réels de l’agent
- **Touche rag3weaver** : oui, tickets.rs, daemon_host/board.rs et interfaces des outils
- **Pour** : Banc ; raccord partagé à coordonner avec Archi/ED
- **Signalé par** : demande directe de Lucie, 3 décembre 2026

## Mission

Prouver d’abord qu’un agent voit des outils de lecture du tableau de son projet, liste/interroge les tickets, en ouvre un et relit son état après une modification contrôlée du tableau jetable. Aucun grep du dépôt, chemin de ticket, résumé ni statut prédigéré fourni par le juge. Aucun second registre. Agents en lecture seule ; seule la commande de contrôle du témoin modifie la copie jetable.

Ensuite : snapshot fidèle, daté, sans secrets de vrais tickets et de leurs preuves/références comme données du board jetable. La demande contient seulement question et périmètre. L’équipe distingue prêt pour la cible, déjà déployé, bloqué et preuve insuffisante ; chaque motif cite ticket, tests, dépendances, intégration et preuve externe de pose. Cas candidat : P0 SystemdReadNode PR1231 clos, portée de pose à relire dans son ticket. Oracle distinct côté juge. Aucun déploiement ni mutation des sources. Parcours scripté complet et film HD lisible avant tout paiement.

## État initial et frontières

Base propre origin/master10ef90e2bb174169b2d7447e7fd25f4c06f2eb1b ; worktree privé banc/03-12-2026-lecture-board. Le lecteur canonique tickets::open_tickets et GET /ide/board existent. Leur appel par le juge ou la présence de cartes UI ne prouvent pas leur accessibilité agent.

Archi confirme aucune réservation tickets.rs/board.rs ; TTY confirme que sa preuve concession utilisait edit_file/read_file côté agent et open_tickets/board côté juge, aucun outil board agent qualifié. Concession, live/routage Archi et anciennes prises A17 préservés. Ni GPU, service partagé, 7991, authentification ni modèle payant.

## Critères de fin

Catalogue visible et appels réels de liste/recherche/ouverture/relecture ; mutation jetable observée sans cache périmé ; refus hors projet et absence de mutation via outils ; mêmes sources board/UI et agent. Si raccord manquant : témoin rouge causal acquis avant correctif, propriétaire coordonné et raccord minimal qualifié. Puis scénario métier scripté et oracle séparé, film HD, preuves/limites et rapport daté. Un premier blocage prouvé reste ouvert.
