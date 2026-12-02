# Une question expirée sans défaut doit être dite perdue

- **État** : en cours, reprise tty du 2 décembre 2026
- **Famille** : produit
- **Gravité** : réponse fausse : une échéance sans réponse est confondue avec un échec d'exécution
- **Atteignable en service** : oui, un outil déclare AskNode sans default, reçoit une boîte de questions mais aucune réponse avant within
- **Touche rag3weaver** : oui, dataflow/background.rs et listen_node.rs
- **Pour** : tty
- **Signalé par** : rapport tty du 2 décembre, section « Ce qui est en cours », premier point Qc ; reprise autorisée par Lucie le 2 décembre

## Constat et périmètre

Le minuteur ferme aujourd'hui une question sans réponse ni défaut avec statut
« échoué ». ListenNode la rend comme kind=failed. Le contrat Qc veut « perdue » :
le registre doit conserver une fin explicite et ListenNode doit rendre kind=lost
avec la raison de l'échéance, sans inventer de résultat ou de réponse par défaut.
Une réponse tardive reste refusée. Les fermetures pour une autre raison et les
questions avec défaut gardent leurs propres sémantiques.

## Preuve attendue

`dataflow::ask_node::tests::an_expired_question_without_a_default_is_kept_and_reported_as_lost`
joue le vrai graphe AskNode → ListenNode avec une boîte et sans réponse. Il vérifie
la fin conservée, le rapport de l'écoute, l'absence de valeur et le refus tardif.
Témoin commité/poussé puis rouge sur SHA figé avant tout correctif, vert ensuite.

## Frontières

Rouge observé sur05f95a9efbb3e77f419b009ab76fb4c102b68076 à luciepc :
0PASS/1FAIL/0ignored, assertion statut « échoué » au lieu de « perdu »,1,08s.
Journal exclusif `~/.cache/rag3weaver-build/journaux-tty/2026-12-02-question-expiry-lost-red-05f95/witness.log`,
SHA a432851375d5aa404184da9d6f449a448446503a2fcda7bd8004769df55f55fd.
Portée de validation `validation-w6hl901p` ; log complet et charge copiés dans
ce même dossier avant la correction. Aucun rejeu du rouge.

Le correctif ne change que la fin du minuteur propre à la question et la lecture
du statut perdu par l'écoute. Une impossibilité de poser la question ou un refus
pour dépassement du nombre de questions restent des échecs explicites, distincts
de l'expiration.

Ni persistance ni reprise après redémarrage dans ce lot ; ce travail nécessite
son ticket propre au prochain point Qc. Ni carte « Depuis ta dernière visite »
ni décision SelectRecordsNode/relations. A2 reste en file derrière ED ; ce lot
ne dépend pas d'A2 et ne le modifie pas. Les journaux du pousseur sont préservés.

## Fin

Témoin rouge puis vert, non sauté, régressions questions/écoute vertes, dépôt au
pousseur et validation de l'atterrissage. Le ticket reste ouvert jusque-là.
