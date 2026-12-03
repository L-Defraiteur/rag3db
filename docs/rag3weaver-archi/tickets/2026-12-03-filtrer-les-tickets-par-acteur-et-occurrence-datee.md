# Filtrer les tickets par acteur et occurrence datée

- **État** : ouvert — création, colonnes et recherche qualifiées séparément ; acteurs/historique et parcours Banc restants
- **Famille** : produit
- **Gravité** : réponse fausse si identité, auteur, affectation ou date sont inférés de la prose
- **Atteignable en service** : non pour l’extension non intégrée ; création qualifiée en isolation, filtres acteurs/histoire absents
- **Touche rag3weaver** : oui, list_tickets et contrat des sources de tickets
- **Pour** : Archi (lecture/filtres), ED (coordination persistance acteurs/événements), Banc (parcours agent)
- **Signalé par** : Lucie, extension du mandat board le 3 décembre 2026
- **Ouvert le** : 2026-12-03

## Parent, branche et sources figées

Suite du ticket Banc `docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md` (rapport/ticket au SHA `ccb25c8c07`). Premier raccord figé `391aa573efacf094cc6c687de81c4cf67cad2797`, 12CPU/F9 9/9 : ne pas lui attribuer cette extension. Nouvelle branche `cx-archi-ticket-filters-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-ticket-filters`, issue du seul source initial. Pas de mutation du lot initial, de la file ou de service partagé.

## Inventaire relu avant code

- `templates/tickets/tickets.json` + `tickets::TicketTable` : en-tête canonique, `Pour` et `Ouvert le` facultatifs. `docs/tickets/README.md` définit Pour comme porteur/session attendue, Signalé par comme origine du signalement. Ni l'un ni l'autre n'est l'identité authentifiée d'un créateur. Pas d'historique d'affectation dans cette table.
- `tickets::all_tickets`/`open_tickets` : état courant du Markdown et emplacement, pas journal de commentaires ni événements ticket. `Ouvert le` est une déclaration métier de date d'ouverture, pas un horodatage de commit ou de fichier. Formats anciens libres ; absence/ambiguïté restent inconnues. Le nom de fichier ne sert pas de repli dans cet incrément ; mtime jamais date métier.
- `TeammateFiles::append_with` : ligne durable id/at/from/kind/text, extras sans remplacement des champs propres. Identité parfois générique teammate/host ; agents de la ruche sous IDs agent:… et session:…, nom affiché distinct. `agents::contacts` dérive des échanges from/to ; cela ne prouve aucune mention dans un ticket.
- `JournalDesRuns`/EventBus : runs/acteurs/instants d'exécution, rétention bornée ; aucune relation canonique ticket→création/affectation/commentaire/mention repérée. Un appel edit_file, un auteur Git ou un nom dans une phrase ne prouve pas l'auteur métier d'un commentaire ni une mention structurée.
- `readers::Readers`, `by_format`, `date_cmp` : primitives déclarées de lecture/comparaison des dates à réutiliser ; vérifier la précision et la validité calendaire avant comparaison. Ne pas modifier le lecteur partagé sans nécessité.

## Contrat cible

Filtres AND combinables : contact mentionné, auteur de commentaire/intervention, créateur, assigné actuel ou passé, période explicitement qualifiée par création/affectation/commentaire/mention. Acteur identifié par ID canonique, pas homonymie de nom affiché. Une occurrence porte type, ticket scoped, id source, acteur, contact ou assigné selon rôle, date/précision/provenance ; historique et couverture connus séparés des valeurs. « Alice a parlé entre A et B » doit trouver UNE occurrence commentaire avec Alice ET sa date dans la période, pas un commentaire Alice ancien plus un commentaire Bob récent. Absence d'histoire ≠ preuve d'absence.

Pas de nouveau registre de faits inventé dans le lecteur. Coordonner avec ED la source déclarée et les points d'écriture authentifiés manquants avant tout raccord de persistance. Ne pas lire toutes les boîtes de l'hôte pour tenter une association par mots.

## Incréments et critères de fin

