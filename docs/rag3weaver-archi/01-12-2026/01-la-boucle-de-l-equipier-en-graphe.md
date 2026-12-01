# La boucle de l'équipier en graphe déclaré : conception

*1er décembre 2026, archi. Validée par l'orchestrateur ; en attente du mot de Lucie avant G0.*

## Où on part

La boucle de l'équipier (`teammate_loop`, `daemon_host/teammate.rs`) fait environ 750 lignes de Rust. Elle tient
seize variables d'état mutables (`read`, `number`, `encore`, `woke_by`, `failed`, `unavailable`, `stalled`,
`plan_seen`, `demande_suivie`, `relancee`, `relance`, `answer_delivered`, `rouges`, `previous_step`, `trace`,
`outcome`). Elle porte une trentaine de règles nommées, chacune posée par un ticket ou un essai réel : l'arrêt qui ne
vaut que pour le tour, la suspension sur question, le plafond d'essai, la réponse à une personne qui clôt le pas, le pas
muet relancé une fois, le livrable manquant, le compte rendu qui n'est pas le contenu, la porte de vérification,
l'impasse de commande, etc. Sa batterie compte environ 110 modules de témoins (`teammate_tests/`).

Le moteur de graphes est un DAG : il a `GraphNode` (un sous-graphe appelé une fois) et `ForEachNode` (une fois par
élément), **pas de boucle**.

## Le principe

La boucle devient deux fiches déclarées :
- `templates/teammate/loop.mmd`, le tour ;
- `templates/teammate/step.mmd`, une itération : attendre, garder, préparer, jouer le pas, juger.

Le Rust ne garde que les nœuds. **Chaque nœud est un morceau de `teammate.rs` extrait tel quel**, sans changement de
comportement, et chacun déclare sa nature à vide (`dry_run`).

## Les nœuds

