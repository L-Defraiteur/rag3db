# Un gros modèle qui décide, un petit qui explore et écrit

28 novembre 2026, 11 h. Vision de Lucie (un rêve de la nuit, mûri au matin avec un autre assistant), mise en plan
concis avant tout code. Elle prolonge le ticket « Des mains locales pour le gros modèle » (27 novembre).

## L'idée

Le gros modèle prépare les tâches, arbitre et garde l'autorité sur l'architecture. Le petit modèle explore, implémente,
corrige et lance les tests. L'hôte tient ce que chacun connaît du code. Le gros ne reçoit que ce qui a changé, au moment
où il doit décider ; il peut refuser un diff, et le petit doit alors se corriger avant de continuer.

On ne synchronise pas les conversations des deux agents, mais **leur connaissance du code** : la mémoire du code est
reconstructible par l'index, seule l'interprétation reste au modèle.

## Ce qui existe déjà

- L'index : les scopes, leurs relations, leurs fichiers.
- La réécriture du contexte par paquets, qui ménage le cache ; la mise de côté des grosses sorties.
- L'atterrissage du tour : un commit par tour, donc le diff exact de chaque tâche.
- La porte et son juge, qui valident sans humain ; les nœuds d'instantané, qui annulent.
- La main d'édition sur un scope (ticket du 27 novembre) ; le nœud d'attente (ticket « L'hôte ne répond plus pendant un
  travail lourd ») ; la règle « Appris : … Ensuite : … » ; l'archiviste pour la mémoire longue.

## Ce qui est neuf

1. **Une proposition de modification, pas une écriture directe.** Le diff du petit est appliqué à titre provisoire (les
   tests doivent tourner sur le vrai état), annulé par l'instantané s'il est refusé ; le petit reçoit le motif, et ce
   qui dépend du diff attend le verdict.
2. **Un niveau de surveillance calculé par le code**, à partir de ce que le parseur sait :

   | Changement | Surveillance |
   |---|---|
   | le corps d'une fonction change, sa signature non, tests verts | validé seul |
   | une signature publique ou un symbole exporté change | revue du gros modèle |
   | un module neuf, une dépendance neuve (`Cargo.toml`, `package.json`) | décision du gros modèle |
   | deux échecs de suite | rendu au gros modèle |

   Le gros modèle peut durcir ces règles pour une tâche, quand il la prépare.
3. **Un registre de connaissance par agent**, tenu par l'hôte hors du contexte : pour chaque scope, la révision connue
   (une empreinte de son texte) et la forme (entier ou résumé). Il dit quoi **ajouter** au contexte, jamais quoi y
   réécrire.
4. **Le contexte du gros, en ajout seul pendant un tour.** Les lectures et diffs du petit attendent dans une file et ne
   sont ajoutés qu'aux points de décision (un diff à juger, une question). Scope inconnu : entier ou résumé. Scope connu :
   son diff seul. Scope inchangé : rien.
5. **La compaction en fin de tour, sans modèle.** L'hôte reconstruit, par l'index, la dernière version des scopes
   touchés et recommence un journal en ajout seul. Le cache n'est perdu qu'une fois par tour.
6. **Deux objets par tâche :**
   - **le résumé d'un scope** (ce qui existe) : versionné avec le scope, invalidé quand il change, réutilisable par
     toutes les sessions ;
   - **le cheminement d'une tâche** (pourquoi ça a changé) : l'hôte remplit les faits (scopes lus et modifiés,
     révisions avant et après, diff, tests) ; le petit n'écrit que l'interprétation (pourquoi, comment, pistes écartées,
     doutes).
7. **Rouvrir ce qui a été compacté** : `expand_task(id)`, `read_scope(id, révision)`, `get_task_diff(id)`,
   `compare_scope(id, de, à)`. Le gros peut reprendre la main sans refaire l'exploration, et la rendre au petit.

Trois mémoires, chacune avec son cycle de vie : celle du code (l'index, reconstructible), celle des modifications (les
cheminements), celle des décisions (le contexte du gros, compacté par tour).

## Tout en graphe, en briques minimales

