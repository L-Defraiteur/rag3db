# La page des tâches reste vide sous la charge de la suite navigateur

- **État** : ouvert (28 novembre 2026, everything declarative).
- **Gravité** : instabilité d'un témoin — un lot vert se fait rendre rouge au pousseur.
- **Atteignable en service** : non (vu seulement sous la charge de la suite des témoins navigateur).
- **Touche rag3weaver** : oui (témoins navigateur, service des fichiers de l'IDE par l'hôte).
- **Famille** : bancs et témoins
- **Pour** : everything declarative.
- **Signalé par** : le pousseur (lot `param-editable`, 28 novembre 2026, 21 h 26).

## Ce qui s'est passé

Au pousseur, la suite navigateur du lot `param-editable` (aeaeea6da3) a rendu 83 verts et 1 rouge :
`daemon_host::chat::tests::the_pages_of_a_repository_speak_git`. La page `/ide/code/<id>/taches/` est restée vide 20 s :
« la vue : "" », rien en vol, aucune erreur de console, document à l'état `interactive`, et une seule ressource chargée,
`/ide/app.css` (200). `app.js` n'apparaît pas dans les ressources : le script n'est pas arrivé dans le délai.

## Ce qui l'écarte du lot

- Le même témoin, seul, sur la même tête : **vert trois fois sur trois**.
- La suite navigateur complète, sur la même tête, en session : **ce témoin vert** (les cinq rouges de cette passe sont
  les témoins de l'aperçu à chaud, faute de `RAG3WEAVER_PAQUETS_REACT` dans l'environnement de la session, que le
  pousseur pose).
- Le lot ne touche ni la page des tâches ni le service des fichiers de l'IDE.

## Ce qu'il faut

Savoir pourquoi `app.js` n'arrive pas en 20 s sous la charge de la suite : l'hôte du témoin qui sert les fichiers
lentement pendant que d'autres témoins bâtissent, ou un `app.css` plus lourd depuis les polices embarquées de l'éditeur
de graphes (200 Kio) qui retarde le reste. Le témoin pourrait aussi attendre que le script soit chargé avant de compter
ses 20 s.
