# Construire le nœud de lecture systemd après le relevé P0

- **État** : en cours, lot r2 rendu rouge le 3 décembre à 01:22:40, reprise r3
- **Famille** : produit
- **Gravité** : capacité manquante — P0 ne peut pas encore observer les unités de nos hôtes par le graphe
- **Atteignable en service** : non sur master ; nœud construit dans le lot rendu rouge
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

## Rouge officiel du 3 décembre et reprise r3

Le lot `t0w3r-p0-systemd-node-r2` (`0da6105423`) est rendu rouge à 01:22:40,
sept témoins lib rouges trois fois sur le lot seul. SHA reposé : `2ea629780b` sur `91c653ff2d`.
Ce sont des régressions du lot, pas un rouge instable ni un défaut de services.

Brut conservé à luciepc : `~/.cache/rag3weaver-build/archives/t0w3r-p0-systemd-node-r2-red-20261203-012240/`.
Copie fidèle du dossier de passe, des sorties et des trois relances, et de queue/log/landed ;
`SHA256SUMS` vérifié intégralement. Original intact.

Six témoins comparent les nombres du registre/outils au compte canonique :
`the_model_sees_tools_not_the_29_raw_nodes` (112 contre 111),
`with_tools_hands_the_whole_registry_to_the_model`, `register_builtins_has_all_builtin_types`,
`request_body_is_the_openai_shape`, `every_builtin_node_becomes_a_tool`,
`openai_shape_is_what_chat_templates_expect` (111 contre 110).
`GlobNode`, intégré entre-temps, et `SystemdReadNode` ont chacun modifié 20 en 21 dans
la contribution de `code` à `BUILTIN_NODE_COUNT`. La repose a gardé 21 : il faut 22,
sans supprimer GlobNode ni remplacer un compte attendu par la longueur constatée.
Le septième témoin, `le_schema_declare_les_memes_ports_que_le_noeud`, refuse explicitement
SystemdReadNode parce que sa configuration minimale manque (`host`, puis `units`).

Worktree et branche neufs depuis master : `~/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r3`,
`t0w3r/03-12-2026-p0-systemd-node-r3`.
Le compte exact, les ports, les paramètres obligatoires, l'exposition brute et l'appel via un
outil déclaré seront contrôlés, avec GlobNode toujours présent. Aucun témoin exclu, aucun
compte relâché, aucune modification de service réel. Rouge sur SHA figé avant correctif,
puis qualification et attestation des neuf jeux de features avant redépôt.

Rouge r3 observé sur `eb4bcddf05` sous les huit features de la lib du pousseur :
26 cas joués, 18 verts, huit rouges, aucun ignoré. Les sept rouges officiels sont reproduits,
plus le nouveau témoin du compte et des ports. L'appel via GraphToolBox atteint bien la garde
absente. Journal : `~/.cache/rag3weaver-build/journaux-t0w3r/r3-red-eb4bcddf05.log`.
La correction porte uniquement le compte attendu de 21 à 22 et ajoute la configuration minimale
explicite dans le témoin générique ; aucun changement de politique, de port ni de service.

Vert ciblé observé sur `0725256bea2d9bf17bd7e65545281ef1e509d25b` : les mêmes 26 cas,
26 verts, aucun échec ni ignoré, sous le jeu large (dont OpenAI et Anthropic).
Journal : `~/.cache/rag3weaver-build/journaux-t0w3r/r3-green-0725256bea.log`.
La tête finale documentaire rejoue ces 26 cas et apporte son attestation exacte
`r3-check-features.log` ; le redépôt est refusé tant que ses neuf jeux ne sont pas verts.
Rapport et commandes : [`reprise r3`](../03-12-2026/01-reprise-du-rouge-systemdreadnode.md).
Le ticket reste ouvert jusqu'à atterrissage réel, sans aucune intervention sur des services.