1. Date de création déclarée : filtre creation au jour, bornes inclusives qualifiées, combinable avec state/query. Source exclusivement Ouvert le reconnu ; résultat inconnu séparé, avec raison et provenance. Arguments invalides/qualificatifs absents refusés. Rouge publié puis vert exact, anciennes régressions conservées.
2. Identités et source d'occurrences : accord ED sur IDs, couverture, création/affectation/commentaire/mention ; pas de déduction des champs/prose/Git/mtime. À implémenter après contrat canonique disponible.
3. Filtres personnes : mentions, commentaires/interventions, créateur, assigné courant/historique. Toujours distinguer inconnu, non-correspondance prouvée et correspondance sourcée. NON IMPLÉMENTÉS à l'ouverture du ticket.
4. Personne+période : contre-exemple deux auteurs/deux dates et même acteur hors période ; AND de rôles distincts permis, contraintes d'un même rôle corrélées dans l'occurrence. NON IMPLÉMENTÉ à l'ouverture.
5. Banc : vrai catalogue/list_tickets, filtres combinés, ancien ticket inconnu, ouverture des sources et refus hors projet ; aucun modèle payé pour qualification.

Le ticket reste ouvert pour toutes les capacités non livrées ; le premier incrément n'est pas la livraison complète. Remettre contrat/tête et limites au Banc à chaque livraison.

## Inventaire mesuré et premier rouge

Relevé lecture seule au SHA `af368ebc35` via `check_tickets.entete`/classement canonique, chemins suivis Git : 956 tickets ; 803 sans Ouvert le, 152 valeurs libres, 1 ISO complet. Pour présent 644 fois, Signalé par 413 fois ; aucun champ d’en-tête auteur/créateur/mention/affectation/commentaire trouvé par cette recherche bornée. Aucun de ces compteurs ne donne une identité ou un événement métier.

ED confirme RO : Tache.agent_key/agent_key_of_backend est la clé durable agent, distincte du nom ; Directory.Owner est éphémère, MemoryTurn.author ne désigne pas un créateur de ticket. Mailbox at est la date du message, pas une date métier ticket. Aucun lien canonique Ticket↔occurrence trouvé. Frontière convenue : pas de nouveau journal avant contrat, futur filtre corrélé EXISTS occurrence(actor ET date) ; pas deux EXISTS disjoints. Les IDs actuels des tickets (namespace racine:path) ne sont pas immuables sous git mv, à résoudre avant histoire durable.

Témoins source `af368ebc35b5d9b835cef9df85325c94bebfdb38` publiés avant exécution : 7 PASS / 5 FAIL / 0 ignored, 0,01 s ; filtres rejetés par l’API initiale, erreurs exactes conservées. Portée `validation-hbthrpbf` ROUGE101/restes[]/nettoyé ; pas un échec compilation. Correctif incrément 1 ensuite : uniquement dates de création déclarées, filtres AND, inconnus séparés et refus explicite unsupported_filter pour acteurs/histoire. Les formats libres français non reconnus par Readers restent inconnus dans cet incrément ; pas de parsing opportuniste.

Source `edc9401297` : première compilation du correctif refusée, arguments Readers::read inversés (kind/value). Portée `validation-y31vc0xl` ROUGE101/restes[]/nettoyé ; aucun nouveau test joué, pas un rouge fonctionnel de date. Correction de la signature et alignement du schéma (from ou to requis) publiés avant reprise.

Banc confirme les filtres NON préalables à la démo de disposition initiale : son source391 et son rouge enfant restent indépendants. Matrice suivante prévue : Bob mentionne Alice sans parole ; Alice commente D1/Bob D2 ne doit pas satisfaire Alice+D2, puis Alice D2 satisfait ; créateur Bob, affectations Alice→Bob→Alice ; ancien historique inconnu/partiel ; négatif autre projet. Aucun registre de faits inventé par Banc, aucune qualification de ces clauses annoncée.

Source `8bc734ef74` : 18/0/0 CPU, 10,77 s, portée `validation-4g4867x8` VERT0/restes[]/nettoyé. F9 ensuite refusé sur rag3db-native+daemon : import Readers indisponible sans code/documents, portée `validation-sdyczo3g` ROUGE101/restes[]/nettoyé. Frontière corrigée avant nouvelle passe : filtres de dates seulement quand code fournit Readers ; autres builds gardent la lecture initiale et refusent explicitement les filtres indisponibles, sans les annoncer dans le schéma. Témoin spécifique sans code ajouté, pas allow ni chargement documentaire forcé. Aucun vert F9 prêté à cette tête.

Source `1a64dfb66a` : 18/0/0 code (11,75 s) + 7/0/0 sans code (0,01 s), puis F9 refus jeu large : Readers::shipped est un helper cfg(test), pas API production. Portée `validation-g1zznlwi` ROUGE101/restes[]/nettoyé ; refus conservé. Le raccord doit employer Readers::load, lecteur canonique en vigueur (table documents/readers.json et copie utilisateur selon le chargeur existant), et refuser explicitement si ce lecteur échoue. Pas d'extension de feature ni duplication de parseur pour contourner ce refus.

