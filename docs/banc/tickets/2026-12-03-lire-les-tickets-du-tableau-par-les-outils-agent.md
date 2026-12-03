# Lire les tickets du tableau de projet par les outils agent

- **État** : en cours — blocage agent prouvé, catalogue et appel de lecture du tableau absents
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


## Premier blocage prouvé — 3 décembre

[Rapport09](../03-12-2026/09-acces-agent-au-tableau-du-projet.md). Vrai chat_turn sur sourcea3599b24d9,22outils réellement reçus par le double ; list_tickets{} retourne {error:unexposed tool list_tickets}. Rouge0/1/0,0.92s, Commonvalidation-8m9iuxx4ROUGE101/restes[]/nettoyé. Boardhost évolue après mutationcontrôlée de sa copie, mais ouverture/relectureagent NONATTEINTES. Refuspréalable02cd du manifesteRO+edit_file conservé et corrigé par retraitcapacités, pasrelâchementRO.

Archi disponible pourrevuecontrat/raccordminimal ; scénario/testsBanc. Liste/recherche+lectureID sous autoritébackend/rootcapturés, aucunboardglobal niIDrésoluparbasename, aucuneécriture ni grep. Prévoirexplicitement consultationdesclos depuislemêmelecteur : P0PR1231clos horsboardopen, pasdeverdictpose déduit. Nomslist_tickets/read_ticket proposés, pasAPIproduitannoncée. AttributionfichiersruntimeàfixeravecArchi avantdiffpartagé.

Deuxarchives26piècesPC/tablette0écart : manifestb74c241ef9a279dd9457e7584747d8cd71446dfff47921982112d3d740735a3c et99678844f4982cff5e90ba46abc4f26060e4dd5addfba91ab7f45096062a02bf, cheminsrapport09. Aucunappelpayé/filmmétier encore ; A17etconcessionpréservés. Suite aprèsraccord : compléterouverture/relecture/négatifs, puis métierpreuves/oraclejuge etvraiIDEHD ; actuelgatecataloguenesuffitpasàclorelamission.

## Répartition confirmée avec Archi

Archi confirme prendre la préparation du raccord runtime lecture/autorité : module neuf `daemon_host/ticket_tools.rs`, primitive commune `tickets.rs`, points potentiels `chat.rs`, `teammate_tools.rs`, `agent_adapters.rs` après vérification des réservations ED. Banc garde `board_agent_read_tests.rs`, le scénario et le film ; aucun diff concurrent de ces interfaces.

Contrat proposé confirmé : `list_tickets` avec filtre explicite `open/closed/all` (défaut open), `read_ticket(id retourné)`, contenu exact sans statut « déployé » inféré, autorité root capturée et confinement canonique. Fermés consultables sur demande explicite ; pas de second registre ni mutation. Avant tout vert : liste→ID→ouverture, barrière de mutation→lecture fraîche, closed explicite, refus autre projet/traversal/symlink, absence d’outil d’écriture. Aucun runtime encore publié au moment de cet accord ; Banc reprend sur le pin/interface qualifié communiqué par Archi.
