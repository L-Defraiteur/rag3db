# La règle du catalogue : ce qu'un agent reçoit d'office, et le reste qui se découvre

*5 décembre 2026, archi. Règle fixée par Lucie (relayée par c7), écrite par la session qui tient le catalogue.*

## La règle

**Le catalogue de départ d'un agent** (ce que le fournisseur voit déclaré à chaque tour, sans rien charger) contient,
et seulement :

1. **`search_code`** ;
2. **l'indexation et les cartes de l'index en cours** (sa progression) ;
3. **les outils de code de base** : `run_command` (avec son option `background: true`, dont la fin est poussée d'elle-même
   dans la boîte de l'agent) et **`tail`** (la fin d'une poignée de commande, sans bloquer, avec son code de fin),
   `read_file`, `list_files`, `glob`, `grep_files`, et `edit_file` seul pour l'édition ;
4. **deux outils génériques de poignées**, toujours là, valables pour toute référence de tout genre :
   - **ouvrir le menu** d'une référence (lecture, sans effet) ;
   - **agir** sur une référence (une action de son menu, revalidée et contrôlée par l'hôte au moment d'agir).
   Leurs noms sont à qualifier avec le contrat des références de Codex (`showMenu`,
   `visions/maquettes/objets-et-actions.md`).

Les outils qui tiennent la boucle du pas (`step_done`, `report`, `edit_plan`, `notify_user`) ne sont pas des outils
de travail : ils restent offerts au pas de l'équipier, hors de cette règle.

**Le reste se découvre**, par trois voies et une seule implémentation par action :

- **une référence rendue par un résultat** : `read_file` sur un document vérifié (XLSX, PDF, DOCX…) ne le lit pas comme
  du texte ; il rend une référence et l'indication des une ou deux actions les plus probables. L'agent agit sur elle
  par l'outil générique, **sans qu'aucun outil soit ajouté au catalogue** (Lucie a écarté l'ajout d'outil à la
  découverte). La forme de la référence de fichier, posée par codeparsers (`codeparsers/read-file-bytes`,
  `d627081f9e`) : `file:<source>/<chemin>@<16 hex>`, `<source>` = `code::source_id`, les 16 hex = début du SHA-256 des
  octets autorisés ; aucun registre ; revérifiée à l'usage dans les droits de l'appelant ;
- **le menu d'un objet** (ticket, fil, personne, index, dépôt, document) : une action qui n'a de sens que sur un objet
  se trouve dans son menu ;
- **un jeu d'outils chargé durablement** (`load_tools {set}`, pour la tâche seule, au tour suivant, dit dans le fil) :
  `read_document` n'est déclaré que si le jeu « documents » est chargé ; les jeux MCP (`slack__…`, `monday__…`) aussi.
  La forme du jeu chargeable est donnée à nect4r-2, qui la pose dans son lot (table `templates/teammate/tool_sets.json`,
  jeux MCP tirés de `templates/mcp/servers.json`, préfixe à double souligné : les noms d'outils d'OpenAI refusent le
  point).

Un **backend créé par l'agent** : sa consigne dit quel jeu d'outils il a ; ce jeu n'est pas chargé par défaut.

## Les quatre conditions (validées par Lucie)

1. **Le menu donne le schéma des arguments** de chaque action, et l'hôte valide avec une erreur précise (le
   fournisseur ne voit plus ce schéma).
2. **Un résultat qui rend une référence propose déjà ses une ou deux actions probables**, en une ligne, pour éviter
   l'aller-retour du menu.
3. **Une seule implémentation par action**, qu'on passe par le menu ou par l'outil chargé : mêmes gardes, mêmes
   confirmations.
4. **La faisabilité se prouve sur un modèle modeste** : banc teste avec DeepSeek (et le forfait ChatGPT en comparaison),
   sur le chemin idéal, contre le jeu chargé, avant de figer quoi que ce soit.

## Tout en gabarits

Le catalogue de départ, les jeux chargeables, les menus de chaque type d'objet (actions, libellés, schémas, actions
probables), les textes d'indice et les descriptions vivent dans des gabarits déclarés, surchargeables par la
configuration. Le Rust ne porte que le mécanisme : résoudre une référence, valider des arguments contre un schéma,
contrôler les droits, appeler l'implémentation unique. Un témoin par mécanisme, et un témoin qu'une surcharge de
gabarit change bien l'offre.

## Relevé de master (5 décembre 2026) : offert d'office aujourd'hui

**Le backend de code livré** (`templates/backends/code/backend.json`) offre d'office 17 outils : `callees`, `edit_file`,
`estimate`, `glob`, `grep_files`, `impact`, `index`, `list_files`, `navigate_symbols`, `outline`, `read_file`,
`run_command`, `schema`, `search_code`, `search_in_files`, `usages`, `wait_output`. L'hôte y ajoute `read_scope`,
`replace_lines`, `insert_lines`.

**Le pas de l'équipier** ajoute : `answer_question`, `create_backend`, `edit_plan`, `fetch`, `notify_user`,
`open_code_task`, `read_image`, `report`, `send_to_session`, `step_done`, `suggest`, `web_search`.

**Ce qui est offert d'office et ne devrait pas l'être**, selon la règle :

| Outil | Où il irait |
|---|---|
| `callees`, `usages`, `impact`, `outline`, `navigate_symbols`, `read_scope` | le menu d'un symbole ou d'un fichier rendu par `search_code` (ou un jeu « navigation ») |
| `schema`, `estimate` | le menu de l'index (décidé par Lucie pour `estimate`, 5 déc.) |
| `search_in_files` | la recherche par le sens hors index (BM25 puis creux, validée par Lucie) : une action « chercher ici » du menu d'une référence de fichier et d'une poignée de sortie, et l'option `search` sur les sorties ; ni au départ, ni supprimée |
| `replace_lines`, `insert_lines` | le menu d'une référence de fichier (décidé par Lucie, 5 déc. : seul `edit_file` d'office) |
| `create_backend`, `open_code_task` | un jeu « projet » chargé quand la tâche crée ou ouvre |
| `fetch`, `web_search`, `read_image` | un jeu « web » et le menu d'une image jointe |
| `send_to_session`, `suggest`, `answer_question` | le menu d'une session, d'un ticket ou d'une question |

**Tranché par Lucie le 5 décembre** (corrigé le même jour par c7 sur relevé du code) : au départ `run_command` et `tail` ;
`wait_output` (attendre une ligne qui correspond à un motif dans un journal, sans code de sortie) au menu de la poignée
d'une commande ou d'un journal (« attendre une ligne ») ; seul `edit_file` d'office,
ses variantes au menu d'une référence de fichier ; `estimate` au menu de l'index. Rien n'est retiré avant la preuve de
faisabilité de banc sur DeepSeek (condition 4).
