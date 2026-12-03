# Lire les tickets du tableau de projet par les outils agent

- **État** : en cours — lecture racine qualifiée sur branche, accès délégué encore rouge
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


## Reprise après raccord391 — racine verte, frontière enfant rouge

[Rapport10](../03-12-2026/10-lecture-du-tableau-racine-et-frontiere-deleguee.md), source exécutée2a5b5c0153 composée avec391 figé, aucun filtre acteur/période nouveau importé. Vrai chat racine :24outils dont list/read tickets ; catalogue/liste1/0/0 (1.26s) et protocole complet1/0/0 (4.15s), Commonvalidation-j6hj79bsVERT/code0/restes[]/nettoyé. IDs issus des listes, ouverture exacte, mêmeID relu après mutationcopie, closedP0/all explicites, ID réellement listé dans autreprojet de mêmebasename/lien sortant/overrides/écriture refusés.11générations/11reçus, modèlesdoubles seulement.

Refuscompilationharnais3f corrigée4 ; protocolee4 arrêté légitimement surdeux erreursidentiques, corrigé endeuxtours sansdésactivergarde. Tousrougesconservés. Véritableadaptateur délégué mêmebase :0/1/0,0.91s, Commonvalidation-kyyr11miROUGE101/nettoyé,catalogue[],reçu unexposed tool list_tickets. Traceoutcomeok/statusfinished nequalifientpaslecture. Archi confirmecausecomposition BackendToolsbrut10ef sansfaçade ; coordinationpinEDcompatible encours, pasrégressionEDprouvée ni adaptateurad hoc Banc.

Premierblocageactuel=lectureboarddansfrontièredéléguée. Scénario/enfant/IDE/film métierrestentàqualifier aprèsraccord ; aucunverdictdéploiement ni nouveaupaiement. ConcessionTTYpréservée. Quatrearchives supplémentaires51piècesdeuxpostes0écart, index6ea150ccd05ae7b92b626cbd5314550f9dbc6509edcaa9c31ec76964a3b5f7e7 ; manifeste racine49e39045effe90a7a819d7b9d15192705b2f91b47b859edc70ad5069ee852ff8, enfantfe9e28d4d5f4aabc636664fae869580409338aceebfd28c5ef81299471307be5.
