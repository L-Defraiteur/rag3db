# La ruche seule, et ce que débloque l'ensemble

2 décembre 2026, session t0w3r-main, sur la décision de Lucie transmise par c7. Section commune aux plans de t0w3r
([`01-le-plan.md`](01-le-plan.md), [`02-la-phase-0-nous-d-abord.md`](02-la-phase-0-nous-d-abord.md),
[`04-l-admin-et-le-coffre.md`](04-l-admin-et-le-coffre.md)) et de nect4r (`docs/nect4r/02-12-2026/01-le-plan.md`). La
partie nect4r est proposée ici et relue par la session embarquement. Aucun prix n'est inventé : la remise sur
l'ensemble est un principe, son montant reste à Lucie.

## La décision

**La ruche seule n'embarque que le strict nécessaire** des deux produits, et chaque limite montre, au moment où le
client la rencontre, un lien vers le produit qui la lève. **Quand un client a la ruche, nect4r et t0w3r, « on est ultra
gentil »** : les trois s'emboîtent, et son rag3weaver devient plus fort que la somme.

## Ce que la ruche seule embarque

| De | Embarqué | Non embarqué |
|---|---|---|
| nect4r | la page de consommation simple (montant, jauge, recharge) et la clé d'essai | la revente, le catalogue, les clés d'équipe, le routage entre fournisseurs, la trace détaillée |
| t0w3r | un bouton « Déployer » de son backend **sur notre hébergement seulement**, avec retour en arrière | le déploiement chez lui ou sur son cloud, les environnements multiples, le coffre de secrets, la supervision de ses services |

Les champs `secret` chiffrés des entités (la brique de la session mémoire) restent dans la ruche seule : c'est
rag3weaver. Ce que la ruche n'a pas, c'est le coffre de t0w3r et ses cases service × environnement.

## Les limites et leur lien, côté t0w3r

Le lien apparaît **au moment où la limite se rencontre**, jamais en bannière :

| Le client veut… | La ruche seule dit | Le lien |
|---|---|---|
| déployer sur sa machine ou sur son cloud | « Le bouton Déployer publie sur notre hébergement. Pour déployer chez vous, avec un plan joué à vide : t0w3r. » | t0w3r, déploiement |
| un second environnement (démo, préproduction) | « Un seul environnement dans la ruche. Plusieurs environnements et leurs aperçus : t0w3r. » | t0w3r, environnements |
| ranger les secrets de son backend par environnement | « Vos champs secrets sont chiffrés. Un coffre par service et par environnement, injecté au déploiement : t0w3r. » | t0w3r, coffre |
| savoir si son backend déployé va bien | « La ruche montre le dernier déploiement. Supervision, alertes et retour automatique : t0w3r. » | t0w3r, supervision |

Le bouton « Déployer » de la ruche seule est le premier fournisseur de t0w3r (notre hébergement), avec le même plan
joué à vide, la même carte et le même retour en arrière. Ce n'est pas un second chemin à maintenir.

## Ce que débloque l'ensemble

Ce que ni la ruche seule, ni un produit seul ne donne. Chaque ligne dit ce que chacun apporte.

| # | Ce que le client obtient | Ruche | nect4r | t0w3r |
|---|---|---|---|---|
| 1 | **Ses backends déployés où il veut**, sur sa machine, son cloud ou chez nous, en plusieurs environnements avec leurs aperçus. Le plan joué à vide et la carte apparaissent dans la ruche, sur la tâche qui les a demandés. | la tâche, l'agent, la carte | — | le plan, la pose, les environnements |
| 2 | **Les secrets de ses backends au coffre, et ses agents qui s'en servent sans les voir.** Le coffre devient une source de poignées de la ruche : un agent passe `secret://shop-api/prod/DB_URL` à un outil, l'hôte la résout, et la sortie est relue. | les poignées dans les outils des agents | — | le coffre, ses cases, l'injection au déploiement |
| 3 | **Ses clés de fournisseurs de modèles rangées au coffre et tournées sous carte.** nect4r les lit dans le coffre plutôt que dans sa propre table, ce qui fait un seul endroit, un seul audit et une seule rotation. | — | les clés de fournisseurs par poignée | le coffre, la rotation déclarée |
| 4 | **Le coût complet d'une tâche** sur une seule ligne de la ruche : les jetons (nect4r) plus l'infrastructure qu'elle a posée (le coût estimé du plan de t0w3r, puis le coût mesuré). | la tâche | le coût des appels | le coût du plan et de la machine |
| 5 | **La supervision de t0w3r dans la ruche, sur ses tâches.** Un service déployé qui tombe ouvre une tâche pour un agent. Elle porte la trace de nect4r des appels concernés, et le retour en arrière proposé dans la même carte. | la tâche, l'agent | la trace cherchable des appels | la santé, le retour |
| 6 | **Ses agents et ses backends facturent ses clients par nect4r, depuis la ruche.** Un backend déployé par t0w3r devient un produit que nect4r facture à ses clients (catalogue, crédits, Stripe Connect), avec les quotas par client appliqués à la passerelle. t0w3r déploie une instance dédiée par client final quand il le faut. | le backend, ses graphes | la facturation, les quotas | la pose par client final |
| 7 | **Un seul rapport de nuit** : ce que les agents ont fait, ce que ça a coûté, ce qui a été déployé ou retourné, et ce qui attend son oui. | les rendez-vous déclarés, le rapport | les dépenses | les déploiements, les incidents |
| 8 | **Un seul compte, un seul audit** : qui a demandé, quel agent, quel appel de modèle, quel secret utilisé, quel déploiement, cherchable d'un même endroit. | la boîte de la tâche | la trace | l'audit du coffre et des plans |
| 9 | **Ses services qui se parlent sous contrôle** : l'état partagé et le journal d'événements de t0w3r (le « redis à nous » de la vision), sous les clés et les droits de nect4r, avec la table déclarée de qui parle à qui, configurée par un agent de la ruche et une carte. | l'agent, la carte | les clés et l'IAM | l'état partagé, les sujets, la table des connexions |
| 10 | **Une remise sur l'ensemble.** Le montant est à fixer par Lucie, et aucune fonction de sûreté n'est réservée à l'ensemble (`00-l-etude.md`, « Ce que t0w3r évite »). | | | |

