# Un témoin de création peut accepter une validation invalide

- **État** : ouvert — lecture du juge, correction distincte non engagée
- **Famille** : qualification
- **Gravité** : faux positif de validation de graphe possible
- **Atteignable en service** : non, témoin natif
- **Touche rag3weaver** : oui, daemon_host/create_backend_tests.rs
- **Pour** : everything declarative, reprise séparée à coordonner
- **Signalé par** : diagnostic des fixtures de lectures créées le 4 décembre

Le témoin a_backend_created_from_donnees_runs_and_declares_its_own_graphs
contrôle l'offre de run_graph/validate_graph puis accepte une réponse ne
contenant pas « not allowed ». Il n'exige pas valid=true ; un refus de syntaxe
ou de port satisfait donc cette condition. Son exemple DeclareEntityNode
emploie schema et e.report alors que le contrat actuel déclare declaration et
result. Les refus indépendants du nouveau lot lectures déclarées (paquets
created-declared-reads-20261204-green-v4/v5 sur PC) ont motivé ce recoupement.
Aucun rouge propre de CET ancien juge durci n'a encore été joué.

À reprendre séparément : publier d'abord l'assertion de validation positive,
voir son rouge, fournir une déclaration conforme aux ports/paramètres réels et
voir le vert. Garder l'offre publique et l'absence de permission élargie ; ne
pas convertir le contrôle en simple absence de texte d'erreur. Ce ticket ne
rouvre pas la preuve métier Banc ni ne transfère un ancien vert.
