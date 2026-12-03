# Construire le nœud de lecture systemd après le relevé P0

- **État** : fait, 0470610d6b93d579c9ce9092fc8b742011a1199d (PR1231, train da818e1fda), clôturé le 3 décembre 2026
- **Famille** : produit
- **Gravité** : capacité manquante résolue — relevé systemd disponible par un graphe déclaré
- **Atteignable en service** : oui, nœud enregistré sous la feature code, accessible aux graphes déclarés ; lectures SSH soumises à la garde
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

## Retour pour conflit à 08:30:30 et reprise r4

`returned.tsv` confirme le retrait de r3 (`e284dafd8a`) avant tests : conflit du README
sur master `b5352c2e50ea7752ed1f968028500274dc45b043`. Ce verdict n'est pas un rouge lib.
Brut archivé et vérifié par SHA256 à luciepc sous
`~/.cache/rag3weaver-build/archives/t0w3r-p0-systemd-node-r3-conflict-20261203-083030/`
(returned/queue/log/landed, boîte t0w3r-main et attestation r3). Le conflit est reproduit
localement en portant le premier commit r3 ; sortie et README avec marqueurs conservés
sous `~/.cache/t0w3r-notes/r4-*`. Aucun journal de passe r3 nouveau n'existe : retour avant tests.

Worktree et branche neufs depuis ce master : `~/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r4`,
`t0w3r/03-12-2026-p0-systemd-node-r4`. Les ajouts README de master (Money, réponses tardives,
search_in_files et sorties longues) sont conservés octet pour octet ; seule la section systemd
est insérée avant « Exact money fields ». Le retrait de cette section du fichier recomposé
rend exactement les octets du README de master.

Le registre de master contient maintenant GlobNode, ChunkTextNode et SparseRankNode :
23 nœuds sous code, donc 24 avec SystemdReadNode. Le témoin d'intégration exige aussi la
présence des trois nœuds amont. La reprise conserve les comptes indépendants et la
configuration minimale explicite, sans écraser les apports amont ni supprimer une assertion.
P0 est indépendant de M1/M2 ; aucune opération de service, clé ou déploiement.

Le filet d'intégration est revu sur le nouveau socle : `780db0c1ed` joue les 26 cas,
18 verts et huit rouges, aucun ignoré (les sept cas de registre/outils/ports et le compte
spécifique P0). Journal `r4-red-780db0c1ed.log` sous journaux-t0w3r à luciepc.
Le compte canonique est porté de 23 à 24 et la configuration minimale explicite de r3
est restaurée, sans relâcher d'assertion ni modifier les nœuds amont.

Vert r4 sur `a2418fe7e3f4077673f639bee510affcb9898135` : les mêmes 26 cas, tous verts,
aucun ignoré. Preuve README : `r4-README-preservation.json` (empreinte sans la section
systemd identique à celle du master b5352c2e50). Rapport courant et reprise :
[`portage r4`](../../t0w3r/03-12-2026/02-portage-systemdreadnode-r4.md).
La tête finale documentaire rejoue les 26 cas puis les neuf jeux de features, sur SHA exact
et arbre propre, avant le redépôt `t0w3r-p0-systemd-node-r4`. Ticket ouvert jusqu'à atterrissage.

## Clôture sur livraison vérifiée, 3 décembre 2026

- PR1231 fusionnée : https://github.com/L-Defraiteur/rag3db/pull/1231 ; commit P0
  `0470610d6b93d579c9ce9092fc8b742011a1199d`, inclus dans la tête de train
  `da818e1fda`. Landed et log confirment le lot r4 livré à 09:56:24.
- PR1233 fusionnée : https://github.com/L-Defraiteur/rag3db/pull/1233 ; suivi documentaire
  `88bfee518aea18ba3efda6e864770b1fc37857a9`, livré à 09:57:11.
  Ces trois commits sont vérifiés ancêtres de master. Le code infra, le registre et la
  section systemd du README sont identiques à la tête auteur qualifiée `3149c57f54`.
- Qualification auteur : 26 témoins ciblés verts, aucun ignoré, features 9/9.
  Seconde passe automatique du pousseur : verdict VERT sur da818e1fda à 09:55:08,
  lib 3576 verts / 0 échec / 148 ignorés dans cette étape, navigateur 117 verts / 0 échec /
  0 ignoré, e2e lectures 30 et code 36 verts, features 9/9, zéro test non jugé au résumé.
  Aucun nouveau run n'est lancé pour cette clôture documentaire.
- Preuves finales copiées et vérifiées par SHA256 à luciepc dans
  `~/.cache/rag3weaver-build/archives/t0w3r-p0-r4-landed-20261203-095624/` :
  passe complète, sortie et peak, résumés, landed/log, boîte et confirmations des deux PR.
  Les archives des rouges r2, du conflit r3 et du navigateur de 09:37 restent conservées.

La capacité demandée est livrée ; ce ticket est fermé. Le [ticket navigateur distinct](../../everything-declarative/tickets/2026-11-07-des-tests-de-la-lib-rougissent-sous-charge.md)
reste ouvert : les trois verts isolés et la seconde passe verte ne prouvent pas la cause
ni la correction de cette instabilité. Aucun service réel, clé ou déploiement n'est touché.
Cette clôture n'engage ni P1 ni le coffre M1/M2.
