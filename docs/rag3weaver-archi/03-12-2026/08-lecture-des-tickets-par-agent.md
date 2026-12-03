# Lecture des tickets par les outils agent

## Reprendre

Lot `cx-archi-ticket-tools-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-ticket-tools`, base master `10ef90e2bb174169b2d7447e7fd25f4c06f2eb1b`. Aucun héritage implicite des unions live/routage/ED. Ticket porteur Banc : `docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md`, rapport Banc `ccb25c8c07` (non porté dans cette base). Banc garde fixtures/scénario/film ; Archi porte primitive et raccord lecture. ED confirme les points partagés libres, ses sources figées préservées.

## Rouge acquis avant code

Source Banc `a3599b24d9b9791458101d64f98c1d83fab45817` : vrai chat, 22 outils proposés sans liste de tickets, appel réel `list_tickets {}` refusé `unexposed tool list_tickets`, 0/1/0, 0,92 s. Portée `validation-8m9iuxx4` ROUGE101/restes[]/nettoyé ; manifeste 18 pièces deux hôtes `99678844f4982cff5e90ba46abc4f26060e4dd5addfba91ab7f45096062a02bf`. Ouverture et relecture non atteintes.

## Contrat et frontière

Réutiliser TicketTable et le lecteur des tickets ; ne pas exposer le board global qui agrège tous les projets. `list_tickets` accepte état open/closed/all explicite (open par défaut), recherche textuelle facultative ; `read_ticket` ouvre un ID renvoyé dans cette même autorité. La racine vient du workspace capturé, jamais des arguments du modèle. ID relatif au projet, appartenance et confinement canonique vérifiés, liens sortants refusés. Relire le disque à chaque appel, contenu exact et état brut ; clôture ne prouve ni déploiement ni intégration.

Points prévus : nouveau module `daemon_host/ticket_tools.rs`, primitive commune `tickets.rs`, composition dans OutilsDuChat ; catalogue et appel communs aux chemins qui utilisent cette façade. Base master possède encore l’ancien adaptateur brut : aucune qualification enfant ni politique ED transférée ; une future composition devra prendre le catalogue avant intersection et préserver l’autorité origine.

## Qualification attendue

Tests CPU : open/closed/all, contenu/relecture après mutation, ID étranger/traversal/lien sortant refusés, racine capturée, arguments invalides refusés. Puis Banc reprend le vrai chat et étend découverte→ouverture→mutation→relecture, négatifs et film. Aucun paiement, modification de file ou déploiement. À ce stade aucun code produit ni test nouveau exécuté.

## Première qualification du raccord

Source `26353a2235` publiée avant exécution. Premier lanceur refusé avant portée (chemin confiner relatif à la racine au lieu du crate), journal conservé. Lanceur corrigé sans changer le source : compilation refusée dans les nouveaux tests, deux initialisations ToolCall omettaient at_ms/provider_extra. Correction par constructeur ToolCall::new ; aucun rouge fonctionnel nouveau ni vert déduit de ces refus.

## Livraison du raccord — source figée

Source `391aa573efacf094cc6c687de81c4cf67cad2797`, branche `cx-archi-ticket-tools-03dec-r1`, arbre propre. Cinq fichiers produit/test changés, base master `10ef` seule. Aucun ajout dans agent_adapters, teammate_tools, UI ou fixtures Banc. OutilsDuChat fournit les mêmes définitions et dispatchs dans call/call_in/call_with ; Etanche réutilise cette façade quand le backend est ouvert. Aucun repli fichiers spécifique ajouté.

Interface : `list_tickets({state?:"open"|"closed"|"all",query?:string})` retourne `tickets[]`, chaque ligne avec `id`, `path`, champs bruts et booléen `closed`, plus `misfiled`. La recherche porte sur la représentation des métadonnées/chemin, pas sur tout le corps Markdown. `read_ticket({id})` retourne `id,path,content,ticket` ; `content` est le Markdown relu. Namespace de l'ID lié à la racine canonique capturée ; ne pas construire l'ID depuis un nom global de projet. Pas d'override root/project/path ni de changement d'état. Le lecteur ouvert du board garde sa règle d'exclusion des clos ; lecture complète et lecture ouverte partagent candidats/table/en-têtes.

Lucie demande la consultation du P0 PR1231 clos : le scénario doit donc demander explicitement `closed` ou `all`, découvrir son ID puis lire le contenu, sans statut de pose prédigéré. Le serveur ne classe pas ce qui est déployable.

### Vérification exacte

- 12/0/0 CPU, **11,45 s** : six nouveaux témoins (contenu exact et mutation ; ouvert/clos/all et état brut ; ID réellement listé dans un autre projet ; overrides/traversal/types invalides ; liens fichier/session sortants ; remplacement du workspace par un lien), deux tests du lecteur et quatre du board. Portée `validation-9n2mycr0` VERT/code0/restes[]/nettoyétrue.
- `check_features` exact SHA, arbre propre : **9/9**, portée `validation-zu645vma` VERT/code0/restes[]/nettoyétrue. Pas de lib entière ni navigateur complet rejoué. Sous-module exact initialisé avant passe.
- Refus compilation antérieur `26353a2235`, portée `validation-xj9v5lit` ROUGE101/restes[]/nettoyétrue : deux littéraux de test ToolCall incomplets, corrigés par le constructeur commun. Premier refus de lancement hors portée (mauvais chemin relatif du confineur) conservé séparément. Ces refus ne remplacent pas le rouge causal Banc du catalogue absent.
- Rustfmt parse, diffcheck et 955 en-têtes tickets verts. Poste CPU/32G, j8, délais et confineur communs sur luciepc ; SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`. Aucun modèle réel ni service partagé.

### Preuves et suite Banc

Archive immuable `~/.cache/rag3weaver-build/archi-ticket-tools-proofs-v1`, PC/tablette : **31 pièces, 500854 octets**, plus manifeste SHA256 `0fbd56ca09619a7002333d8232921b13ecf6c8a77afcc80d520f0d4cb4e4a48d`. Sources/diff, recettes, journaux de refus/CPU/F9, neuf détails F9, trois verdicts et relevé queue/log/landed conservés. Réhash zéro écart sur les deux hôtes.

Banc compose ce pin séparément pour le vrai chat : découverte autonome IDs → ouverture → barrière après reçu → mutation contrôlée → même ID relu → clos explicite ; négatif avec ID réellement listé dans un autre projet. Ses contrôles d'ouverture/relecture agent/film restent distincts des 12 tests CPU. Aucune conclusion métier acquise ici.

Le relevé du pousseur montre Recherche et ED R5 pris en train sur `10ef` ; aucune intégration déduite. Pas de dépôt de ce lot ni mutation de file. Le ticket Banc reste ouvert. Future union ED/routage : passer explicitement l'autorité projet ORIGINE si le backend d'exécution est une cible créée, catalogue avant intersection, mêmes gardes dans les appels ; cette union/enfant n'est pas qualifiée par cette livraison.
