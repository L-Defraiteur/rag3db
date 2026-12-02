# Reprise de nect4r-main — console Keys/Services et dépendances Ruche

> Suite Services après le contrat HTTP qualifié :
> [raccord console](02-services-console.md). Le présent rapport conserve
> l'état historique du premier lot Keys.

## Lecture et périmètre repris

Passation du 2 décembre `03-passation-a-codex.md`, amorce nect4r-main dans
`04-amorces-quatre-sessions-neuves.md`, rapport nect4r-main du 2 décembre,
section Reprendre et ticket de la page mon usage lus. Premier blocage confirmé :
les deux dépendances de la page Ruche restent en file. Le suivi documentaire
`998ef3d880` a atterri par PR1161 en `52cb59213c`.

Lucie a ensuite levé la dépendance console : nect4r PR39 fusionnée en
`0f1747efab3688312d71c115c64007085aad67ee`, puis demandé Keys et la seule partie
Services réellement permise. Maquette Access v8, contrat OpenAPI et rapports
Directory/3d relus. Arbre confirme les six parcours Keys et l'absence de routes
Services/Accounts. La persistance portée par Embarquement n'attribue pas les
handlers HTTP Services ; leur porteur reste à fixer par Lucie ou l'orchestration.

## Console

Dépôt privé `L-Defraiteur/nect4r`, PR40 fusionnée en
`d4ba5b4f56e75fb2f74732ab1339f80b4fdeebb6` après deux jobs CI verts
(run46991404370, tête74fa95709e6b83659f50e745d6489917a3851fdf). Commit
ancêtre de origin/main et arbre7157cba03654648d33635117970e9eb75711ba2b
identique au merge testé. Rapport autonome
`docs/2026-12-02-console-keys-and-services.md`, manifeste
`docs/console-keys-proof-manifest.json`, source comportementale `99b4074`.

Keys : liste/filtres/pagination, détail, modèles/réseaux/limites/expiration,
création, PATCH absence/null/zéro, rotation et révocation confirmées. Secret
en mémoire de page uniquement, fermé à la navigation ; aucun rejeu automatique
après réponse perdue. Services expose les seules clés Service, avec filtre ID
et refus explicite des fonctionnalités de gestion encore absentes.

Appartenance/devise/compteurs indisponibles restent des échecs 503, y compris
à la révocation. Aucun compteur nul ni devise inventée. Sans devise fiable,
la création ne propose pas de plafond mensuel. Un diagnostic local de saisie n’est pas attribué au serveur. Les int64 hors de la plage
exacte JS ne sont ni présentés arrondis ni réémis par un autre PATCH.

122 tests frontend sans ignoré, build/check-dist et Chromium local verts sous
poste cpu à luciepc. Tests et clés exclusivement synthétiques, serveur 127.0.0.1.
La preuve navigateur qualifie l'UI, pas la persistance ou l'admission réelle.
Une collision d'identité React a été trouvée au navigateur et corrigée après
un témoin rouge. Un rouge CI sur l'ordre canonique des catalogues a été lu,
diagnostiqué et corrigé avant le run suivant. Aucun déploiement ni clé réelle.

Tickets du dépôt nect4r :

- UI : `2026-12-02-console-keys-and-service-access.md`, corrigé par PR40 ;
  clôture et déplacement dans closed dans le suivi documentaire du dépôt nect4r.
- HTTP Services : `2026-12-02-service-http-management-missing.md`, ouvert,
  porteur à attribuer ; ne pas annoncer un raccord chez Embarquement par déduction.
- Fenêtre étroite : `2026-12-02-console-narrow-layout.md`, ouvert ; shell
  antérieur au lot, contenu placé sous la navigation autour de 780px.

## Reprendre

- Worktree console luciepc : `~/git_workspaces/nect4r-main/02-12-2026-keys-services`.
- Branche console : `nect4r-main/02-12-2026-keys-services` ; tous commits publiés.
- Les bruts sont à luciepc sous `~/.cache/rag3weaver-build/nect4r-main-keys/`.
- Relire les deux tickets de suite avant de démarrer un nouveau lot ; ne pas
  prolonger la branche console une fois fusionnée, ne rien effacer sans Lucie.

## Ruche : dépendances propres inchangées

Dernière lecture de queue/log/landed sur luciepc pendant cette reprise :
`ide-i18n-base` à `b527f1e894ef6e260a4574a5c4898b939cd77649` et
`hive-usage-page-clean` à `d85fd1219e1fc5688c9d0f063129cafbb0715e0d`
sont toujours en file, sans atterrissage. Leurs worktrees et attestations sont
préservés ; aucune duplication, aucun rejeu ou changement de ces lots.

Le lot B `Usage.tsx` attend toujours leur fusion réelle et vérifiée depuis
origin/master, puis un worktree neuf. La livraison console ne le débloque pas.
Le ticket rag3db `docs/nect4r-main/tickets/2026-12-02-la-page-mon-usage-de-la-ruche.md`
reste ouvert. Préférences IDE reprises par ED, sans lot parallèle ici.
Les décisions de domaine/recharge réservées à Lucie restent en attente.
