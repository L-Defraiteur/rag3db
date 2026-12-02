# La démo pas à pas (5 minutes)

Pour Lucie, le 2 décembre 2026 au matin. Écrit le 1er décembre au soir, mis à jour le 2 décembre au matin après le
troisième rebâti de l'hôte : le parcours rejoué, et le compteur d'attente du modèle vu à l'écran.

## L'hôte de démo

- **Il tourne à luciepc**, sur l'adresse `127.0.0.1:7991`, bâti sur master **321abd921c** : les thèmes, les projets,
  « Depuis ta dernière visite », le témoin de bout en bout, **le fil qui garde chaque pas** pendant que la tâche travaille,
  le rapport qui trouve son modèle tout seul, et **la ligne qui dit l'attente du modèle**.
- **Le modèle** est DeepSeek V4.1 Flash par Vertex. **Le plafond** est de 0,40 USD par mois. Le 2 décembre au matin,
  décembre en était à **0,18 USD**. Une tâche de deux pas coûte environ 0,09 USD, une question d'un pas 0,01 à 0,03, un
  rapport 0,01 : il reste de quoi faire **deux tâches de plusieurs pas**, ou plusieurs questions courtes.
- **Le premier appel au modèle après un redémarrage de l'hôte peut prendre plusieurs minutes** (3 min 30 s le 2 décembre
  à 4 h 47). La page le dit désormais : « en attente du modèle … depuis 12 s », les secondes qui avancent, puis « réponse
  lente du fournisseur » passé 30 s. C'est le moment d'expliquer ce que l'agent va faire.
- **Si la page de la tâche semble figée** (le compteur avance mais rien d'autre ne bouge, ou la carte est finie à
  l'accueil alors que la page dit encore « en attente »), **recharge la page** (F5) : le fil revient entier. Vu une fois le
  2 décembre au matin ; ticket posé.

## Avant de commencer (1 minute)

1. **Le tunnel**, sur le portable, s'il ne tourne pas déjà (`ss -ltn | grep 7991` ne dit rien) :
   ```
   ssh -f -N -o ExitOnForwardFailure=yes -L 7991:127.0.0.1:7991 lucied@luciepc
   ```
2. **L'entrée à ton nom**, valable 60 secondes et une seule fois :
   ```
   ssh lucied@luciepc ~/.cache/rag3weaver-build/ed-hote-jetable/entrer-demo.sh
   ```
   Ouvre l'adresse qu'elle imprime (`http://127.0.0.1:7991/ide/entrer?code=…`) dans le navigateur.

   **Entre toujours ainsi**, jamais avec le jeton de l'hôte (`daemon.token`) : une page entrée avec ce jeton parle comme
   un agent, et « Depuis ta dernière visite » ne montre alors pas tes demandes.

## Le parcours

| Étape | Ce que tu fais | Ce qui doit paraître |
|---|---|---|
| 1. L'accueil | Rien : l'entrée y mène. | « Projets » à gauche, le projet **tickets-de-rag3db** et son dépôt ; le board au centre, en « Vue globale ». |
| 2. Le projet | Clique **tickets-de-rag3db**. | Au-dessus du board : « tickets-de-rag3db · tous ses dépôts ». |
| 3. La demande | Dans **« Dis ce que tu veux »**, tape par exemple : *Quel est le ticket le plus ancien sous docs/tickets, par la date de son nom ? Donne son titre. Ne modifie aucun fichier.* Puis **Lancer**. | Sous le champ : « lancé sur tickets-de-rag3db : la tâche s'ouvre ». La carte paraît dans **En cours**. |
| 4. Le fil | Clique l'icône de fil de la carte. | La page de la tâche : ta demande en tête, la ligne de progression (« équipier · parcourt … »), l'activité en direct. Les phrases de l'agent et ses appels d'outils paraissent à la fin de chaque pas, et **restent pendant les pas suivants** ; puis **la conclusion**, son résumé en tête et son compte rendu rendu en markdown. Compte 1 à 2 minutes par pas. |
| 5. La relecture | Reviens à l'accueil. | La carte est passée dans **À relire**. |
| 6. Depuis ta visite | Ouvre **Depuis ta dernière visite** (`/ide/depuis`). | « demande : … » (ta demande, liée au fil), la ligne du pas fait, la fin, et la **dépense** de la tâche (de l'ordre d'un à trois centimes). |
| 7. Le rapport | **Générer un rapport**. | Après 30 à 90 secondes (« Le rapporteur écrit… ») : quatre sections, dans l'ordre : « Ce qui avance », « Ce qui bloque », « Les décisions à prendre », « Les chiffres ». |

## Si une étape cale

- **La page dit « jeton absent ou faux »** : l'adresse d'entrée a servi ou a expiré. Relance `entrer-demo.sh` et ouvre la
  nouvelle.
- **La page ne charge pas du tout** : le tunnel est tombé. Relance la commande du tunnel.
- **« l'hôte redémarre » ou plus rien ne répond** : l'hôte s'est arrêté. Relance-le à luciepc :
  ```
  ssh lucied@luciepc bash ~/.cache/rag3weaver-build/ed-hote-jetable/hote-demo-4.sh
  ```
  Il ne rebâtit rien si la tête n'a pas changé. Il redémarre l'hôte et imprime « entrée : 303 » puis son pid. Puis reprends
  l'entrée. S'il imprime « entrée : 000 » sans pid, l'ancien hôte n'avait pas fini de s'arrêter et tenait encore le port
  (il lui faut jusqu'à 20 s) : relance la même commande une fois.
- **La carte reste dans « En cours » plus de deux minutes** : ouvre son fil. La ligne de progression dit ce que l'agent
  fait ; une demande d'accord paraît en tête du fil, avec ses boutons.
- **Le rapport dit une erreur** : elle est dite en clair sous le bouton. Un second essai suffit le plus souvent.

## Ce qui a changé depuis la première version de cette page

- Le correctif du fil a atterri : une tâche de plusieurs pas se montre entière. Le conseil d'une tâche d'un seul pas
  ne tient plus.
- Les deux défauts du rapport (le rôle `large` livré vide, la coupe à 4096 jetons) sont corrigés dans le produit par
  archi. Les trois fichiers qui les contournaient sur l'hôte de démo sont mis de côté (suffixe `.ecarte` dans sa
  configuration), et le rapport s'écrit sans eux.
- L'hôte se relance par `hote-demo-4.sh` (même lanceur, la lib du moteur épinglée par master).
