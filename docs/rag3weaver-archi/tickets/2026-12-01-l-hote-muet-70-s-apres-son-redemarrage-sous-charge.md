# L'hôte reste muet 70 s après son redémarrage, sous la charge d'un train

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : moyenne. Un témoin rend un lot innocent ; et si le défaut est dans l'hôte, c'est peut-être le « en
  attente de l'hôte » que Lucie voit dans l'IDE.
- **Atteignable en service** : à départager (un hôte qui redémarre pendant que la machine travaille)
- **Touche rag3weaver** : oui (`daemon_host/atelier_fichiers.rs`, son témoin
  `the_context_gauge_follows_each_model_call_says_its_percentage_and_survives_a_restart`, et le démarrage de l'hôte)
- **Pour** : ED, auteur du témoin, qui le relie au « en attente de l'hôte » de Lucie
- **Signalé par** : archi, après le renvoi du lot `ide-report-4` par le pousseur, le 1er décembre 2026 à 00 h 08

## Ce qui s'est passé

Dans le train du pousseur, le témoin navigateur de la jauge de contexte a rougi : après le redémarrage de l'hôte que
le témoin provoque, la page `/chat` a affiché « l'hôte ne répond pas (rien en 12 s) : nouvel essai dans 5 s » pendant
70 s. Le script de la page tournait ; c'est l'hôte qui ne répondait pas. La machine n'était pas à court : 62 Go de
mémoire disponibles au minimum, trois passes lourdes en même temps. Les journaux sont à luciepc :
`~/.cache/rag3weaver-build/pusher-20261130-234949-236-ide-report-4/`.

## Ce qui est départagé

Joué seul, avec `TMPDIR` en mémoire, le témoin est vert **trois fois sur trois sur master** (187ebc4aa7) et **trois
fois sur trois avec le lot** (`ide-report-5`, 61f10a63a7). Le lot (le journal et le rapport, calculés seulement sur
leurs routes) n'ajoute rien au démarrage de l'hôte. Le défaut ne vient que sous la charge du train.

## Ce qui reste à faire

Rejouer le témoin sous charge avec `RAG3WEAVER_TRACE_REQUETES` (sur master depuis le 30 novembre), pour voir ce que
l'hôte fait pendant ces 70 s après son redémarrage : une requête qui attend un verrou, un chargement long à
l'ouverture, ou une file de requêtes servie trop tard.
