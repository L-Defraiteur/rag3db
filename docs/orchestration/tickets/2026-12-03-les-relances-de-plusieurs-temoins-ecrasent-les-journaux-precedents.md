# Les relances de plusieurs témoins écrasent les journaux précédents

- **État** : ouvert, diagnostic lecture seule le 3 décembre 2026 ; pas de correctif pousseur engagé.
- **Famille** : outillage
- **Gravité** : perte de provenance des rouges isolés, agrégat final non vérifiable par tous ses bruts.
- **Atteignable en service** : non pour rag3weaver ; oui dans le pousseur lorsqu'un train échoue sur plusieurs tests.
- **Touche rag3weaver** : non, scripts du pousseur et conservation des preuves.
- **Pour** : orchestration / Codeparsers (pousseur)
- **Signalé par** : ED lors de l'archive demandée par Lucie du rouge enfant 05:08:01.

Train c2e05319ee, deux échecs navigateur : ancre dataset.lit et carte accord.
Le log officiel05:09:55 conserve l'agrégat de rondes instable2/1 pour les deux
tests. Pourtant les répertoires pusher-20261203-045114-923-ed-launch-pieces-2-relance-1/2/3
ne contiennent chacun que le dernier test carte, tous1/0/0 (2,20/2,21/2,21s).
Ne pas appeler ces trois bruts une archive des relances de l'ancre.

Lecture du cache pusher.sh, deduction_reruns : boucle i (ronde), puis boucle
s/t (chaque test échoué), mais jn=$(basename "$jd")-relance-$i ne contient
aucune identité du test. Chaque appel réutilise donc le même répertoire et
le même .out ; le PASS réécrit resume.log/relance.log pour le dernier test.
Le compteur r/v est calculé sur l'ensemble avant ce résultat final, d'où
l'agrégat peut rester rouge alors que les trois bruts survivants sont verts.

Preuves conservées dans journaux-ed/backend-reprise-docs-20261203/child-verdict-followup :
trois resume/relance survivants, source de fonction, SHA du cache, groupe
rouge, log officiel. Aucune modification du cache/file, aucune relance native.
Critère de fin : noms de preuves distincts par tête/ronde/test, témoins CPU
multi-tests rouge puis vert avant fix ; conservation des résultats de chaque
test et compatibilité avec les lecteurs de preuves. Ce ticket n'autorise
aucun changement de file ou correctif en place ; réparation séparée à coordonner.
