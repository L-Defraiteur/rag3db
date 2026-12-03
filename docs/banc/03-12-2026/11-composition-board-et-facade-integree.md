# Lecture déléguée du tableau après intégration de la façade ED

## Résultat

**4 PASS / 0 FAIL / 0 ignored, 8,93 s** sur `41a026b6c9e7b6ebc2d9869009c768dfc9c6fdaf`. Common `validation-pgth1byh` VERT/code0/restes[]/nettoyétrue.

Le vrai adaptateur enfant et la vraie entrée graphe `AgentTurnNode` listent et lisent les tickets de leur projet, y compris un ticket clos demandé explicitement. Les deux refusent un ID réellement listé dans un autre projet ainsi que les overrides project/path. Catalogue enfant limité aux deux outils de lecture, aucun droit d’écriture ajouté. Les deux témoins racine restent verts.

Ce résultat lève **sur cette composition** le blocage enfant du [rapport10](10-lecture-du-tableau-racine-et-frontiere-deleguee.md). Aucun raccord runtime supplémentaire n’a été nécessaire. Aucun paiement, déploiement, nouvelle qualification hybride ou film métier annoncé.

## Base et coordination

Lucie annonce la façade ED `839cd28d9578aba8d476f441d21ef5aab3ca031c` intégrée dans `d81e1f10aa6226a7dc5efdf0be03823046301a62`, PR1239. Fetch, ascendance et queue/log/landed sur luciepc relus : source839 et train d81 concordent. La même intégration porte CP search-in-files/PR1238 ; sa qualification est distincte, aucun nouveau préalable board n’en est tiré.

Archi confirme avant composition qu’il n’en a créé aucune et ne détient aucun verrou sur cette reprise. Banc en est le **seul porteur**, branche `banc/03-12-2026-board-ed-integre`, worktree privé inchangé `banc/03-12-2026-lecture-board`. Merge `417d3dc789` : d81 et raccord lecture391 déjà présent, fusion automatique. Seule adaptation d’API dans les témoins : TurnInput.tools passe de Vec à Some(Vec), pour conserver une sélection explicite selon le contrat ED omission/vide.

Aucun edit Banc des runtimes agent_adapters/chat/ticket_tools. Produit = façade ED intégrée + lecture Archi `391aa573efacf094cc6c687de81c4cf67cad2797`. Ni filtres664, ni nouveaux raccords colonnes/hybride, ni routage9605 importés. La clôture documentaire ED ultérieure PR1240 ne change pas le pin produit d81.

## Appel enfant et périmètre projet

Deux entrées restent distinctes :

- Adaptateur réel `host.agent_adapters(...)("teammate").turn`.
- Graphe déclaré `board_review`, exécuté par le véritable chemin backend avec service d’adaptateurs, contenant un `AgentTurnNode`. Workspace read_only, task_writes=false, commandes off ; outil du graphe déclaré read_files/call_models, **aucun write_files**.

Dans chaque cas, rôle small explicitement synthétique, modèle CallbackLlm local ; aucun client prestataire créé. Huit générations, sept reçus d’outils : liste ouverte, ID découvert dans le résultat, lecture exacte, refus d’un véritable ID étranger, refus des overrides project/path, liste close puis lecture exacte de son ID.

L’autre projet porte volontairement le **même basename**, avec une racine différente ; son ID provient d’un véritable appel list_tickets de la façade sous cet autre backend. Le refus ne dépend donc ni d’une chaîne inconnue fabriquée ni d’un nom affiché de projet. La racine capturée délimite l’autorité. Le jeu adversarial reste un contrôle de frontière, pas une sélection métier injectée dans la question.

À chaque génération enfant, catalogue exactement `[list_tickets, read_ticket]`. Les contenus ouvert et clos sont comparés aux octets du snapshot ; sources inchangées après appel. Ces preuves portent sur le projet d’origine du backend testé ; elles ne qualifient ni un changement de cible vers un backend créé ni un parcours complet de tâche IDE.

Question de l’agent : uniquement question de déployabilité et périmètre daté, pas chemins/IDs/synthèse. La séquence est scriptée côté double ; aucun choix autonome d’un prestataire ni classement « prêt/déployé » n’est prêté au produit.

