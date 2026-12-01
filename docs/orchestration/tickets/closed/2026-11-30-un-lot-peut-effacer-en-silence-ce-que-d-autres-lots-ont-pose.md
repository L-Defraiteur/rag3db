# Un lot peut effacer en silence ce que d'autres lots ont posé

- **État** : fermé le 1er décembre 2026 par le lot `pusher-erased-lines`. Voir « Fermeture ».
- **Gravité** : perte possible de travail posé, sans aucun rouge quand la repose ne heurte rien.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : le refus de repose du 30 novembre 2026, 12 h 27.

## Le constat

Le 30 novembre, `agent-turn-node-2` a été refait par `git checkout <ancienne tête> -- extension/rag3weaver docs` sur un
master plus récent. Le lot effaçait ce qui avait été posé entre-temps : `ir/src/filter.rs` (−9), `src/filter.rs`,
`src/json_schema.rs` (−73, les lots du catalogue de tty), une vision (−36) et des lignes de `nouveautes.md`. Le pousseur
l'a arrêté à 12 h 27, mais seulement parce que la repose a heurté ces fichiers ; sans conflit (un fichier que personne
n'aurait touché depuis), l'effacement serait passé, vert, puisque les témoins de ce qui disparaît disparaissent avec.

## Ce qui est attendu

Avant de prendre un lot, le pousseur compare ce que le lot retire avec ce qu'ont posé les lots atterris depuis la base
du lot : un lot qui retire des lignes ajoutées par un autre lot atterri après sa base est rendu, en nommant les fichiers,
le nombre de lignes et les lots dont elles venaient, sauf mention explicite dans son dépôt (`retire: <lot>`, pour un
retour en arrière voulu).

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un lot A atterrit en ajoutant des lignes à un fichier ; un lot B, parti d'avant A,
recopie l'ancienne version de ce fichier sans conflit de repose ; B est rendu, nommant A et le fichier. Un lot qui
déclare `retire: A` passe.

## Fermeture (1er décembre 2026)

`tools/poste/pusher.sh` (`erased_check`, appelée au dépôt pour tout lot, après le contrôle du témoin) :

- les lignes que le lot retire de sa base, **dans les blocs qui retirent sans rien ajouter** (un fichier supprimé en est
  un ; une ligne réécrite, `}` devenu `},`, est une retouche, pas un effacement), sont attribuées par `git blame` à la
  base ;
- une ligne posée sur master **moins de 24 h avant le début du travail du lot** (la plus ancienne date d'auteur de ses
  commits, qu'un cherry-pick garde), ou depuis, est un effacement. La fenêtre vient du cas : un lot refait par une copie
  porte des commits neufs, et celui du 30 novembre a commencé 21 minutes après l'atterrissage des lignes qu'il effaçait.
  `ERASED_WINDOW=<secondes>` la change ;
- le lot d'une ligne est le premier train atterri qui la contient (`landed.tsv`) ;
- le dépôt est refusé en nommant les fichiers, le nombre de lignes et les lots, sauf pour le parent déclaré (une pile) et
  les lots déclarés par `RETIRE=<lot>[,<lot>…]` au dépôt (un retour en arrière voulu) ;
- les renommages sont suivis (`git diff -M`) : un ticket déplacé dans `closed/` n'efface rien.

**Témoin** (`tools/poste/test_pusher.sh`, cas 61) : un lot B, commencé avant A, refait sur master après A en supprimant
le fichier que A a posé, est refusé en nommant le fichier et A ; `RETIRE=A` le laisse passer. Rouge d'abord (accepté),
puis vert.

**Rejeu** (1er décembre, à luciepc, sur le dépôt du pousseur) :

- `agent-turn-node-2` du 30 novembre (63dd99bfa2 contre master d3b5940e9e) : refusé, 136 lignes, `ir/src/filter.rs`,
  `src/json_schema.rs`, une vision et `nouveautes.md` nommés avec leurs lots ;
- les 80 derniers lots atterris, chacun contre le master d'avant son train : 80 acceptés.

Mesures écartées en route : sans le filtre des purs retraits, 6 refus à tort sur 40 (des retouches de lignes récentes) ;
sans le suivi des renommages, 3 à 5 refus à tort sur 80 (des tickets fermés par `git mv`) ; sans fenêtre (seulement
« depuis le début du travail »), l'incident passe.