Lucie, 28 novembre : « il faut que ce soit un graphe, encore une fois, que tout soit des briques minimales qu'on sache
réajuster, réordonner si ça ne nous plaît pas ». Rien de ce plan n'est un bloc de code fermé : chaque point est un nœud
ou une table déclarée, et la boucle est un gabarit qu'on modifie dans l'éditeur sans recompiler.

**Les briques** (✓ existe, ○ à faire) :

| Brique | Rôle |
|---|---|
| ✓ `LlmNode` à `response_schema` | le petit qui propose ; le gros qui juge ; le petit qui écrit le cheminement |
| ✓ `SnapshotSessionNode` / `SnapshotUndoNode` | poser l'instantané avant d'appliquer ; annuler un diff refusé |
| ✓ `RunCommandNode` | les tests du fichier touché |
| ✓ `Route`, `ConditionNode`, `ForEachNode` | aiguiller sur un verdict, une classe, un nombre d'échecs |
| ○ `ApplyProposalNode` | appliquer un diff à titre provisoire, rendre sa révision avant et après |
| ○ `ClassifyChangeNode` | dire, par le parseur, ce que le diff touche : corps, signature, export, module, dépendance |
| ○ table `supervision.json` | classe de changement → validé seul, revue, décision, rendu ; surchargeable par tâche |
| ○ `ListenNode` | attendre un verdict (le nœud d'attente) |
| ○ `KnowledgeNode` | lire et mettre à jour le registre de connaissance d'un agent |
| ○ `DeltaNode` | pour un scope et un agent : entier, résumé, diff ou rien |
| ○ `AppendContextNode` | ajouter à la fin du journal du gros, jamais au milieu |
| ○ `CompactTurnNode` | reconstruire par l'index la dernière version des scopes touchés, recommencer le journal |
| ○ `ScopeSummaryNode` | le résumé d'un scope, mis en cache par révision |
| ○ `TaskTrailNode` | assembler un cheminement : les faits par l'hôte, l'interprétation par le petit |
| ○ graphes-outils `expand_task`, `read_scope`, `get_task_diff`, `compare_scope` | rouvrir ce qui a été compacté |

**Le graphe par défaut** (`small_hand_turn.mmd`), une proposition à réordonner :

```mermaid
graph LR
    task["la tâche du gros"] --> hand["LlmNode petit : proposer un diff"]
    hand --> snap["SnapshotSessionNode"] --> apply["ApplyProposalNode"] --> tests["RunCommandNode : tests"]
    tests --> classify["ClassifyChangeNode"] --> policy{"supervision.json"}
    policy -->|validé seul| accept["accepté"]
    policy -->|revue · décision| delta["DeltaNode"] --> append["AppendContextNode"] --> judge["LlmNode gros : verdict"]
    judge -->|oui| accept
    judge -->|non, motif| undo["SnapshotUndoNode"] --> fails{"deux échecs ?"}
    fails -->|non| hand
    fails -->|oui| escalate["rendu au gros, avec lectures, tentatives et motifs"]
    accept --> knowledge["KnowledgeNode"]
    knowledge -->|fin du tour| trail["TaskTrailNode"] --> compact["CompactTurnNode"]
```

Changer la politique, c'est éditer la table ; tester avant ou après la classification, c'est déplacer un fil ; ajouter
un relecteur, c'est un nœud de plus devant le juge. Chaque brique a son témoin, par un vrai hôte, rouge d'abord.

## L'ordre, chaque étape mesurée

0. **Mesurer le gros modèle seul** sur le banc : coût par tâche, taux de cache, qualité. Sans cette base, on ne saura
   pas si l'architecture paie.
1. **La main d'édition** du ticket du 27 novembre, avec les propositions et la surveillance calculée : le gros ne voit
   plus que les diffs.
2. **Le registre**, la file de synchronisation, le contexte en ajout seul, la compaction de fin de tour.
3. **Les cheminements** de tâche et les outils pour rouvrir.
4. **Les règles de surveillance** posées par le gros à la préparation d'une tâche ; la reprise de la main dans les deux
   sens.

Chaque étape ajoute des briques du tableau ci-dessus et les branche dans le graphe par défaut.

## Ce qui dira que ça marche

À qualité égale sur le banc, le coût par tâche baisse nettement, et le cache du gros modèle reste au-dessus de 80 %
pendant un tour.

## Une réserve

Un petit modèle explore moins bien : le gros garde ses propres outils de lecture et peut aller voir lui-même. Le taux de
cache réel dépend aussi du fournisseur (sa durée de vie du cache, sa politique d'éviction) et du délai entre deux appels.

## Précisions du 29 novembre : le petit, les yeux et les mains du gros

Lucie, 29 novembre 2026, au vu du registre de novembre : sur 3 216 appels de 3.8 Flash, au prix catalogue, l'entrée
hors cache fait 57 % du coût, l'entrée relue du cache 30 %, la sortie 13 % (un peu plus en comptant la réflexion, que
le registre ne comptait pas encore). Un appel moyen lit environ 30 000 jetons pour en écrire 230 : **ce qui coûte, ce
sont les résultats des outils de lecture, qui entrent dans le contexte et y restent.**

### Le gros n'a plus d'outils bruts

1. **Deux gestes, sous forme de questions** : « regarde » (une question sur le code) et « fais » (une intention de
   modification). Aucun résultat d'outil brut n'entre dans le contexte du gros.
2. **Le petit est un agent libre** : sa propre boucle, ses outils (lire, chercher, l'index, lancer une commande), son
   propre contexte, aussi gros qu'il le faut, puisqu'il coûte peu (six fois moins en ligne, rien à luciepc).
3. **Une lecture** rend au gros le rapport du tour du petit (ci-dessous).
4. **Une écriture** : le gros voit le diff se produire et dit oui ou non. Sur un non, le petit reçoit le motif,
   l'instantané annule, il recommence (la boucle `small_hand_turn.mmd`, inchangée).
5. **Au tour suivant**, le gros ne voit plus le diff, seulement le rapport du travail accepté.

Ceci remplace la réserve de fin de page : le gros ne garde pas ses outils de lecture ; il peut rouvrir ce qui a été
lu (`expand_task`, une plage de lignes par `read_scope`), mais toujours par une demande, jamais par défaut.

### Le rapport du petit, en trois couches

| Couche | Auteur | Contenu | Dans le contexte du gros |
|---|---|---|---|
| **Ce qu'il a fait** | l'hôte, sans modèle | une ligne par appel : outil, cible (`fichier:lignes`, requête, commande), issue (lu, n résultats, vert ou rouge) ; regroupées au-delà d'un seuil (« 14 lectures dans `src/teammate/` ») | oui, compact |
| **Ce qu'il en conclut** | le petit, à la fin de son tour | la réponse à la question ou le sens du diff, avec ses références (`fichier:lignes`, scope et révision), les pistes écartées, les doutes | oui |
| **Sa réflexion** | le modèle | le brut, un fichier par tour (`thinking/turn-<n>.md`, lot `keep-thinking`) | non ; rouvrable par `expand_task` |

La première couche est la vérité de ce qui s'est passé : exacte, gratuite, et un modèle ne réfléchit pas toujours ce
qu'il fait. La réflexion n'est pas résumée à part : ce qui compte dedans (doutes, pistes écartées) remonte par la
deuxième couche, et un second résumé, du petit sur lui-même, serait moins fiable que le premier.

### Le cache : reprendre d'avant le diff

Le cache des fournisseurs marche par préfixe : ce qui a déjà été envoyé en tête d'une requête est relu du cache si la
suivante commence pareil.

- appel n : `[consignes · tours précédents · rapport k−1 · diff k]` → « oui »
- appel n+1 : `[consignes · tours précédents · rapport k−1 · rapport k · …]`

Tout jusqu'au rapport k−1 est un préfixe déjà envoyé, donc relu du cache. On ne perd que le diff, payé une fois ; le
rapport neuf entre plein tarif, mais il est petit. Le contexte du gros ne grossit que de rapports : la compaction de
fin de tour (point 5) devient rare.

**À mesurer avant de construire** (étape 0) :

- la durée de vie du cache, quelques minutes chez Google, plus longue chez DeepSeek (sur disque) : un petit qui
  travaille dix minutes entre deux appels du gros peut la dépasser ;
- les signatures de pensée de Gemini 3 : retirer le diff, c'est retirer ensemble l'appel d'outil et sa réponse, sans
  morceau orphelin ;
- la qualité : un gros qui ne voit jamais le code brut décide-t-il aussi bien ? Seul le banc le dit.

### Les briques en plus

| Brique | Rôle |
|---|---|
| ○ graphes-outils `look` et `do` | les deux gestes du gros : une question, une intention ; chacun lance un tour du petit et rend son rapport |
| ○ `TurnTraceNode` | la première couche : les appels du tour du petit, par l'hôte, regroupés |
| ○ `TurnReportNode` | la deuxième couche : `LlmNode` petit à `response_schema` (réponse, références, pistes écartées, doutes) |
| ○ `RewindContextNode` | retirer du journal du gros le dernier bloc provisoire (le diff jugé), puis ajouter le rapport |

### Des rapports vérifiables, et aucune modification qui échappe au jugement

Lucie, 29 novembre 2026 : « il faut qu'on sache juger les résumés ».

**Des citations que l'hôte vérifie.** Chaque affirmation du rapport porte sa preuve : le fichier, les lignes, et le
tout petit bout de code exact (deux ou trois lignes). L'hôte relit chaque citation dans le fichier, à la révision dite,
sans modèle ; une citation qui ne correspond pas renvoie le rapport au petit avec la liste des citations fausses. Les
fichiers et lignes touchés viennent de la première couche, écrite par l'hôte. Reste invérifiable l'interprétation :
c'est le gros qui la juge, et il peut rouvrir.

**Une modification annoncée, et un filet de rattrapage.**

- **La voie normale** : le petit modifie par l'outil d'édition, ou annonce qu'une commande va modifier le code
  (`code_edit: true` sur l'appel, avec les fichiers attendus). L'hôte sait alors qu'il doit attendre le diff : il le
  constate à la fin de l'appel, et le tour du petit s'arrête sur la demande d'accord, **en synchrone**, avant que rien
  ne dépende de la modification.
- **Le filet** : après chaque outil qui rend la main, et à chaque pas pour ce qui tourne en fond (un serveur, un
  générateur, un formateur), l'hôte compare l'espace de la tâche à l'instantané d'avant. Un changement qui ne vient pas
  d'une édition annoncée (un `sed`, un script, un `cargo fmt`) devient lui aussi une **demande d'édition avec accord** :
  même diff, même table de surveillance, même annulation par l'instantané s'il est refusé. Le rapport dit l'écart entre
  l'annonce et le constat.

Ainsi les faits viennent de l'hôte, les citations sont vérifiées, et aucune modification n'échappe au jugement, quel
que soit l'outil qui l'a faite. L'annonce sert à attendre au bon moment ; le filet sert à ne rien laisser passer.

| Brique | Rôle |
|---|---|
| ○ `VerifyCitationsNode` | relire chaque citation `fichier:lignes` du rapport à sa révision ; rendre les fausses |
| ○ `DetectChangesNode` | le diff de l'espace de la tâche contre l'instantané, après chaque outil et à chaque pas ; l'écart avec ce qui était annoncé |

**Correction du 30 novembre : l'instantané de fichiers est neuf.** `SnapshotSessionNode` et `SnapshotUndoNode`, comptés
plus haut comme « les nœuds d'instantané, qui annulent », portent sur les sessions de synchronisation des entités du
catalogue ; ils ne touchent aucun fichier. L'instantané de l'espace d'une tâche est une brique à faire :
`WorkspaceSnapshotNode` écrit l'arbre de l'espace dans un index et un magasin d'objets privés, sous le dossier d'état
de la tâche (le magasin du dépôt n'est que lu, en alternat, et ne reçoit aucun objet) ; `DetectChangesNode` compare
l'espace à cet arbre ; `WorkspaceRestoreNode` remet les seuls chemins du diff. Dans le graphe `small_hand_turn.mmd`,
ce sont eux qui prennent la place de `SnapshotSessionNode` et de `SnapshotUndoNode`.
