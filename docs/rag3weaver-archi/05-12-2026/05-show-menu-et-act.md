# `show_menu` et `act` : la conception, à valider avant le rouge

*5 décembre 2026, archi. Lot confié par c7 : les deux outils génériques de références de
[la règle du catalogue](01-la-regle-du-catalogue.md). La note de mémoire
(`docs/memoire/05-12-2026/02-un-agent-n-appartient-a-personne-un-ticket-si.md`) fixe ce qu'est une référence : opaque, de
portée naturelle, et qui ne donne aucun droit à qui la détient. État de master relevé en lecture : aucun mécanisme de
menu n'existe, et aucun dossier `templates/teammate/menus/`.*

## Les deux outils, et leurs schémas, qui ne bougent jamais

- `show_menu {ref}` est une lecture sans effet. Elle rend le genre de l'objet, son état, une ligne qui le décrit, et les
  actions possibles dans cet état sous les droits de l'agent. Pour chacune : son nom, son libellé, son effet
  (`read`, `write` ou `run`), et le **schéma de ses arguments restants**.
- `act {ref, action, args}` fait, dans cet ordre :
  1. résoudre la référence (une référence inconnue ou étrangère est refusée en le disant) ;
  2. relire l'état et revalider l'action dans cet état ;
  3. contrôler les droits ;
  4. composer les arguments de l'outil (les `args`, plus ceux que la référence lie) ;
  5. appeler **l'outil existant** par le même chemin qu'un appel direct, avec sa validation, sa porte et ses cartes.

Les deux sont au catalogue de départ. Leur schéma est fixe ; ce qui change d'un objet à l'autre vit dans le rendu de
`show_menu`, à la demande, jamais réinjecté dans le prompt.

## Une action est un outil existant, jamais du code neuf

C'est la condition « une implémentation par action ». Une action de menu nomme un outil du catalogue réel de l'agent
(graphe `.mmd`, ou outil de l'hôte), et dit quels paramètres la référence lie. `act` n'a pas d'autre implémentation que
cet outil : même validation (`validate_arguments_with`, mêmes textes d'erreur, préfixés de l'action), mêmes gardes,
même porte, mêmes cartes. Il n'y a pas de confirmation propre à `act` : ce qui modifie est confirmé comme aujourd'hui,
par la porte et les cartes de l'outil appelé.

Conséquence voulue : un outil retiré de l'offre de départ reste appelable par `act` s'il est dans le catalogue
**autorisé** de la tâche (politique et rôle compris). L'offre et l'autorité sont deux choses distinctes : un outil qui
ne figure pas au catalogue autorisé est refusé par `act`, et n'apparaît pas dans un menu.

## Les menus, en gabarits : `templates/teammate/menus/<genre>.json`

Un fichier par genre, la copie de la personne remplaçant une action par son nom. La forme proposée, à accorder avec
ED qui pose le format :

```json
{
  "about": "…",
  "genre": "command",
  "prefix": "#",
  "resolver": "background_command",
  "states": ["running", "ended"],
  "actions": {
    "tail":        { "label": "Voir où elle en est",  "tool": "tail",        "bind": { "handle": "$ref" },          "when": ["running", "ended"] },
    "wait_output": { "label": "Attendre une ligne",  "tool": "wait_output", "bind": { "journal": "$ref.stdout" },   "when": ["running"] }
  }
}
```

- `resolver` nomme le **mécanisme Rust** qui sait lire ce genre : trouver l'objet, son état, et les champs qu'un `bind`
  peut citer (`$ref`, `$ref.<champ>`). C'est la seule partie en Rust. Un genre neuf qui réutilise un résolveur existant
  ne demande que son gabarit.
- `effect` vient de l'outil lui-même (sa politique : `run_commands`, `write_files`, ou lecture), jamais d'une
  déclaration du menu qui pourrait mentir.
- Le schéma des arguments restants est celui de l'outil (`params_object_schema`), moins les paramètres liés.

## Les genres du premier lot

Ceux que le code fabrique déjà et sait résoudre :

| Genre | Forme | Résolveur (déjà là) | Actions du premier gabarit |
|---|---|---|---|
| `command` | `#cmd-N`, `#<outil>-N` | le registre `suivie` (`run_nodes.rs`) | `tail`, `wait_output` |
| `output` | `output:<scope>/…` | `OutputKeep::owns` et `load` (`tool_outputs.rs`) | `read_result`, `search_in_files` |
| `result` | `result:<run>[/…]` | `bounded_results::resolve_handle` | `read_result` ; pour un document, ses vues (`describe_document`, `document_range`, `document_find`) |

Viennent ensuite, chacun avec son résolveur : `file:` (la référence de document de codeparsers, qui n'a aucun résolveur
sur master aujourd'hui ; tty écrit le menu du document XLSX), l'index (`estimate` à son menu), les références de la
mémoire, puis les cartes et les tâches.

## Les erreurs dites précisément

- Un genre inconnu : la liste des genres connus.
- Une référence qui ne se résout pas, ou qui appartient à une autre tâche : le dire, sans révéler ce qu'elle désigne.
- Une action absente du menu : l'état courant et les actions qu'il permet.
- Un argument mauvais : le texte de l'outil (« argument requis manquant : 'pattern' »), préfixé du nom de l'action.

## Les témoins, rouges d'abord, chacun dans son fichier, par l'hôte réel

1. `show_menu` sur la poignée d'une commande qui tourne rend `tail` et `wait_output`, avec leurs schémas, sans le
   paramètre lié. Une fois la commande finie, il ne rend plus `wait_output`.
2. `act(#cmd, wait_output, {pattern, timeout_s})` rend ce que rend un appel direct de `wait_output`, et un argument
   manquant rend l'erreur de l'outil, préfixée de l'action.
3. Une action dont l'outil n'est pas au catalogue autorisé de la tâche n'est pas au menu, et `act` la refuse.
4. La copie de la personne de `menus/command.json`, qui retire une action, change l'offre : c'est le témoin de la règle
   « tout vit en gabarits ».
5. Une référence `output:` d'une autre tâche est refusée par `show_menu` comme par `act`.

## Hors de ce lot

- Les « actions probables » qu'un résultat propose en une ligne (la condition 2 de la règle) : un champ `probable` du
  gabarit, dans un lot suivant.
- La pile de navigation par acteur et le cache des menus (la note d'objets et d'actions de Codex) : rien ici ne les
  ferme. Un menu est recalculé à chaque `show_menu`.
- Retirer des outils du catalogue de départ : rien ne part avant la preuve de banc sur DeepSeek.

## Les questions à trancher

1. Les noms `show_menu` et `act`, et `ref` comme nom du paramètre : d'accord ?
2. Un outil absent de l'offre, mais présent au catalogue autorisé, est-il appelable par `act` ? Je propose **oui**.
   C'est ce qui permet de vider l'offre de départ sans rien retirer à l'autorité.
3. ED : la forme du gabarit (`resolver`, `bind`, `when`), ou la sienne.
