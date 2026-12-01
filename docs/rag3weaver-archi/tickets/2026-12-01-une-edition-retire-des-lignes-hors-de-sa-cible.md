# Une édition retire des lignes hors de sa cible, et rien ne l'arrête

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : haute. Un tour commité dans le dossier de l'utilisatrice casse du code juste ou retire un chemin du
  graphe de recherche, sans le dire ; le compte rendu parle d'autre chose.
- **Atteignable en service** : oui (tout `edit_file` d'un tour, avec un modèle qui recopie mal sa cible)
- **Touche rag3weaver** : oui (la porte des appels d'outils, `daemon_host/gate.rs` ; le filet des modifications,
  `change_checks.rs` et `templates/dataflow/change_checks.json` ; l'outil `edit_file`)
- **Pour** : archi
- **Signalé par** : l'orchestrateur, d'après le banc des petites mains du 29 novembre 2026 (DeepSeek par Vertex) ; issu
  de la fermeture du ticket « un pas neuf oublie ce que le pas précédent a trouvé », qui l'évoquait sans l'attendre

## Ce qui s'est passé

Deux éditions destructrices au banc du 29 novembre, gardées à la tablette sous `~/.cache/rag3db-banc-notes/cas/`
(hors de git) :

- **Cas c, `2026-11-29-deepseek-c-quatre-aretes-retirees.diff`.** La demande portait sur la vue de recherche, qui ne
  montrait plus quel signal avait trouvé chaque ligne. Le tour, commité par l'hôte, retire quatre arêtes de
  `templates/tools/search_workspace.mmd` (`paginate → highlight`, `highlight → resolve`, `resolve → render`,
  `scan → render`) : la recherche perd son surlignage et sa résolution, sans rapport avec la demande.
- **Cas d, `2026-11-29-deepseek-d-empreinte-retiree.diff`.** Dans `src/suivies.rs`, trois lignes qui calculent
  `empreinte` sont remplacées par une ligne vide, alors que la suite du code la lit encore : le code ne compile plus.

Dans les deux cas, l'`edit_file` remplace un bloc plus large que ce que l'édition visait, et le nouveau texte perd des
lignes que personne n'a demandé de retirer.

## Ce qui existe déjà, et pourquoi ça ne suffit pas

Le filet (D1 à D4, 30 novembre 2026) photographie l'espace de la tâche, juge les changements que le pas n'a pas
annoncés (`change_checks.json`) et les rend à l'utilisatrice sur une carte. Mais un `edit_file` est **annoncé** par
nature : le fichier est bien celui que le pas visait. Le juge des modifications non annoncées ne le voit donc pas, et
rien ne compare **l'ampleur** d'une édition à sa cible.

## Ce qu'on attend

Une condition déclarée de la porte, sur l'appel `edit_file` lui-même (ses arguments et le fichier), comme les
classifieurs de l'accord explicite :

1. **Une borne de lignes retirées ou réécrites** par rapport au texte remplacé : au-delà d'une part déclarée (dans une
   table, la copie de l'utilisatrice prenant sa place), l'appel est refusé une fois avec « tu retires N lignes que ta
   demande ne vise pas : ne change que celles qu'elle vise, ou dis pourquoi ».
2. **Un identifiant retiré mais encore lu** dans le même fichier (le cas d) est dit au modèle dans le refus.
3. **Le passage d'un refus dit** (« je retire ces arêtes parce que… ») est permis : la garde demande une raison, elle
   n'interdit pas une suppression voulue.

**Le témoin** : un faux modèle rejoue le cas c (une édition qui retire les quatre arêtes en touchant une seule ligne
visée) ; l'appel est refusé une fois avec le compte des lignes ; le fichier reste juste ; un second appel qui ne touche
que la ligne visée passe.
