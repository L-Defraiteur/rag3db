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
