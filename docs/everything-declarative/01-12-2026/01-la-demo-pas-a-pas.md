# La démo pas à pas (5 minutes)

Pour Lucie, le 2 décembre 2026 au matin. Écrit le 1er décembre au soir, après avoir joué le parcours une fois sur l'hôte
de démo.

## L'hôte de démo

- **Il tourne à luciepc**, sur l'adresse `127.0.0.1:7991`, bâti sur master **e57fc00f83** : les thèmes, les projets, « Depuis
  ta dernière visite » et le témoin de bout en bout y sont.
- **Le modèle** est DeepSeek V4.1 Flash par Vertex. **Le plafond** est de 0,40 USD par mois. Le 1er décembre au soir,
  décembre en était à **0,05 USD** : deux tâches et deux rapports.
- **Le correctif du fil** (`ed-thread-keeps-steps-3`) n'était pas encore sur master à l'écriture de cette page. Sans lui,
  pendant qu'une tâche travaille, son fil ne garde que la demande, la ligne de progression et l'activité en direct ; à la
  fin, tout revient. **S'il n'a pas atterri quand tu lis ceci, donne une tâche d'un seul pas** (une question sur le dépôt,
  sans écriture). S'il a atterri, l'hôte aura été rebâti dessus et une tâche de plusieurs pas aura été rejouée.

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
| 4. Le fil | Clique l'icône de fil de la carte. | La page de la tâche : ta demande en tête, la ligne de progression (« équipier · parcourt … »), l'activité en direct. Après 20 à 60 secondes : les phrases de l'agent, ses appels d'outils, puis **la conclusion**, son résumé en tête et son compte rendu rendu en markdown. |
| 5. La relecture | Reviens à l'accueil. | La carte est passée dans **À relire**. |
| 6. Depuis ta visite | Ouvre **Depuis ta dernière visite** (`/ide/depuis`). | « demande : … » (ta demande, liée au fil), la ligne du pas fait, la fin, et la **dépense** de la tâche (de l'ordre d'un à trois centimes). |
| 7. Le rapport | **Générer un rapport**. | Après 30 à 60 secondes : quatre sections, dans l'ordre : « Ce qui avance », « Ce qui bloque », « Les décisions à prendre », « Les chiffres ». |

## Si une étape cale

- **La page dit « jeton absent ou faux »** : l'adresse d'entrée a servi ou a expiré. Relance `entrer-demo.sh` et ouvre la
  nouvelle.
- **La page ne charge pas du tout** : le tunnel est tombé. Relance la commande du tunnel.
- **« l'hôte redémarre » ou plus rien ne répond** : l'hôte s'est arrêté. Relance-le à luciepc :
  ```
  ssh lucied@luciepc bash ~/.cache/rag3weaver-build/ed-hote-jetable/hote-demo-2.sh
  ```
  Il ne rebâtit rien si la tête n'a pas changé. Il redémarre l'hôte et imprime « entrée : 303 » puis son pid. Puis reprends
  l'entrée.
- **La carte reste dans « En cours » plus de deux minutes** : ouvre son fil. La ligne de progression dit ce que l'agent
  fait ; une demande d'accord paraît en tête du fil, avec ses boutons.
- **Le rapport dit une erreur** : elle est dite en clair sous le bouton. Un second essai suffit le plus souvent.

## Ce que l'hôte de démo a de plus que le produit

Trois réglages posés pour ce soir, **seulement dans la configuration de l'hôte de démo** (son HOME à
`~/.cache/rag3weaver-build/ed-hote-jetable/home`), en attendant le produit :

- `templates/models/roles.json` et `templates/models/catalog.json` : le rôle `large` (celui du rapport) joue DeepSeek. Le
  rôle `large` livré est vide, et le rapport disait « le rôle large ne se résout pas ».
- `templates/ide/report.mmd` : la copie du graphe du rapport, avec `max_tokens=16384` au lieu de 4096. DeepSeek coupait
  sa réponse à 4096 sur un journal de 30 lignes.

Ces deux défauts du produit ont leur ticket sous `docs/everything-declarative/tickets/`.