## Contrat ED proposé pour la suite, non implémenté

Séparer ticket_id déclaré (identité durable), occurrence source (repo/vue/révision/path), poignée d'accès actuelle391 (namespace racine:path). List/read ne génère ni migre d'ID ; legacy sans ID historique inconnu, duplicate ID ambigu/refus, gitmv conserve seulement un ID explicitement déclaré. Projet logique ≠ autorité : un backend peut appartenir à plusieurs projets, UUID ne confère aucun accès.

Relations explicites ticket_id→occurrence→actorRef(kind,id) avec rôle creator/commenter/mentioned/assignee, date SOURCE/précision/provenance, event_id. Réutiliser agent_key persisté pour les agents ; aucune identité humaine durable prouvée par by.kind/client, Directory.Owner, nom de rôle ou nom affiché. Pas de clé personne forgée. Mentionner Alice en tant que contact et commenter en tant qu'Alice sont deux rôles distincts.

Pas de nouveau journal : projection déclarée depuis reçus/messages typés existants seulement quand le geste métier explicite et confirmé existe ; clé idempotente (source_store,event_id,ticket_id,actor_role). Sans lien typé, pas de reconstitution au READ. Coverage annonce types/sources/debut/fin/gaps/acteur-date inconnus ; pas d'absence prouvée hors couverture. Chaque clause filters AND exige une occurrence satisfaisant ensemble rôle/personne/date ; plusieurs clauses peuvent employer des occurrences distinctes du même ticket. Le choix de persistance et les gestes d'écriture restent à implémenter après accord de contrat/propriété, sans bloquer la démo391.

## Livraison incrément 1 et reste à faire

Source figée `664f5b998c`, branche `cx-archi-ticket-filters-03dec-r1`, rapport [09](../03-12-2026/09-filtres-des-tickets-par-occurrence.md). Rouge af368 conservé puis vert exact : 18/0/0 code, 13,15 s ; 7/0/0 sans code, 0,01 s ; F9 9/9 arbre propre. Portée finale `validation-yr3aqfqe` VERT/code0/restes[]/nettoyétrue. Les 18+7 CPU comptent 19 témoins distincts et 25 invocations sur ces deux profils, pas 25 nouveaux juges.

- [x] Inventaire sources/identités et contrat ED documentés, sans créer de persistance au READ.
- [x] filters[] AND, création déclarée au jour, from/to inclusifs et typés, state/query combinables, inconnus séparés et preuves brutes, compatibilité sans filtre.
- [x] Refus explicites des acteurs/historiques indisponibles et de la capacité date dans les builds sans code.
- [ ] Formats historiques libres/français non reconnus par Readers : restent inconnus, pas reconnus rétroactivement par le premier incrément.
- [ ] Identité durable déclarée du ticket, liens de migration/rename explicites et gestion des doublons, référentiel humain autoritatif.
- [ ] Projection depuis gestes métier typés confirmés, rôles/date/provenance/coverage ; aucun writer nouveau implémenté par ce lot.
- [ ] Contacts mentionnés, auteurs commentaires/interventions, créateur, assignés actuels/passés : NON implémentés.
- [ ] Corrélation personne/période sur même occurrence et contre-exemples Alice D1/Bob D2, complétude d'historique/gaps.
- [ ] Qualification Banc par vrai catalogue/appels sur composition séparée, sans faire de ce lot un préalable à sa démo initiale.

Preuves : `~/.cache/rag3weaver-build/archi-ticket-filters-proofs-v1`, 53 pièces / 570095 octets plus manifeste SHA256 `6381d4e718a96f5acb9012243fb81ef18491ac776bbe267a598e944c03b07aa4`, PC/tablette rehash zéro écart. Aucun modèle réel, service partagé, mutation de file ou dépôt. Source initiale391 inchangée.

## Extension colonnes réelles et recherche hybride — mandat suivant

Précision directe Lucie : état ouvert/clos indépendant de la colonne effective ; découvrir IDs/libellés depuis le vrai board IDE, nombre/noms/ordre libres ; absence de carte = hors tableau, pas colonne inférée. Combiner avec acteurs par rôle et périodes qualifiées lorsque ces faits seront disponibles. Réemploi du moteur commun de recherche hybride, critères AVANT la limite, ID et passage source, relecture/version courante. Sur391, query est contains de métadonnées ; ne pas le présenter comme hybride.

