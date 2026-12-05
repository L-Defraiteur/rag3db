# Les jeux chargeables : figer la liste d'un serveur au chargement, dire un outil absent, lire les tables une fois par tour

- **État** : ouvert — suites de la relecture d'archi du lot M1 du client MCP, non traitées dans ce lot.
- **Famille** : produit
- **Gravité** : coût — un tour attend `tools/list` de chaque serveur chargé ; un jeu qui nomme un outil absent passe en silence.
- **Atteignable en service** : oui — dès qu'une tâche charge un serveur MCP déclaré, ou un jeu de `teammate/tool_sets.json`.
- **Touche rag3weaver** : oui — `src/daemon_host/tool_set_loading.rs`, `src/mcp_client.rs`.
- **Pour** : nect4r-2
- **Signalé par** : archi, relecture de `a700d467c7` (5 décembre 2026), branche `nect4r-2/05-12-2026-mcp-client`.
- **Ouvert le** : 5 décembre 2026.

## Ce que c'est

Trois suites, non bloquantes, de la relecture du mécanisme des jeux chargeables. Les défauts bloquants ont été
corrigés dans le même lot, rouge `88a744a739` puis vert : un outil commun à deux jeux, et une erreur qui ouvrait les
jeux au lieu de les fermer. La raison d'un outil écarté y est aussi gardée en structure, `(outil, raison)`.

## La demande

1. **Figer la liste des outils d'un serveur au chargement.** Aujourd'hui, `defs_with_tool_sets` relit `tools/list` à
   chaque tour. Le cache se perd si le serveur change sa liste, et un serveur qui pend fait attendre le début de chaque
   tour jusqu'à `timeout_s`.
   - Garder dans `loaded_sets.json`, au chargement, les noms et les schémas offerts.
   - Ne relire `tools/list` que sur `notifications/tools/list_changed`, ou sur un nouveau `load_tools`.
   - Cela suit la règle de mémoire : figé pour tout le ticket.
2. **Dire un outil absent.** Un jeu de la table qui nomme un outil qu'aucun backend ne sert passe aujourd'hui en
   silence. Le dire une fois, au chargement ou dans le rapport de la boîte, comme pour les outils MCP écartés.
3. **Lire les deux tables une fois par tour.** `tool_sets()` relit `teammate/tool_sets.json` et `mcp/servers.json` à
   chaque appel d'outil, dans les trois `Etanche::call*`. Une lecture par tour suffit : la garder dans `Etanche`.

## Les témoins attendus

- Une liste figée : un serveur jetable qui change sa liste après le chargement garde l'ancienne au tour suivant, et
  rend la nouvelle après `list_changed`.
- Un serveur muet après le chargement ne retarde pas le début du tour.
- Un jeu qui nomme `nothing_here` le dit une fois.

## Pour le fermer

Les trois points faits, rouges d'abord, ou un abandon motivé point par point.
