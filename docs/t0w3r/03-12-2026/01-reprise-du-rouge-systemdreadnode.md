# Reprise du rouge SystemdReadNode, 3 décembre 2026

**Historique r3 :** ce lot a été rendu avant tests pour conflit README à 08:30:30.
La reprise courante est [r4](02-portage-systemdreadnode-r4.md).

## Diagnostic et preuve brute

Le lot `t0w3r-p0-systemd-node-r2`, tête `0da6105423`, est rendu rouge le 3 décembre
à 01:22:40, sept témoins lib rouges trois fois sur le lot seul. La passe reposée est
`2ea629780b` sur `91c653ff2d`. Aucun rejeu n'est lancé sans ce diagnostic.

À luciepc, copie brute et vérifiée de la passe :
`~/.cache/rag3weaver-build/archives/t0w3r-p0-systemd-node-r2-red-20261203-012240/`.
Elle conserve le dossier `pusher-20261203-010945-361-t0w3r-p0-systemd-node-r2/`, ses journaux
lib, features, témoins, e2e et résumé, les sorties brutes des trois relances,
les sorties/mesures du lanceur et un instantané queue/log/landed. `SHA256SUMS` vérifie chaque
fichier. Les originaux ne sont ni modifiés ni retirés.

Ticket porteur : [SystemdReadNode](../../tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md).
Ce rouge est déterministe et imputable au lot.

## Les sept échecs

| Témoin | Cause |
|---|---|
| `the_model_sees_tools_not_the_29_raw_nodes` | 112 outils bruts avec SearchTool, compte attendu 111 |
| `with_tools_hands_the_whole_registry_to_the_model` | 111 outils, attendu 110 |
| `register_builtins_has_all_builtin_types` | 111 types, attendu 110 |
| `request_body_is_the_openai_shape` | 111 outils sérialisés, attendu 110 |
| `every_builtin_node_becomes_a_tool` | 111 outils, attendu 110 |
| `openai_shape_is_what_chat_templates_expect` | 111 outils OpenAI, attendu 110 |
| `le_schema_declare_les_memes_ports_que_le_noeud` | configuration minimale absente : host et units requis |

Master avait intégré `GlobNode`, portant la contribution de `code` de 20 à 21.
Le lot r2 avait porté cette même ligne de 20 à 21 pour SystemdReadNode. La repose a
conservé 21, alors que les deux ajouts exigent 22. Le correctif conserve GlobNode,
ajoute le compte indépendant exact et fournit `host=fixture.invalid`, `units=[demo.service]`
au témoin générique des ports. Il ne rend pas les paramètres facultatifs, ne retire aucun
type et ne change aucune des six assertions de cardinalité pour contourner le rouge.

## Rouge puis vert et couverture

Reprise neuve depuis `origin/master` (`405963224c`), branche
`t0w3r/03-12-2026-p0-systemd-node-r3`, sans reposer les rapports périmés de r2.

- `eb4bcddf05` : code repris et témoins ajoutés, poussés avant correction. Sous le jeu
  large, 26 cas joués, 18 verts et huit rouges, aucun ignoré. Les sept rouges officiels
  sont reproduits, plus le nouveau contrôle du compte intégrant GlobNode et SystemdReadNode.
- `0725256bea2d9bf17bd7e65545281ef1e509d25b` : compte corrigé et configuration minimale
  ajoutée. Les mêmes 26 cas sont verts, aucun ignoré.
- Le nouveau témoin vérifie ensemble la présence de GlobNode, le compte canonique exact,
  l'instanciation du nœud, aucune entrée, une seule sortie `observation` de type Map,
  son caractère facultatif, les paramètres host et units obligatoires et l'exposition OpenAI.
- Un outil Mermaid déclaré est lié au vrai registre et appelé par GraphToolBox : l'appel
  atteint l'exécution de SystemdReadNode, qui refuse explicitement la garde absente.
  Ce témoin ne se contente pas de vérifier une fonction présente dans le code.
- Les dix témoins précédents du nœud et les sept parseurs purs restent joués : secrets,
  lectures en échec, propriétaire inconnu/disparu, lib observée, injection, garde et argv SSH.

Les 26 cas sont ciblés : ce n'est pas une nouvelle passe entière d'auteur. La lib entière
et les e2e généraux restent au pousseur. Aucun chemin du lot n'impose de suite supplémentaire
via `tools/poste/required_suites.txt`.

## Qualification exacte et reprise

Worktrees sur tablette et luciepc : `~/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r3`.
À luciepc, branche locale suffixée `-pc`, avancée seulement sur un SHA figé et propre.
Target de session : `~/.cache/rag3weaver-build/target-t0w3r`, repris par la garde de provenance
sans partager les empreintes des worktrees. Lib épinglée des passes :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.

Journaux dans `~/.cache/rag3weaver-build/journaux-t0w3r/` :
`r3-red-eb4bcddf05.log`, `r3-green-0725256bea.log`, puis `r3-green-final.log`
et `r3-check-features.log` pour la tête finale. Ce dernier porte le SHA exact, l'état propre
et le verdict du script sur les neuf jeux, dont nect4r. Les builds/tests passent sous
`poste cpu`, mémoire bornée à 32G, timeout et `-j8` pour cargo.

Redépôt normal : id `t0w3r-p0-systemd-node-r3`, branche homonyme, témoin
`systemd_node_is_counted_with_glob_and_exposes_its_exact_ports_and_tool_schema`, suite `lib`,
attestation exacte obligatoire. Pas de modification de la branche r2 ni de force push.
Après dépôt, lire queue/log/landed et la boîte t0w3r-main ; après atterrissage,
confirmer PR fusionnée, ancêtre réel de master et diff posé avant de fermer le ticket.

Aucun service réel observé, démarré, arrêté ou modifié. Les hôtes, unités et secrets des
fixtures sont factices. Les opérations du coffre et les décisions réservées à Lucie restent en attente.