| Nœud | Ce qu'il fait (repris de la boucle) | Nature à vide |
|---|---|---|
| `MailboxWaitNode` | attend du travail : nouvelles de la boîte, bus ou fichier toutes les 2 s, attente bornée, tâche fermée ; rend `{news, woke_by}` ou `{ended}` | Play |
| `TurnGuardsNode` | gardes d'avant le pas : arrêt valant pour le tour, suspension sur question ou commande ouverte, plafond d'essai, rôle `large` sans modèle | Play |
| `ReceptionDecide` (neuf, voir plus bas) | à une demande humaine neuve seulement : genre, complexité, rapport demandé | Model |
| `StepContextNode` | le message du pas : demande ouverte et relances, tours d'avant, avis des index, `texts.json`, `at_turn_start.mmd`, pas précédent (`PreviousStep`, déjà un nœud), bloc du plan, images | Play |
| le pas : `ChatTurnNode` (neuf, l'enveloppe de `chat_turn_with` ; agent direct) ou `AgentTurnNode` (petites mains, L1) | `chat_turn_with` tel quel : reprise sur fournisseur indisponible, signature des appels, commits du tour | Model, ou Effect(write) |
| `StepOutcomeNode` | le jugement d'après le pas, dans l'ordre d'aujourd'hui ; rend `{relaunch, ended?, reports[]}` | Play |
| `TurnEndNode` | la ligne `ended` (avec `spent`), `turn_changes`, les plans clos sur la fiche de session, le compte rendu unique | Effect(write) |

`StepOutcomeNode` est le gros morceau : environ 300 lignes de règles. Il est extrait en Rust d'abord. Chaque règle
pourra ensuite passer en table déclarée, une par lot, comme les règles de pas déjà déclarées (témoin `step_rules_declared`).

## La boucle bornée : `RepeatNode`

Il faut un nœud neuf : `RepeatNode(graph='@builtin:teammate/step.mmd', max=$max_steps)`.
- Il appelle le sous-graphe avec un état JSON. Le sous-graphe rend `{state, continue}`.
- La boucle s'arrête sur `continue = false`, ou à la borne. La borne atteinte est dite (« borne de N itérations atteinte »).
- Le graphe reste un DAG : la boucle est dans le nœud, et chaque itération est un run enfant, visible dans la trace.
- La borne vient de la politique de l'équipier, avec une valeur par défaut dans la table.
- Nature à vide : Play ; son sous-graphe déclare la sienne.

**Préalable** : l'état de la boucle doit être une structure explicite et sérialisable, `LoopState`, qui remplace les
seize variables. C'est un refactor du Rust, sans changement de comportement, et le premier lot.

## L'historique et le cache de préfixe

L'historique de la conversation ne transite pas par le graphe. Il reste où il est, dans la session de chat que tient
`chat_turn_with`, désignée par sa clé. L'état passé d'une itération à l'autre ne porte que des champs courts : curseur,
numéro, déclaration, relance, réveil. Les octets envoyés au fournisseur sont donc les mêmes qu'aujourd'hui, et le
préfixe mis en cache aussi. La parité le prouve (ci-dessous) : les corps de requête sont comparés au bit près.

## La parité au bit près

- **Un drapeau pendant la bascule** : `teammate.loop_engine = rust | graph`, dans la politique, avec
  `RAG3WEAVER_TEAMMATE_LOOP` pour la batterie. Défaut : `rust`.
- **La batterie entière sous les deux moteurs.** La passe d'un lot du chantier joue `teammate_tests` une seconde
  fois sous `graph`. Un témoin qui ne passe que sous un moteur est rouge.
- **Un enregistreur, pour les témoins sur `fake_sse`.** Sous chaque moteur, il note les lignes de la boîte (sans `at`
  ni identifiants) et les corps de requête envoyés au faux modèle. Les deux relevés sont comparés octet pour octet.
- **La bascule du défaut** vient quand la batterie est verte sous `graph` et que la parité tient. Le moteur Rust reste
  une semaine derrière le drapeau, puis un lot le retire.

## `engine`, un aiguillage du graphe

Dans `step.mmd`, un aiguillage sur `engine` choisit le nœud du pas :
- `direct` (défaut) : `ChatTurnNode` ;
- `petites_mains` : `AgentTurnNode`.

La valeur vient de la tâche ou de la politique. Elle n'a que ces deux valeurs, sans « auto ».

## La réception : un `Decide` sur le rôle `small`

À chaque demande humaine neuve, et à elle seule, un `Decide` sur le rôle `small` rend
`{genre: question|travail, complexité: faible|moyenne|élevée, rapport_demandé: bool, raison}`.

Une table déclarée, `templates/teammate/reception.json` (la copie de l'utilisatrice prend sa place), porte :
- **la règle**, en données :
  `{"report_when": [{"rapport_demandé": true}, {"genre": "travail", "complexité": ["moyenne", "élevée"]}]}`.
  Jamais de rapport pour une simple question.
- **les exemples** donnés au modèle.

Le verdict passe dans la consigne du tour : rapport, ou réponse courte. Il est écrit dans la boîte, une ligne `reception`
lisible dans le journal. Si `small` ne répond pas, la règle par défaut s'applique : pas de rapport sauf s'il est
demandé, et c'est dit.

## Les lots, et une estimation honnête

| Lot | Contenu | Estimation |
|---|---|---|
| G0 | `LoopState` explicite (refactor, batterie verte inchangée) | 1 j |
| G1 | `RepeatNode` borné, avec `dry_run` et ses témoins | 0,5 j |
| G2 | `MailboxWaitNode` et `TurnGuardsNode` extraits ; la boucle Rust les appelle | 1 j |
| G3 | `StepContextNode` extrait | 1 j |
| G4 | `StepOutcomeNode` extrait (le gros) | 2 j |
| G5 | `TurnEndNode` extrait | 0,5 j |
| G6 | `loop.mmd` et `step.mmd`, le drapeau, la batterie jouée sous `graph`, l'enregistreur de parité | 1,5 j |
| G7 | l'aiguillage `engine` dans `step.mmd` | 0,5 j |
| G8 | le `Decide` de réception, `reception.json`, ses témoins | 1 j |
| G9 | bascule du défaut ; retrait du Rust une semaine après | 0,5 j, plus le lot de retrait |

**Total : 9 à 10 jours de travail.** Avec les passes (une heure chacune) et les renvois habituels, c'est **plutôt deux
semaines** de calendrier. Les lots G2 à G5 ne changent aucun comportement : la batterie actuelle suffit à les juger.
Le risque est concentré en G4 et G6.
