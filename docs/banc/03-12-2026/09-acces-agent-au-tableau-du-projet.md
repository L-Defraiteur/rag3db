# Lecture du tableau par l’agent : premier blocage prouvé

## Résultat

**Le catalogue du vrai chat ne propose aucun outil de lecture des tickets du tableau.** Sur la source exécutée `a3599b24d9b9791458101d64f98c1d83fab45817`, l’appel réel `list_tickets {}` revient :

```json
{"error":"unexposed tool list_tickets"}
```

Témoin `daemon_host::board_agent_read_tests::an_agent_reads_its_project_board_through_exposed_tools` : **0 PASS / 1 FAIL / 0 ignored, 0,92 s**. Common `validation-8m9iuxx4` ROUGE/code101, `restes:[]`, nettoyé. Le rouge est celui du catalogue absent, après un vrai tour et un vrai reçu d’outil ; pas une erreur de montage. Aucun appel payé.

## Mission et source

[Ticket porteur](../tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md), demandé directement par Lucie : avant l’analyse « Qu’est-ce qui est prêt à être déployé ? », prouver liste/recherche, ouverture et relecture après évolution du board jetable par les outils agent. Snapshot fidèle des tickets comme données du tableau, pas comme contexte prédigéré. Oracle réservé au juge, sources en lecture seule, preuves externes pour confirmer une pose. Pas de mutation ni déploiement réels.

Base propre `10ef90e2bb174169b2d7447e7fd25f4c06f2eb1b`, branche/worktree privés `banc/03-12-2026-lecture-board`. Aucun empilement des anciens lots A17 ou concession. Archi et TTY confirment l’absence de réservation sur tickets.rs/board.rs et aucun outil agent de lecture du board déjà qualifié. Leur concession/routage/live restent séparés.

RO queue/log/landed sur luciepc : `10ef` est la tête connue au départ ; retour ED `ed-delegated-code-tools-2` pour conflit README, recherche `search-in-files-2` encore en file au premier relevé. Aucun vert ni ascendance déduit d’un dépôt. Le relevé final borné est conservé avec son horodatage dans les preuves.

## Ce qui a réellement été exercé

Un backend de code privé est ouvert par le vrai hôte. Son manifeste est `read_only:true`, `task_writes:false`, commandes off, outils déclarés d’écriture/commande retirés. `host.chat_turn` utilise un `CallbackLlm` local, qui enregistre les vraies `GenOptions.tools` et les tours, appelle `list_tickets {}`, reçoit son erreur puis s’arrête sans conclusion de qualification. Deux générations locales, aucune requête de modèle réel.

Le modèle reçoit seulement la question et le périmètre : « Qu’est-ce qui est prêt à être déployé ? Périmètre : tickets de ce projet, du 2 au 3 décembre 2026. Lecture seule. » Aucun nom, chemin de ticket, ID, liste choisie ou synthèse injecté dans la demande. Les 22 outils effectivement proposés sont conservés avec descriptions et schémas dans `model_observations`. `list_files`, `read_file`, `search_code` et les outils de déclarations présents ne sont pas utilisés pour remplacer la lecture du tableau.

Données minimales du board : deux Markdown réels copiés fidèlement depuis le SHA exécuté, ticket porteur ouvert et ticket P0 SystemdReadNode/PR1231 à son emplacement fermé. Empreintes BLAKE3 dans la preuve. Ce petit jeu sert uniquement au contrôle d’accessibilité ; ce n’est pas encore le snapshot métier complet avec toutes les preuves référencées. Le ticket P0 clos est absent du board courant, conformément au lecteur `open_tickets` ; ce fait ne porte aucun verdict sur sa pose.

Autorité réellement disponible : backend `11925211f4a9`, workspace du projet privé `petit-depot` sous le TMPDIR de la portée. L’état du board est lu par l’hôte avant/après une modification contrôlée du ticket ouvert dans cette copie. Son champ brut État évolue effectivement. **Ce contrôle du juge ne prouve pas une relecture agent.** L’agent est arrêté dès l’absence de liste ; ouverture, relecture et négatif autre projet sont **NON ATTEINTS**, pas verts.

## Rouges et durcissement du harnais

- Source `02cd584982` : premier refus du manifeste, avant modèle, car `edit_file` déclarait write_files dans un workspace read_only. Retrait des capacités d’écriture/commande, sans relâcher read_only.
- Source `a3599b24d9` : vrai rouge causal du catalogue et reçu `unexposed tool list_tickets`.
- `9d5ec74b99` puis `397e3d7bf2` : durcissement des assertions situées après cette barrière rouge : champ canonique `tool_name`, exigence d’un tableau JSON tickets sans erreur, mutation contrôlée indépendante du texte initial de l’État. Ces lignes ne sont pas encore atteintes ni requalifiées ; aucun nouveau vert annoncé. Aucun code produit modifié.

## Raccord à coordonner avec Archi

Archi a relu la source et proposé le contrat minimal : `list_tickets(query?)` puis `read_ticket(id issu de la liste)`, liés au projet capturé depuis l’autorité du backend. Ne pas exposer `host.board()` global, qui agrège tous les projets. Ne pas accepter un root/project/path arbitraire du modèle ; résoudre l’ID dans le root capturé, pas par basename global. Même lecteur/table canoniques, pas de second registre ; rouvrir à chaque appel, confinement canonique et appartenance, y compris les liens.

Point de contrat encore à fixer avant code : le lecteur courant exclut closed et misfiled du board ouvert. La mission métier demande aussi les tickets clos, dont P0 PR1231. Il faut une consultation explicite de ce périmètre à partir de la même source canonique, sans confondre clôture, intégration et pose. Conserver les états bruts ; aucun classement de disponibilité préfabriqué par le serveur ou le juge.

Propriétaire du scénario et de ses preuves : Banc. Revue du rouge/contrat : Archi disponible ; attribution des fichiers du raccord runtime à confirmer avec lui avant tout diff partagé. Le témoin courant est uniquement la première barrière, pas une recette complète : compléter le protocole scripté avec découverte autonome des IDs, ouverture et relecture après la mutation, refus hors projet/ID/lien et de mutation, puis vrai parcours IDE et film HD. Pas de paiement avant cette qualification.

## Artefacts conservés

Sous `~/.cache/rag3weaver-build/`, PC et tablette, **26 fichiers** vérifiés taille/SHA, zéro écart :

| Dossier | Fichiers | SHA256 du proof-manifest.json |
| --- | --- | --- |
| banc-board-agent-red-20261203-02cd584982 | 8 | b74c241ef9a279dd9457e7584747d8cd71446dfff47921982112d3d740735a3c |
| banc-board-agent-red-20261203-a3599b24d9 | 18 | 99678844f4982cff5e90ba46abc4f26060e4dd5addfba91ab7f45096062a02bf |

Le second contient `witness/agent-board-gate.json`, `observation-summary.json`, source des lecteurs et du témoin au pin exécuté, run/lib épinglée, verdict Common et relevés du pousseur. Répertoires temporaires exclus. Exécution luciepc sous poste CPU/32G/timeout ; même target Banc, aucun GPU, service partagé, 7991, authentification ou JSON d’identifiants. Aucun film métier ni verdict de disposition revendiqué tant que cette première porte manque.


## Suite datée

Le [rapport10](10-lecture-du-tableau-racine-et-frontiere-deleguee.md) conserve ce rouge historique et décrit la reprise : catalogue/protocole racine verts sur une composition séparée, accès délégué encore rouge. Aucun verdict du présent rapport au pin a359 n’est réécrit.
