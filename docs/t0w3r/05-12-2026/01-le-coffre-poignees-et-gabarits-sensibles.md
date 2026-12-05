# Le coffre : la forme des poignées, et les gabarits sensibles

5 décembre 2026, session t0w3r-main. Suite de [`04-l-admin-et-le-coffre.md`](../02-12-2026/04-l-admin-et-le-coffre.md).
Rien de ceci ne se code avant que Lucie ait validé le plan du coffre.

## La forme des poignées (accordée avec la session mémoire)

`secret://<source>/<chemin…>[@<version>]`. Le premier segment nomme toujours la source déclarée, et rien d'autre.

- Les champs chiffrés de rag3weaver : `secret://fields/<org>/<projet>/<entité>/<uuid>/<champ>@<génération>`.
- Le coffre : `secret://vault/<service>/<env>/<dossier…>/<NOM>[@<v>]`.
- Les segments sont encodés pour les URL, et une source inconnue est refusée avec son nom.
- **La version résolue est toujours dite** : la résolution rend `{value, version}`. Un plan épingle `@v` au moment du
  jeu à vide, la carte montre cette version, et la pose injecte celle-là. Une rotation entre le plan et la pose ne
  change donc rien sans être relue.

## Les gabarits sensibles vivent dans le coffre (Lucie)

Aujourd'hui, `infra.hosts` est dans le manifeste. Le lot `t0w3r-template-plan-infra` refuse tout plan de gabarit qui
l'élargit. C'est une première marche : rien ne s'élargit en silence.

La suite : plutôt qu'interdire, **permettre à qui en a le droit**.

- **La liste des machines**, et ce qui lui ressemble (les sujets d'événements permis, la table de qui parle à qui), est
  un gabarit sensible. Il vit dans le coffre, dans une case comme `infra × prod`, avec les mêmes droits par case que
  les secrets.
- **Qui peut écrire la case élargit la liste** : le responsable du setup de l'infra, ou son agent par délégation.
  L'audit garde une ligne qui nomme la machine ajoutée et qui l'a ajoutée.
- **Les autres sont refusés en le disant**, avec la case et le droit qui manque.
- Le manifeste désigne la case au lieu de porter la liste (`"infra": {"hosts": "vault://infra/prod/hosts"}`, forme à
  arrêter au lot). Le refus du plan de gabarit devient alors « droit d'écrire la case », au lieu de « toujours non ».

Rester court sur la sécurité pour l'instant (Lucie, 5 décembre) : cette suite vient avec le coffre, pas avant.
