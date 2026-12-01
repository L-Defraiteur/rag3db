# Une négation relance le pas, et le pas relancé efface le premier du fil

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : haute. Un compte rendu juste (« Rien n'a été modifié ») fait relancer l'équipier pour rien, et le fil de
  la tâche perd alors ce que le premier pas a fait : la phrase de l'agent et ses appels d'outils disparaissent, ce qui
  en reste est collé dans la conclusion. Sur la démo, la page d'une tâche bien faite montre une demande et une
  conclusion, sans le travail.
- **Atteignable en service** : oui (tout pas de l'équipier qui conclut par une négation d'un mot de `claims.json` sans
  fichier changé : une relecture, un résumé, une vérification)
- **Touche rag3weaver** : oui (la relance sur affirmation, `daemon_host/land.rs` et `templates/teammate/claims.json` ;
  la composition du fil, `GET /ide/teammate/thread`)
- **Pour** : archi
- **Signalé par** : banc, par le témoin de bout en bout du parcours de démo (`hive_demo_path_tests`), le 1er décembre
  2026

## Ce qui s'est passé

Le témoin du parcours de démo, sur un faux modèle par un vrai hôte, fait travailler l'équipier : une phrase et
`list_files`, trois appels de suite, puis son compte rendu et `step_done`. Le compte rendu finissait par « Rien n'a
été modifié. ». Sur une base contenant `claim-relaunch` (PR 986, `a8791b6ddb` et `1d41c0d55c`) :

1. **La relance part sur une négation.** « modifié » est dans `change_words`, aucun fichier n'a changé : l'hôte relance
   le pas « avec ce fait », alors que le compte rendu disait justement que rien n'avait changé. Le faux modèle reçoit
   un sixième appel, un nouveau pas (`["system", "user"]`).
2. **Le pas relancé efface le premier du fil.** `GET /ide/teammate/thread` ne rend plus que deux éléments : la demande
   et la conclusion. Les `text` (« Je regarde le petit dépôt. ») et `tools` (quatre appels) du premier pas ont
   disparu ; la phrase est collée en tête du `body` de la conclusion.

La preuve, même base, même témoin, seul le dernier mot changé (« Aucun fichier touché. ») : le fil rend
`message, text, tools (4), tool ×4, text, conclusion`, et le témoin passe. Avec « Rien n'a été modifié. » : `message,
conclusion`, rouge. La refonte `g0-loop-state` est hors de cause (ses quatre commits annulés, même rouge).

## Ce qu'on attend

1. **Une négation n'est pas une affirmation** : un mot de changement précédé d'une négation (« rien n'a été … »,
   « aucun … », « pas … », « sans … », « no … », « nothing … », « not … ») ne déclenche pas la relance. La règle
   est déclarée dans `claims.json`, à côté de `change_words`, et non codée en dur.
2. **Un pas relancé ne retire rien du fil** : le premier pas garde sa phrase, ses appels et sa conclusion à leur place ;
   le pas relancé s'y ajoute, dit comme tel (« relancé par l'hôte : … »).

**Les témoins** :
- un compte rendu « Rien n'a été modifié » sans fichier changé ne relance pas, et « J'ai ajouté un test » sans fichier
  changé relance toujours ;
- un pas relancé laisse au fil la phrase et les appels du premier.

Le témoin du parcours de démo écrit pour l'instant « Aucun fichier touché. ». Il pourra revenir à « Rien n'a été
modifié. » une fois ce ticket fermé.
