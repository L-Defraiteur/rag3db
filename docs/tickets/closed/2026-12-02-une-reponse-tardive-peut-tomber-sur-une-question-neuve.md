# Une réponse tardive peut tomber sur une question neuve ouverte sous la même poignée

- **État** : fermé le 2 décembre 2026 par le lot `answer-own-question`. Voir « Fermeture ».
- **Pour** : tty, avec les questions des graphes (`AskNode`, `answer_question`)
- **Famille** : produit
- **Gravité** : moyenne. Une réponse destinée à une question finie peut devenir la réponse d'une autre question, d'un
  autre appel ou d'un autre agent, sans que personne ne le voie.
- **Atteignable en service** : oui, dès que deux graphes posent des questions sous le même nom de nœud et qu'une
  réponse arrive après que la fin de la première a quitté le registre
- **Touche rag3weaver** : oui (`dataflow::background::Registry::free_handle`, `Registry::answer`)

## Ce que c'est

Une poignée de question (`#q`, le nom du nœud) redevient libre dès que sa fin quitte le registre : les fins gardées sont
bornées en nombre et en âge (`end_bounds`). Le registre de l'hôte est celui du processus. Une question ouverte ensuite
sous le même nom reprend `#q`.

Le lot `ask-timer-own-question` (2 décembre 2026) règle le minuteur : il ne ferme plus que sa propre question (numéro de
l'entrée, comparé sous le verrou). La **réponse**, elle, reste désignée par la seule poignée : `answer_question {handle:
"#q", …}` envoyée tard par un agent, après le départ de la fin de sa question, est prise par la question neuve.

## Ce qu'il faut

1. Une poignée de question jamais réemployée dans la vie du processus (un suffixe unique dès la première), ou une
   poignée qui porte le numéro de l'entrée et que `answer` vérifie.
2. Une réponse à une poignée inconnue ou finie refusée en le disant, comme aujourd'hui.
3. Un témoin : une question répondue, sa fin chassée du registre, une question neuve sous le même nom ; la réponse
   tardive à l'ancienne poignée est refusée, la neuve reste ouverte.

## Critères de fin

Le témoin du point 3, rouge puis vert, déposé avec le correctif.

## Fermeture

Le lot `answer-own-question` (2 décembre 2026) donne à celui qui répond la poignée avec le numéro unique de sa question
(`#q@17`) : `AskNode` la passe à la boîte (appel MCP, boîte d'une tâche), et `Registry::answer` la compare sous le
verrou du registre. Une réponse dont la question a laissé sa poignée à une autre est refusée en le disant ; la neuve
reste ouverte. Le graphe garde `#q` ; seul un suffixe `@<chiffres>` est lu, les autres poignées sont inchangées. Témoin :
`dataflow::ask_node::tests::a_late_answer_is_refused_once_a_later_question_took_its_handle`, rouge puis vert.
