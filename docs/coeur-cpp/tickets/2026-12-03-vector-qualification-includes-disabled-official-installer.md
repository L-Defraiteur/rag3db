# La qualification vectorielle inclut un installateur officiel désactivé

- **État** : ouvert (3 décembre2026),74cas passés et1désactivé non jugé, qualification globale incomplète
- **Famille** : moteur
- **Gravité** : périmètre de qualification non explicité, aucune régression moteur observée
- **Atteignable en service** : non, recette des tests vectoriels
- **Touche rag3weaver** : indirectement, provenance de qualification du lot cache de balayage
- **Pour** : cœur C++ et orchestration pour le périmètre des suites

## Constat avant toute suite

Reprise d443eade59/moteur4fa, branche PC cx-core-replay-pc-20261203 : le binaire e2e exécuté avec le dossier des .test vector donne75cas XML,74passés/0échec/1désactivé. small.DISABLED_InstallOfficialExtension a status=notrun/result=suppressed. Code natif0, runner strict rouge, aucun e2e lancé dans cette portée. Sources/empreintes et journaux : docs/coeur-cpp/03-12-2026/vector-result.json et ~/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc sur luciepc. Attente/reap faits,0résidu ; poste rendu43,109649s, mémoire212Mo/swap0/oom0.

La fixture extension/vector/test/test_files/small.test409–413 comporte -CASE InstallOfficialExtension, -SKIP puis -SKIP_STATIC_LINK et FORCE INSTALL vector FROM http://localhost/extension/repo/. Le -SKIP vient de7499eee6cd (3juillet2025), avant le lot cache ; aucune assertion exécutée ni panne de ce cas. Le qualifier vert serait faux, le réactiver impose un serveur/contrat de fixture absent de cette reprise.

## Travail restant et fin

Orchestration/cœur : décider et documenter le périmètre admissible, ou préparer une fixture locale isolée avec rouge puis vert si l'installateur doit être qualifié. Aucun retrait de -SKIP, téléchargement, service HTTP ou interprétation du74/74comme75/75 implicite. Ne pas rejouer les74tests par habitude : leurs preuves restent acquises. L'e2e générale encore non jouée peut être exécutée dans une portée distincte après ce diagnostic, sans clore cette question.

Fin : périmètre approuvé et preuve correspondante conservée ; le lot cache n'est pas annoncé globalement vert avant cette clôture. Ce ticket ne remplace pas celui du rejeu de G et n'attribue aucune régression au moteur.