## Rouge diagnostiqué avant reprise

Première composition exécutée `027bdd4305` : enfant direct, enfant graphe et lecture courte verts ; régression longue racine rouge après 30 s, seconde barrière non atteinte. **3/1/0, 36,92 s**, aucun vert global annoncé.

Diagnostic ciblé `79735590bd`, protocole et gardes inchangés : reçus persistés avant la barrière et réponse brute du worker conservée. Lecture puis relecture du contenu modifié sont bien revenues. Le tour s’arrête ensuite :

```text
llm context overflow: 6496 tokens, max 4096
(the compaction that would have made room was refused: no memory to compact into:
the backend declares no bilans.memoire, or memory.index_turns is off)
```

Cause du harnais : son jeu de données incluait le ticket porteur courant, passé à environ22 Ko avec les ajouts de spécifications. Les changements de documentation grossissaient donc les entrées du banc. Ce rouge ne démontre ni une régression ED ni un défaut de lecture déléguée.

Correction `41a026b6c9` : figer fidèlement les deux Markdown déjà utilisés au pin `2a5b5c0153`, avec manifeste et empreintes, sous `tests/agent-paths/board-snapshot-20261203/`. Les copies sont toujours posées aux chemins canoniques des tickets dans le board privé ; le manifeste n’est pas un second registre ni un oracle de statut. Pas de relâchement de la borne de contexte, pas de mémoire ajoutée, pas de garde désactivée. Le contexte du double racine retrouve le réglage du témoin antérieur ; le refus de compression reste conservé.

| Donnée figée | Octets UTF-8 | SHA256 |
| --- | --- | --- |
| open.md | 5244 | dae5f0224f35ee22e8d15da95bcab0913625563bfc682a9d53883ad60dd6b461 |
| closed.md | 7950 | 4af53c0bc4974f12c44299ce299402814c2735a6c3b011ddd2feed1d0881df8e |

Le témoin racine long conserve sa mutation contrôlée, sa relecture fraîche du même ID, les refus d’ID étranger/lien sortant/overrides/écriture et ses deux tours séparés pour conserver la garde d’erreur répétée. Les preuves historiques des rapports09/10 ne sont pas modifiées.

## Preuves et limites

Trois archives PC/tablette, **72 fichiers vérifiés taille/SHA, zéro écart**, sous `~/.cache/rag3weaver-build/`. Index `banc-board-ed-proofs-20261203/index.json`, SHA256 **ff6c3e3bccd5411c77e9385b4bde1fa2b6f19f055f418054a2c6e0e5fa395574**.

| Dossier | Fichiers | SHA256 du proof-manifest.json |
| --- | --- | --- |
| banc-board-ed-20261203-027bdd4305 | 17 | 6c282cc4a2481ff3ae439a60dd96fd22e8bb8695fd0a27827e02089a1c99bd6a |
| banc-board-ed-diag-20261203-79735590bd | 18 | 7bb197824f97cd54d67d38e030502557fa3a3790929a101630d03aa928f350e2 |
| banc-board-ed-20261203-41a026b6c9 | 37 | 5a67c045c0865c3040a47ff3bec7527897122252f020c8a1136d6ff452d90f3b |

La dernière contient observation-summary.json, witness/agent-board-child-gate.json, agent-board-child-graph.json, protocole racine et catalogue, données/sources au pin exact, run/lib épinglée et Common. Le dossier diagnostic garde la réponse worker brute et les étapes précédant l’arrêt. Répertoires temporaires exclus. Exécution luciepc sous poste CPU/32G/timeout, même target Banc ; ni GPU, service partagé, 7991, authentification ou JSON d’identifiants.

Qualification de banc ciblée, pas F9 global composé ni dépôt au pousseur revendiqué. La lecture391 n’est pas annoncée intégrée à master par ce rapport. Suite de la démo : périmètre métier daté complet avec preuves référencées/refs/états, oracle côté juge et vrai parcours IDE à deux, film HD avant tout essai réel. Extensions acteurs/dates/colonnes/hybride/parité de déclaration gardées distinctes, sans les imposer comme préalables à cette première démo.