**Ce que l'ensemble ne change pas :**

- les garde-fous de chaque produit (le plan lu et l'accord avant toute pose, les agents qui ne voient jamais une
  valeur de secret) restent les mêmes, qu'on ait un produit ou les trois ;
- l'isolement de nect4r tient aussi : aucun tenant n'atteint l'hôte rag3weaver par nect4r. L'emboîtement passe par des
  routes et des poignées déclarées, jamais par l'ouverture de l'hôte (`docs/nect4r/02-12-2026/01-le-plan.md`, « Les
  principes »).

## Tout est déjà là, verrouillé : les outils qui se découvrent (Lucie)

La ruche porte déjà tous les outils de nect4r et de t0w3r, mais verrouillés. Quand le client prend un produit, **ses
agents découvrent de nouveaux outils** (déployer chez lui, gérer ses secrets, facturer ses clients, lire la trace…).
Ils apparaissent d'eux-mêmes dans leur catalogue, et une ligne le dit dans le fil : « nouveaux outils : `deploy_plan`,
`deploy_apply`, `vault_list`… (t0w3r) ».

**Comment :**

1. **Un outil déclaré porte le produit qui le débloque.** Le rattachement d'un outil au manifeste d'un backend
   (`ToolAttachment`, `src/backend.rs`) gagne un champ déclaré `unlocked_by`, par exemple `["t0w3r"]` ou
   `["nect4r"]`. Plusieurs valeurs veulent dire « l'un ou l'autre », et `["nect4r+t0w3r"]` veut dire « l'ensemble »,
   pour les lignes 4 à 9 ci-dessus. Sans ce champ, l'outil est celui de la ruche seule, comme aujourd'hui.
2. **Le catalogue d'un agent est filtré par les droits du compte.** Les droits par produit se lisent à un seul endroit,
   le compte commun. Le filtre se fait **avant** que la liste des outils parte au modèle : un outil verrouillé n'est
   ni dans les outils offerts, ni dans le texte d'instructions, ni dans les outils MCP listés. **Un agent ne se voit
   jamais proposer un outil verrouillé, donc aucun appel n'échoue pour cette raison.** Si un appel désigne quand même
   un outil verrouillé (un nom deviné, un graphe ancien), il est refusé comme un outil inconnu, comme
   `un_outil_hors_manifeste_est_inconnu_et_rien_n_est_joue` le fait déjà, et l'événement est noté pour nous.
3. **L'humain voit l'outil grisé, avec son lien.** Dans l'IDE, le catalogue d'outils et les pages concernées montrent
   les outils verrouillés grisés, avec « Passez à t0w3r pour déployer chez vous », au moment où la limite se
   rencontre (le tableau des limites ci-dessus).
4. **Le déverrouillage est un événement du compte**, « droits changés ». L'hôte recalcule le catalogue de chaque
   agent actif au **prochain tour**, jamais au milieu d'un tour, pour qu'un agent ne voie pas sa liste changer pendant
   un raisonnement. Il écrit une ligne dans le fil de chaque tâche ouverte : « nouveaux outils : … ». Le retrait (fin
   d'abonnement) suit le même chemin à l'envers, avec la ligne « outils retirés : … ». Une tâche en cours qui en avait
   besoin finit son pas, puis s'arrête proprement en le disant.
5. **Les témoins**, rouges d'abord, au lot qui codera ce filtre :
   - `a_locked_tool_is_never_offered_to_the_agent`
   - `a_locked_tool_is_shown_greyed_with_its_link_to_the_human`
   - `unlocking_a_product_adds_its_tools_at_the_next_turn_and_says_so_in_the_thread`
   - `a_call_to_a_locked_tool_is_refused_as_unknown_and_noted`

Rien ne se code avant que le plan soit validé.

## Ce que cela demande au code

- **Un seul fournisseur « notre hébergement »** dans `src/infra/`, que la ruche seule appelle par son bouton et que
  t0w3r étend. La ruche seule n'a qu'un environnement déclaré, et t0w3r en déclare d'autres.
- **Le coffre comme source de poignées** de la brique de la session mémoire (`HandleSource`, son lot M2) : c'est la
  ligne 2. nect4r lit ses clés de fournisseurs par la même voie : c'est la ligne 3.
- **Un identifiant de tâche porté de bout en bout** (la ruche, l'appel nect4r, le plan t0w3r). C'est la clé des
  lignes 4, 5, 7 et 8. Le registre des dépenses signe déjà les appels par tâche ; il reste à le faire pour le plan et
  la pose.
- **Les droits par produit**, lus à un seul endroit (le compte commun), pour qu'une limite sache quand elle est levée
  et qu'un lien ne s'affiche plus ; et le champ `unlocked_by` des outils déclarés, avec le filtre du catalogue avant le
  modèle (section précédente).
