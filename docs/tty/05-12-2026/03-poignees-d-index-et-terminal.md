# Poignées d'index et terminal : l'étude courte

*5 décembre 2026, tty. Relue par recherche. Pour ca et Lucie, avant tout code.*

## Le besoin

Lucie travaille depuis le dossier racine de son travail, qui tient plusieurs dépôts (un serveur, une webapp…). Elle
veut, depuis `rag3weaver-tty` :

1. voir au démarrage **toutes les poignées d'index ouvertes sous ce dossier**, sans rien demander ;
2. **ouvrir un worktree personnalisé** sur l'une d'elles (une branche, un commit, une PR) ;
3. qu'un agent **indexe** un dépôt ou une branche, **tienne plusieurs poignées**, et en **donne une** à un autre agent,
   qui retrouve l'index sans le refaire.

Les sessions qui se trouvent et se parlent (archi) et les serveurs MCP externes (nect4r-2) ont leur propre chantier.

## Les règles posées

- **Un index par dépôt git, jamais d'index mêlé** (Lucie) : `index` sur un dossier qui tient plusieurs dépôts répond
  par leur liste et propose un index par dépôt (recherche, `repos_under`, `mixed_index_refusal`).
- **Le catalogue de départ** (archi) : rien de neuf n'est offert d'office ; une poignée est une **référence**, qu'on
  ouvre par le menu générique (`show_menu`) et sur laquelle on agit (`act`).

## La poignée d'index

Une **référence opaque**, de la même famille que la référence de fichier (`file:<source>/<chemin>@<16 hex>`) :

```
index:<source>@<couche>[#<rang>]
```

- `<source>` : **opaque**. Aujourd'hui l'id du backend servi par l'hôte (celui de `/describe`), **résolu au chemin réel
  du worktree avant tout jugement de droits** : deux poignées qui nomment le même index par un lien et par son chemin
  réel sont la même. Demain, l'identité d'un dépôt de l'organisation, servie par l'index hébergé et interrogée à
  distance (URL distante normalisée et commit racine, § 7 d'archi, `docs/rag3weaver-archi/05-12-2026/06-…`) : rien
  dans la forme n'y fige un backend local, la résolution au moment de l'usage l'accueille ;
- `<couche>` : la vue (`backend`, `refs/heads/<branche>`, `worktree:<chemin>`), le mot du code (`ViewRequest { layer,
  rank? }`) ;
- `#<rang>` : facultatif, une génération publiée précise ; sans lui, la dernière. **Toute réponse d'un outil lu par
  une poignée dit le commit qu'elle sert** : l'agent sait ce qu'il a lu, et l'index hébergé, qui épingle par commit, s'y
  raccorde.

Pas de registre : l'hôte la résout à chaque usage, et la refuse en la nommant si la source n'est pas dans les droits de
l'appelant ou n'est plus servie. **La restriction au diff ne vit pas dans la poignée** : `base` et `head` sont dans
l'objet vue de l'appel (`view: {layer, rank?, base?, head?}`, note de recherche du 5 décembre) ; si `head` n'est la tête
d'aucun worktree indexé, la recherche refuse et nomme `open_view {repo, base: <head>}`.

## Les pièces

1. **`GET /indexes?under=<dossier>`** (l'hôte) : parcourt les dépôts sous le dossier par `repos_under` (profil
   `listing`, une seule fonction, pas de second parcours) ; pour chaque dépôt, les backends servis dont la racine y est,
   leurs vues, l'état de leur index et la poignée de chacune ; les worktrees d'un même dépôt groupés par `common_dir` ;
   une liste coupée dit sa borne (`Truncation::text`). **Filtrée par les droits de l'appelant** : un agent n'apprend
   pas l'existence d'un index qu'il ne pourrait pas ouvrir.
2. **Au démarrage du terminal**, dans un dossier racine : cette liste, une ligne par dépôt (nom, branche, état de
   l'index, poignée courte). Rien n'est indexé sans qu'on le demande.
3. **Une session tient plusieurs poignées** : la liste côté hôte ; les outils de lecture prennent `view` (déjà là) et,
   pour changer de backend, une poignée entière ; l'attache du client mince à un seul manifeste reste le défaut. **Un
   seul point de routage** : la règle « une vue va au backend qui la porte » (`daemon_host/view_route.rs`, lot de
   recherche `recherche-view-reading`) sert aussi la poignée vers un autre backend. Une règle, deux entrées, jamais un
   second routage.
4. **Donner une poignée** : une chaîne dans un message (`send_to_session`, un échange déclaré) ; l'autre agent la
   passe à `use_view` ou à un appel de lecture. La découverte parent → enfant par `views {}` (recherche) en est le cas
   particulier.
5. **Le worktree personnalisé** : `open_view` gagne `repo` (quel backend, quand la racine en tient plusieurs), `base`
   (branche, SHA, PR) et `reuse` (reprendre une branche existante) ; le dossier de la session, la branche neuve et les
   refus actuels restent. Au menu d'une poignée d'index : « ouvrir un worktree ici ».
6. **Le menu d'une poignée d'index** (gabarit `templates/teammate/menus/index.json`, forme d'archi) : chercher
   (`search_code`), ouvrir un worktree (`open_view`), l'état de l'index, l'estimation (`estimate`, décidé par Lucie).

## L'ordre

1. La route et le terminal (pièces 1 et 2), sur `repos_under` atterri : le premier usage réel.
2. `open_view` avec `repo`, `base`, `reuse` (pièce 5).
3. La poignée comme référence, son menu, plusieurs poignées par session, le don (pièces 3, 4, 6), après le resolver
   générique d'archi.

Chaque pièce : un rouge d'abord, sur des dépôts jetables ; le chemin idéal de l'agent écrit avant son témoin (méthode de
banc) ; jamais le dossier de travail de Lucie.

## Ce qui reste ouvert

- La forme exacte du don entre agents qui ne se connaissent pas (dépend des sessions qui se trouvent, archi).
- Les droits : un seul point d'accroche, la résolution de la référence au moment de l'usage ; la politique elle-même
  viendra à la fin, générique (consigne de Lucie).
