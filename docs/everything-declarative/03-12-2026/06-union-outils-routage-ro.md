# Union du catalogue et du routage enfant — préparation RO

Source composée exacte **9605f8ba3642693f0a2e21aee48ed511ca0cfac3**, branche
`cx-ed-tools-routing-union-ro-r1`, WT neuf
`/home/lucied/git_workspaces/rag3db-cx-ed-tools-routing-union-ro-r1`.
Parents produit : routage46ffa64e04b260da9f03987d5f60973cd951e9cc et politique
d7bde1f62c03c84eb5c90afaca0e86158ce3cdac. Le [ticket de composition](../tickets/2026-12-03-composer-le-catalogue-delegue-et-le-routage-des-backends-autorises.md)
a été publié avant le diff (5dbd8c74cf).

**Aucun runtime, build, Cargo/rustc, poste, service ou dépôt joué.** Seuls
lecture Git, résolution de composition, parse rustfmt stdout (3 fichiers),
garde955→960tickets/diff et comparaisons d'identité. Le parse n'est pas une
compilation ni une validation des types. Aucun vert des parents transféré.

## Résolution bornée

Trois conflits : nouveautés (deux entrées conservées), déclarations des
modules de tests (les deux conservées avec leur cfg), agent_adapters.
Pas de reconstruction du bundle : les sources UI sont celles du parent
routage, aucune source UI ni généré modifié par cette composition.

Les quatre invariants convenus sont présents :

1. AgentTurnNode conserve son décodage Option/outils et appelle turn_in avec
   le contexte typé après l'input ; fallback turn sans contexte inchangé.
2. Offered.inner est une référence dyn ToolBox ; host/created, porte commune,
   Scope, événements et classifier JSON du routage restent conservés.
3. in_task vient de l'autorité ORIGINE (created.is_some, calculé depuis la
   tâche propriétaire avant le choix de cible), pas du manifeste de la cible
   créée qui ne figure pas dans le registre des tâches.
4. Catalogue guarded DeclarationTools/OutilsDuChat, augmenté par
   defs_with_created_backends EXISTANT avant selected_tools. La publication
   Offered.tool_defs utilise le même helper puis la même borne allowed.

Aucune seconde implémentation du routage. Fichiers created_backend_tools.rs,
teammate_tools.rs, agent.rs et usage_ledger/delegation.rs byte-identiques au
parent46 (OID comparés). Blocs Scope et publication live d'agent_adapters
byte-identiques à46. La sélection commune et ses gardes viennent de d7b.

## Limite et prochaine preuve

46 appelle BackendTools seul ; d7b ajoute la couche DeclarationTools qui
sert read_declaration. Ce rapprochement source explique la piste de
composition pour le rouge constructeur79bff, sans prouver le succès de
l'union. Préserver son vrai témoin
`the_builder_can_read_the_owned_backend_declaration_before_publishing_its_catalogue`
et ses assertions : pas de faux manifeste ni d'appel court-circuité.

À qualifier seulement sur mandat/créneau distinct : ce constructeur par
vraie déclaration, gates XLSX+backend étranger, 12 juges de politique,
régressions de rôle/dry_run, scope/live et features de la tête composée.
Aucun de ces résultats n'est acquis ici. Pas d'assimilation aux verts
46/8f906/d7b ; pas de persistance ni de catalogue complet prétendus.

Le lot indépendant d7b reste figé en file ed-delegated-code-tools-2. Cette
union hérite aussi de live/edab non déposés par ce travail : **pas à déposer**
comme remplacement de d7b ni comme contournement de leurs dépendances.
Architecture relit la composition, TTY conserve l'oracle constructeur et
les deux gates. Aucune branche de ces sessions modifiée. Ticket ouvert.
