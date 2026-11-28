# L'instance d'un gabarit, et un graphe créé de zéro : cadrage

28 novembre 2026, session everything declarative. Points 6 et 8 du ticket du 26 novembre (« Éditer un graphe : ports
typés, valeurs sur les entrées, nœud valeur, formulaire d'un nœud-graphe »). Page à soumettre à Lucie avant tout code :
l'instance touche à ce qui vit dans le backend.

## Ce qui existe aujourd'hui

- **Un outil est un fichier.** Le manifeste d'un backend attache un outil à un `.mmd` : `"archive": {"graph":
  "graphs/archive.mmd", "policy": …}`. Ses réglages sont ses `%% param`, typés, avec ou sans défaut ; un appel les donne
  en arguments, le temps d'une exécution.
- **L'éditeur modifie un brouillon** (lots du 28 novembre) : les ports en cibles, les widgets, le formulaire d'un
  nœud-graphe. `POST /ide/graphe/edit` applique les modifications au `.mmd` ligne par ligne et vérifie le texte comme au
  chargement, mais **n'écrit rien** : « Enregistrer » attend de savoir *où* écrire.
- **Deux précédents de surcouche** : les prix (`prices.json` de l'utilisatrice sur le gabarit livré, clé par clé) et les
  invites de l'équipier (un fichier de l'utilisatrice remplace le livré). Et le cadrage du 24 novembre : un manifeste
  attaché en surcouche (`"extends"`), validé par c7, non encore codé.

## 1. L'instance

**Ce qu'elle est** : un graphe actif, c'est-à-dire un gabarit (le `.mmd`) **plus** ce qui lui est propre dans ce
backend. Deux instances du même gabarit peuvent vivre côte à côte avec des réglages différents.

**Où elle vit** — recommandation : **un fichier par instance**, `instances/<id>.json`, dans le dossier des déclarations
du backend, qui est déjà un dépôt git (une tâche lit ses déclarations au commit de son ouverture). Ainsi l'instance est
versionnée avec le reste, se lit et se diffe comme un texte, et voyage avec le backend. L'autre voie, une entité dans la
base du backend, la rendrait requêtable mais invisible dans un diff ; je ne la recommande pas pour l'identité et les
valeurs, seulement, plus tard, pour l'historique des exécutions (déjà journalisé par l'hôte, à relier par l'id).

**Ce qu'elle porte** :

```json
{
  "id": "inst-archiviste-7f3a",
  "template": { "graph": "builtin:backends/memory/graphs/archive.mmd", "version": "<hash du blob git du .mmd>" },
  "values": { "candidates": 8, "decide.candidates": 3 },
  "value_nodes": { "n": 5 },
  "owner": "agent:archiviste",
  "triggers": []
}
```

- **`id`** : stable, il survit aux relances, comme une clé d'agent ; frappé par l'hôte à la création.
- **`template.version`** : le hash du blob du `.mmd` au moment de l'épinglage. Il désigne un texte exact, sans dépendre
  d'un numéro qu'il faudrait tenir.
- **`values`** : les `%% param` changés, et ceux de ses sous-graphes en chemin pointé (`decide.candidates`, le même
  chemin que la route `node=` du 28 novembre). Seuls les réglages changés y sont : le reste suit le gabarit.
- **`value_nodes`** : la valeur de ses `ValueNode`.
- **`owner`** et **`triggers`** (un nœud d'attente branché sur la CI…) : déclarés ici, mais leur mécanique est un lot à
  part.

**Comment un outil la désigne** — recommandation : l'attache d'un outil accepte `"instance": "<id>"` à la place de
`"graph"`. Un outil attaché à un fichier, comme aujourd'hui, reste valable : c'est une instance éphémère, ses réglages au
défaut. Aucune migration forcée.

## 2. Où va une valeur changée

Les trois niveaux du ticket, et ce que chacun écrit :

1. **L'exécution** : des arguments pour une passe, rien d'écrit (c'est l'appel d'un outil aujourd'hui).
2. **L'instance, par défaut** : « Enregistrer » dans l'éditeur écrit **les valeurs** du brouillon dans
   `instances/<id>.json`, puis un commit des déclarations. Le `.mmd` ne bouge pas.
3. **Le gabarit**, sur un choix explicite (« Enregistrer comme nouvelle version du gabarit ») : le texte du brouillon,
   déjà produit ligne par ligne, écrit dans le `.mmd`, puis un commit. Un fil ajouté ou retiré est un changement de
   structure : il n'a pas de place dans `values`, il va **toujours** au gabarit.

**Un gabarit livré** (`builtin:`) ne s'écrit jamais en place : « nouvelle version » en fait d'abord une copie dans le
backend, comme le fait aujourd'hui une surcharge d'invite.

## 3. Une nouvelle version du gabarit

À l'ouverture, l'hôte compare le hash épinglé au `.mmd` du moment :

- **Inchangé** : rien à faire.
- **Changé, sans toucher ce que l'instance règle** — mêmes `%% param` (nom, type, bornes) pour chaque clé de `values`,
  mêmes nœuds pour `value_nodes` — : l'instance **suit d'elle-même** et réépingle la nouvelle version, en le disant
  (journal, nouveautés de l'instance).
- **Changé sur un réglage qu'elle porte** (un paramètre renommé, retypé, retiré) : l'instance reste sur sa version
  épinglée et une ligne « À intervenir » propose **le diff à accepter**, comme une mise à jour de dépendance : le diff du
  `.mmd` entre les deux versions, et ce que deviennent ses valeurs.

## 4. Un agent qui modifie son propre workflow

Il modifie **son instance**, jamais le gabarit, et seulement à l'acceptation de l'utilisatrice (la carte d'accord
existante). Si la modification fait ses preuves, il propose de **la promouvoir en gabarit** : nouvelle version du `.mmd`,
que les autres instances recevront par la règle du point 3.

## 5. Un graphe créé de zéro (point 8)

- **Où** : `graphs/<nom>.mmd` dans le backend où il est créé, enregistré comme gabarit du backend (une entrée du
  manifeste), et sa première instance créée au premier lancement.
- **La position des nœuds** dans `graphs/<nom>.layout.json`, à côté (choix de Lucie du 26). Un nœud sans position (ajouté
  par un agent, ou un graphe existant sans fichier de layout) est placé par l'éditeur, comme aujourd'hui.
- **L'en-tête est généré** : les entrées laissées libres et marquées `editable` deviennent les `%% param` (type, défaut,
  bornes, description), les sorties exposées le `%% result`, le nom et la description viennent d'un petit formulaire.
- **Le texte fait foi** : la première écriture produit le `.mmd` ; les suivantes passent par l'édition ligne par ligne
  du 28 novembre, si bien qu'un `.mmd` modifié à la main ou par un agent se rouvre et se réécrit sans perdre ses
  commentaires.
- **Un brouillon** : un graphe qui ne se charge pas (fil entre types incompatibles, réglage obligatoire libre) s'écrit
  avec `%% draft` en tête ; l'hôte ne l'attache ni ne l'instancie, et l'éditeur dit ce qui manque.
- **Un agent** crée un graphe par le même chemin : un outil `create_graph` qui écrit le même `.mmd`, validé pareil.

## Ce que je demande à Lucie

1. **Un fichier par instance** dans les déclarations du backend, versionné par git, plutôt qu'une entité en base ?
2. **Le hash du blob** comme version épinglée, plutôt qu'un numéro de version ?
3. **Un fil ajouté ou retiré va toujours au gabarit** (ce n'est pas une valeur) : d'accord ?
4. **La règle de suivi** : suivre seul si les réglages portés n'ont pas changé, sinon le diff dans « À intervenir » ?
5. **Un outil attaché à un fichier** reste valable (une instance éphémère), sans migration : d'accord ?
6. **`%% draft`** comme marque d'un brouillon enregistré ?

## Les réponses de Lucie (28 novembre 2026, 20 h 2x, par l'orchestration)

1. **Où vit l'instance** : `instances/<id>.json` dans les déclarations du backend, versionné par git, **et c'est la source
   de vérité**. Lucie aurait préféré la base, mais la nôtre est expérimentale. Les instances sont **aussi indexées dans la
   base du backend** (une entité `Instance`), comme une vue reconstruite depuis les fichiers, pour les lister et les
   chercher. Le jour où la base aura fait ses preuves, on pourra inverser.
2. **La version épinglée** : l'empreinte du blob, **avec un index d'itération** lisible — le n-ième changement du `.mmd`
   dans l'historique git du gabarit, calculé par l'hôte, jamais tenu à la main. Affichage : « v7 · 28 nov. · a1b2c3 ».
3. **Un fil ajouté ou retiré** ne va pas au gabarit d'origine : une modification de structure crée **un gabarit dérivé
   propre à l'instance** (une copie dans le backend, épinglée par elle). Promouvoir, c'est reverser cette copie dans le
   gabarit d'origine.
4. **Le suivi d'une nouvelle version** : oui. « À intervenir » montre que c'est interactif, **mais le produit est fait pour
   tourner seul sur la durée** : rien n'attend un humain. En cas de conflit, l'instance continue sur sa version épinglée,
   une ligne « À intervenir » propose le diff, et **une règle déclarée peut confier la fusion à un agent et l'accepter
   seule**. Une proposition non traitée ne bloque jamais.
5. **Un outil attaché à un fichier** reste valable comme instance éphémère, sans migration : oui.
6. **`%% draft`** : oui.
7. **`nom type` sans défaut** (question venue du point 9 du ticket) : **refusé dès le chargement, comme une erreur de
   compilation**, avec le message « donne-lui un défaut, ou marque-le obligatoire ».

Ce que ces réponses changent plus haut :
- au point 1, l'entité `Instance` en base est une **vue reconstruite** depuis les fichiers, pas une seconde vérité ;
- au point 2 (« Où va une valeur changée »), le niveau 3 n'écrit plus le gabarit d'origine : une modification de
  structure crée le **gabarit dérivé** de l'instance ; « nouvelle version du gabarit » devient « promouvoir » ;
- au point 3, la version s'affiche avec son index d'itération, et un conflit ne bloque rien : une règle peut confier la
  fusion à un agent.

## L'ordre des lots, une fois validé

0. **`nom type` sans défaut refusé au chargement** (réponse 7), seul ou avec le point 5 du ticket.
1. **L'instance en lecture** : le fichier, son schéma, l'outil qui la désigne, l'hôte qui l'ouvre et applique ses
   valeurs, l'entité `Instance` reconstruite en base, la version « vN · date · empreinte ». Témoin par un vrai hôte :
   deux instances du même gabarit, deux réglages, deux résultats.
2. **« Enregistrer » dans l'éditeur** : les valeurs du brouillon écrites dans l'instance ; un fil ajouté ou retiré crée
   son gabarit dérivé.
3. **Le suivi d'une nouvelle version** du gabarit, la ligne « À intervenir » du diff, et la règle déclarée qui confie la
   fusion à un agent.
4. **Le graphe de zéro** : la création, le `layout.json`, `%% draft`, l'outil `create_graph`.
5. **Les instances d'un agent** et la promotion en gabarit.