Nouvelle branche `cx-archi-ticket-board-search-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-ticket-board-search`, base master `9783e30b58` + source/date664 et docs2a8, fusion sans conflit produit ; pas de transfert de qualification à cette composition. Source391 et664 figés. Banc réserve ses seuls fixtures/scénarios et continue son vrai enfant sur d81+391, indépendant. ED ne réserve pas ces points ; runtime partagé à coordonner avant diff, aucun import Usage/live/routage9605.

CP confirme l'API intégrée `search_in_files::{blocks_of,Ask,search}` : corpus de blocs fourni APRÈS sélection autorisée, fusion BM25/sparse puis offset/limit sur PASSAGES, pas tickets distincts. Backend::tool_output_searcher / OutputSearch / HybridOutputSearch réutilisables sans OutputKeep ni nouvel index ; sparse configuré par backend, dégradation lexicale explicite selon couverture. Pas besoin de provider payé, SparseEmbedder factice pour témoins.

Contrat prévu : list_tickets garde query contains explicitement ; search_tickets expose la recherche hybride de passages à partir de la MÊME sélection état/colonne/dates, futurs rôles refusés tant qu'absents. Pas de second filtre/moteur métier. Catalogue et appels dans la façade commune, backend modèle existant ; pas adaptateur enfant alternatif. Colonne null seulement si board effectif lu et carte scoped absente ; contexte board indisponible distingué d'hors tableau. Noms/IDs sans liste fermée. Couche board ne doit pas exposer les cartes des autres projets.

Témoins à publier avant code : vrai chat→colonnes2 puis5, renommage ID conservé/reclassement/ordre, clos hors board ouvrable, ouvert hors tableau ; recherche exacte dans corps, faux sparse reformulation sans mots communs ; meilleur candidat global hors scope/état/colonne/date exclu AVANT limit1, mêmes IDs/source ; modification pendant classement refusée/recalcul borné, jamais ancien passage sous nouveau hash. Acteurs/histoire restent explicitement non implémentés, pas de vert combinaison acteurs inventé. API/DOM et A/B déclaration métier communs à qualifier avec Banc séparément.

Témoins source204dc7d5b4 publiés avant code : compilation du harnais refusée (type de la requête Mutex ambigu), portée validation-2l9_xxh0 ROUGE101/restes[]/nettoyé. Types explicites corrigés avant reprise, aucune preuve fonctionnelle tirée de ce refus.

Rouge fonctionnel e0b5d3a992 : 0/2/0, 1,38 s, portée validation-bkyzknul ROUGE101/restes[]/nettoyé. Vrai chat : board.columns absent ; search_tickets reçu unexposed. Correctif ensuite : contexte hôte injecté dans façade commune, projection du VRAI board scoped root, sélection unique avant moteur CP, hash du texte courant et revalidation de la sélection après classement. Pas de nouvelle règle de colonne, pas de reclassement après limit.

Source fc242d500d : deux témoins réels chat VERT2/0/0, 2,06 s, portée validation-a6djesys VERT0/restes[]/nettoyé. Vérifications supplémentaires publiées avant exécution : reformulation via faux sparse mais moteur commun réel, oracle global dominant hors périmètre et audit de corpus avant limit1, changement de source pendant classement (aucun ancien passage sous hash nouveau). Elles ne prétendent pas qualifier un modèle sémantique réel ni les acteurs non implémentés.

## Livraison colonnes et recherche commune — source figée

Source `66543032dff640a0a4a8bb8c44a0477e4aef746a`, branche `cx-archi-ticket-board-search-03dec-r1`, base master978 + incrément dates664/docs2a8, rapport [10](../03-12-2026/10-colonnes-effectives-et-recherche-des-tickets.md).

