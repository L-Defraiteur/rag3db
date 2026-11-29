# Un pas se clôt en plein travail sur une erreur répétée, et le modèle ne sait pas laquelle

- **État** : ouvert le 29 novembre 2026.
- **Famille** : produit
- **Gravité** : moyenne. Un modèle qui remplit un paramètre de lui-même (ici DeepSeek V4.1 Flash sur Vertex) perd
  chaque pas, puis le tour entier, sans que la cause lui soit jamais dite ; et le registre des dépenses refuse des
  appels bien avant la dépense réelle, et garde pour toujours des réservations jamais soldées.
- **Atteignable en service** : oui, avec tout modèle qui passe `view` aux outils de lecture d'un dossier sans vue ;
  et pour le registre, avec tout hôte arrêté en plein appel ou tout appel refusé par le fournisseur.
- **Touche rag3weaver** : oui (`agent.rs`, la garde `stop_on_repeated_error` ; le paramètre `view` des outils de code ;
  `openai_llm.rs`, la lecture des appels d'outil ; `usage_ledger`, la réservation et le solde).
- **Pour** : le porteur de l'équipier et du registre des dépenses.
- **Signalé par** : la mesure DeepSeek V4.1 Flash du 29 novembre 2026, hôte isolé bâti sur le lot `request-extras`
  (007877ae16), tâche c de l'essai 6 (le champ `bestSignal` jamais sérialisé), quatre tours.

## Ce qui s'est passé

Avec la réflexion (`reasoning_effort: medium`), DeepSeek trouve la cause au deuxième appel du premier pas
(« `best_signal` has `#[serde(default, skip_serializing)]` — it is never serialized! »). Il ne la corrige jamais :
ses trois pas finissent « sans step_done ni réponse », et l'hôte s'arrête sur « 3 pas de suite sans élément réussi ».
Les pas ne s'arrêtent pas à la borne de 12 appels (ils durent 2, 9 et 2 appels) : chacun finit sur **deux fois la même
erreur du même outil**, que la garde `stop_on_repeated_error` (`agent.rs`, vers la ligne 2339) transforme en
`StopReason::RepeatedError`.

L'erreur vient du paramètre `view`, que DeepSeek remplit de lui-même, sur un dossier ouvert sans vue : « vue «
worktree:/…/c-10 » : couche inconnue (couche sans génération, 2a′-3) ». Une ligne d'invite qui l'interdit (« Do not
pass the view parameter to any tool… ») ne suffit pas : au tour suivant, il l'invente sous trois formes, toutes
refusées :

| forme de `view` | appels |
|---|---|
| `{"layer": "ui"}` | 4 |
| `{"layer": "master"}` | 3 |
| `{"worktree": "/home/lucied/essai-petites-mains/c-10"}` | 2 |
| (tour d'avant) `{"layer": ""}` | 1 |

Dans sa réflexion (`thinking/turn-1.md`), il ne pense jamais à clore son étape : il cherche, et c'est la garde qui
l'arrête. Il écrit une fois « le paramètre `view` est refusé ; je lis sans lui », puis le remet au pas suivant.

## Les cinq points

1. **La garde doit dire au modèle quelle erreur a clos son pas**, au début du pas suivant : « ton pas s'est arrêté :
   deux fois la même erreur de `read_file` : vue « ui » : couche inconnue… ». Aujourd'hui le pas suivant ne lit que
   « le pas a fini sans step_done ni réponse ».
2. **L'outil offre `view.worktree` et le refuse pour le dossier même de la tâche.** Un dossier ouvert comme dépôt
   neuf n'a pas de couche de travail à ce nom ; soit `view` désigne alors la vue courante, soit le refus dit qu'aucune
   vue n'est à passer ici (et les valeurs permises).
3. **Le balisage d'outil de DeepSeek fuit dans les arguments** : un `search_code` est parti avec
   `"query": "vue de recherche résultats par ligne signal bm25 vecteur</｜DSML｜ parameter><par…"`.
4. **La réservation d'un appel prend `max_tokens` (40 000) au prix de sortie**, soit environ 0,08 $ par appel sur
   DeepSeek, et refuse un appel bien avant que la dépense réelle approche du plafond. Un tour de 7 appels à 0,018 $
   a été coupé sous un plafond de 0,10 $, et un autre a été refusé d'emblée. La réservation devrait suivre la
   sortie réellement observée du modèle (un percentile des derniers appels, borné par `max_tokens`), ou un
   `max_tokens` déclaré par rôle. La règle « dépensé + pire tirage ≤ plafond » reste juste : c'est le pire tirage qui
   est mal estimé.
5. **Le « dépensé » de l'hôte compte des sommes jamais facturées.** Sur le registre de l'hôte isolé, 1,89 $ pour
   l'hôte contre 1,47 $ soldés avec leurs jetons. L'écart se décompose exactement :
   - **0,215 $ de deux réservations jamais soldées**, deux appels coupés quand l'hôte a été arrêté en plein vol
     (`POST /arret`) : un `google/gemini-3.8-flash` réservé à 01:08:59 (77 613 jetons d'entrée, 40 000 de sortie) et
     un `google/gemini-3.1-flash-lite` à 08:39:16. Ils restent comptés pour toujours ;
   - **0,203 $ de trois appels DeepSeek refusés en 400** (08:49:51 à 08:50:03), soldés sans jetons (`tokens: null`),
     mais comptés à leur valeur réservée.

   Une réservation jamais soldée et un refus compté comme une dépense sont deux défauts à part entière : un arrêt de
   l'hôte devrait solder ses réservations ouvertes à zéro (ou au relevé du fournisseur), et un solde sans jetons
   devrait valoir zéro.

## Les preuves

- Le registre : `~/essai-petites-mains/home/.local/state/rag3weaver/usage/2026-11.jsonl` (538 réserves, 536 soldes).
- Les pas : `~/essai-petites-mains/home/.local/share/rag3weaver/runs/<chat>/agent-*.json.zst` (tâches `pm-c-7`,
  `pm-c-9`, `pm-c-10`), avec les deux derniers résultats d'outil de chaque pas.
- La réflexion : `~/.cache/rag3db-banc-notes/cas/2026-11-29-deepseek-c-reflexion-turn-1.md`.
- La requête refusée par Vertex avant le lot `request-extras` :
  `~/essai-petites-mains/home/.local/state/rag3weaver/requetes-refusees/1795938603570-400-2584498.json`.

## Fin

Le ticket se ferme quand les cinq points ont chacun leur correctif et leur test, ou une décision écrite qui en
écarte un : la garde dit l'erreur qui clôt le pas, `view` ne piège plus un dossier sans vue, les arguments d'outil ne
portent plus de balisage DSML, la réservation suit la sortie observée, et ni un arrêt ni un refus ne laissent de
dépense fantôme.

## Le point 3, le 29 novembre 2026

Le lot `tool-args-markup-refused` refuse un appel dont les arguments portent une balise d'appel d'outil déclarée
(`templates/teammate/graphs/tool_args_markup.json` : `｜DSML｜`, `<|DSML|`) : l'appel n'est pas fait, et son résultat
demande au modèle des valeurs simples (`tool_args.markup` de `texts.json`). La cause, elle, reste ouverte : le
balisage vient de la façon dont DeepSeek, sous l'API compatible de Vertex, rend parfois ses appels, et il faudra relire
une réponse brute où il fuit pour savoir si notre lecture des appels (`openai_llm.rs`) peut le reconnaître et le
retirer elle-même.
