# Construire le nœud de lecture systemd après le relevé P0

- **État** : en cours, dépendance intégrée par la PR 1156 (`f3dccedcdd`), reprise du 2 décembre
- **Famille** : produit
- **Gravité** : capacité manquante — P0 ne peut pas encore observer les unités de nos hôtes par le graphe
- **Atteignable en service** : non, le nœud n'est pas construit
- **Touche rag3weaver** : oui (`extension/rag3weaver`, nœud d'infrastructure)
- **Pour** : t0w3r-main
- **Signalé par** : rapport `docs/t0w3r/02-12-2026/07-rapport-de-la-session.md`, suite de la phase 0 de t0w3r

## Demande

Après l'atterrissage du lot `t0w3r-p0-systemd-read`, construire `SystemdReadNode` (`DryRun::Play`) qui exécute les
lectures autorisées par SSH sous la garde des commandes et rend le relevé systemd déclaré. Inclure les unités,
drop-ins, ports, santé, `XDG_RUNTIME_DIR` et linger selon le plan P0. Pour les fichiers d'environnement, ne jamais
lire ni rendre les valeurs : seuls les noms de variables sont exposables, et toute valeur reste secrète par défaut.

## Témoin et ordre

Le plan `docs/t0w3r/02-12-2026/02-la-phase-0-nous-d-abord.md` nomme notamment
`a_user_unit_is_observed_with_its_drop_ins_and_binary_digest`,
`a_declared_secret_env_value_is_never_read` et
`a_unit_without_a_service_file_is_said_unmanaged`. Créer ou compléter les témoins nécessaires, voir le comportement
rouge sur le SHA commité, puis le vert. Ne commencer le code qu'après vérification fraîche que le lot de lecture P0
est bien atterri ; ne pas recopier ses parseurs.

## Pour fermer

Le nœud et ses témoins sont atterris via le pousseur, avec les secrets toujours masqués et le relevé borné aux
commandes déclarées.

## Reprise du 2 décembre

Worktree préparé : `~/git_workspaces/t0w3r/02-12-2026-p0-systemd-node-r2`, branche homonyme
préfixée `t0w3r/`. Témoins poussés à `d1137be89d` ; quatre échecs fonctionnels lus
sur luciepc sous `poste cpu` (aucun ignoré), après diagnostic des deux refus de lancement/compilation.
Le nœud est implémenté à `98b48c3d7d` ; témoins verts, attestation et dépôt restent à jouer.
Détail et reprise : [`08-reprise-systemdreadnode.md`](../02-12-2026/08-reprise-systemdreadnode.md).