- [x] Colonnes réelles relues depuis host.board(), IDs/libellés/ordre/nombre libres, état indépendant ; carte absente = column:null, clos toujours consultable. Contexte absent/invalide ne devient pas une colonne supposée.
- [x] search_tickets compose moteur commun CP sur le seul corpus admissible ; query de list_tickets reste contains explicite. Périmètre/état/colonne/création avant classement et limit1, pagination de passages et compte distinct des tickets.
- [x] ID scoped, texte/lignes/hash BLAKE3 du fichier source et relecture courante ; sélection entière revalidée après classement, erreur ticket_sources_changed plutôt qu'ancien passage sous nouveau hash.
- [x] Faux sparse + moteur réel : reformulation sans recouvrement lexical ; oracle global préfère réellement une source étrangère, audit de corpus avant limite ; acteurs indisponibles refusés avant le moteur.
- [ ] Filtres positifs d'acteurs par rôle/historique : toujours NON implémentés, contrat ED et faits typés manquants inchangés. Aucun vert de combinaison acteurs inventé.
- [ ] Banc : nouvelle composition API/DOM/IDE et A/B métier, preuve binaire/lib/bundle/corpus inchangés autour de la mutation de déclaration ; aucun vert UI prêté aux CPU.

Qualification exacte : rouge e0b 0/2/0 avant correctif ; fc2 2/0/0 ; source finale 46/0/0 code (28,66 s), 7/0/0 sans code (0,01 s), F9 9/9 arbre propre. Portées validation-2wvdnv2f et validation-qzehw0uq VERT0/restes[]/nettoyétrue. Les 46 couvrent 5 nouveaux, 12 outils tickets, 4 board, 2 lecteur, 12 politique ED, 11 moteur commun/intégration backend. Pas 53 témoins distincts : 6 anciens sont joués dans les deux profils.

Preuves 43 pièces / 729149 octets plus manifeste SHA256 `620fad0d5377487a00daa5559ee7aac9bb07d3024eb630806605ae892cb56370`, `~/.cache/rag3weaver-build/archi-ticket-board-search-proofs-v1`, réhash PC/tablette zéro écart. Source391 et664 inchangées ; aucune UI/gabarit/lock/gitlink/C++ modifiés par rapport à master978. Aucun provider réel, film, lib entière, dépôt/file/master/retrait. Banc et CP reçoivent contrat/source ; la démo initiale reste indépendante.

## Orientation architecture de Lucie : modèle ticket déclaré et instancié

Le métier (identité/relations/étapes/actions/recherche) doit venir d'un gabarit déclaré puis de son instance. Vue et outils consomment le même contrat ; les lignes en base résultent de l'instance et des données, pas d'un modèle créé à l'ouverture de la vue. [Évaluation des primitives, source de vérité et compatibilité](../03-12-2026/11-cible-declaree-du-modele-ticket.md), lecture/documentation seules. Ne pas prolonger les cas particuliers Rust avant cette évaluation et le premier gabarit/instance vérifiable.

Les prototypes391/664/665 ne sont pas une cible déclarative livrée. Notebook fournit schémas/identité/lifecycle/EntityRecordNode, memory relations/sources, validated-result harnais/actions, search_structured le graphe commun, boutique les routes liées aux outils, create_backend l'instanciation explicite. À assembler/éprouver pour tickets, pas réimplémenter par branches Rust. Limites relevées : writes.author n'est pas automatiquement créateur, transition_dates n'est pas historique complet, EntityRecordNode annonce atomic:false et ne prouve pas la transaction ticket+occurrence+affectation.

- [x] Consigner l'orientation, inventorier les primitives et distinguer leurs garanties des preuves ticket.
- [ ] Déclarer un gabarit métier ticket et une instance explicite : identité indépendante du chemin, relations/étapes/actions/recherche et autorité.
- [ ] Définir la liaison de la vue et des outils au MÊME contrat d'instance ; GET n'invente pas de modèle, d'ID ni de ligne métier.
- [ ] Choisir la source de données déclarée et le sens des miroirs ; protocole de mutation/idempotence/reprise et couverture d'histoire à qualifier.
- [ ] Prouver parité instance/API/vue et rechargement A→B réel avant toute nouvelle primitive générique si elle manque.
- [ ] Compatibilité Markdown conservée par défaut ; import/migration seulement explicites et qualifiés séparément, sans dater/attribuer rétroactivement les inconnus.

Aucun Rust, gabarit, ligne en base, migration, modèle réel, test runtime, dépôt ou opération de file dans cette passe documentaire. Pas de nouveau préalable aux démos en cours. Les capacités acteurs/historique restent ouvertes.

Recoupement ED et source : resolve_instances résout instance d’outil graph/defaults mais ne contrôle pas template.version ; ce n’est pas encore une instance métier ticket versionnée. LinkNode valide relations et peut envelopper les liens seuls selon le dialecte ; les créations/updates/dérivations composées restent sans garantie atomique globale. Limites rattachées à la cible, pas de nouveau défaut ou correctif runtime déclaré par cette lecture.
