# Qualifier le chemin idéal du premier équipier

- **État** : fermé — intégré da818e1fdac2f87a9e27559a9f252a562e374294, PR1232, vérifié le 3 décembre 2026
- **Famille** : produit
- **Gravité** : planification ; prouver le parcours d'outils avant sa comparaison au vrai modèle
- **Atteignable en service** : oui, création déclarative d'un backend par un équipier
- **Touche rag3weaver** : oui, témoin teammate, chemin agent déclaré et outil d'alignement
- **Pour** : banc
- **Signalé par** : reprise de docs/banc/02-12-2026/01-rapport-de-la-session.md, sections Reprendre et chemin idéal

## Reprise et preuves antérieures

Le témoin est déjà poussé sur banc/02-12-2026-equipe-temoin-1, b5ebd1df4903c75c8ad72237656d27da121fa663. La sonde intègre les dépendances non atterries : banc/02-12-2026-equipe-sonde, ae129bb52bb25d625f922feb4ac73597b770ed13.
Dernier rouge relu sur luciepc : temoin-equipe-c0cb19d51b-185410.log, unknown argument path sur list_files. Le correctif déjà poussé remplace path par path_prefix dans le chemin déclaré ; aucun rejeu depuis la pause.

## Travail attendu

Rejouer le témoin exact sur la sonde figée, avec grille et journal propres, sous poste cpu/32G et borne globale. Ce résultat qualifiera la sonde seulement. Après atterrissage effectif de template-donnees, ed-create-backend-files, created-backend-param et declare-schema, reposer le témoin sans ses parents sur master dans une branche neuve ; jouer le témoin et les suites requises/check_features puis déposer au pousseur. Ne pas redéposer les dépendances en file.

Au relevé initial de reprise : template-donnees est atterri (a021b3b0a0), film-2 aussi (5985fe9e57, PR1160) ; ED/files, A2 et declare-schema restent en file. La passe réelle DeepSeek filmée ne commence qu'après dépôt du témoin1 et vérification du budget autorisé ; aucun secret ou service modifié pour cette reprise. Les décisions de licence et autres gestes réservés à Lucie restent en attente.

## Fin

Témoin idéal vert sur tête reposée sans parent, grille conservée, dépôt fusionné vérifié ancêtre de master, puis comparaison réelle suivie avec preuves et limites. Le ticket archi sur la négation reste chez archi ; ne pas le fermer par cette qualification.

## Rouge acquis après reprise

Sonde figée ae129bb52bb25d625f922feb4ac73597b770ed13, vrai témoin1joué/1FAIL/0ignored/3440filtered,1.98s ; Cargo101 et superviseurROUGE/codeappelant1. Preuves PC ~/.cache/rag3weaver-build/banc-reprise-20261202-ae129bb52b/{run.log,exit-code.txt,validation/validation-oala1o2v}. Le premier appel accepte path_prefix mais rend depth1/dossierpieces/0fichier ; assertion the pieces listed échoue. Le contrat déclaré de list_files documente depth1 et all, et les exemples de préfixe de dossier terminent par /. Classement(c) : chemin idéal incomplet, demander pieces/ et depthall pour découvrir les deux pièces, sans modifier l'oracle ou le produit. Pas de rejeu identique sans cette correction ; le témoin garde ses cinq réponses et tous ses pièges.

## Vert acquis sur la sonde corrigée

e961863b835df957ee5d0800661544ae85a2bfd7 :1PASS/0FAIL/0ignored/3440filtered,7.27s ; rcappelant0 et validation-ef61peg9 VERT0/restes[]/nettoyé. Grille12modèle/12outils,205926/10457jetons estimés parcaractères, sansmodèleréel. Oracle16liens/cinqréponses/pièges inchangé. Lespreuves rouges et vertes sont conservées sur deuxpostes et manifestées dans docs/banc/02-12-2026/03-preuves-reprise-temoin-1.md.

La comparaison de trace a aussi été réparée, rougepuisvert, pour les champs réels prompt_tokens/completion_tokens : ticket voisin 2026-12-02-l-aligneur-ignore-les-jetons-du-journal-reel.md. Le lot complet n'est pas atterri : les trois dépendances ED/files,A2,declare-schema restent enfile, donc reposé/master/dépôt/DeepSeek restent à faire. Aucune nouvelle attente de permission Lucie n'est inventée, le blocage est l'atterrissage réel.

## Reprise indépendante autorisée —3décembre après A2 intégré

Lucie lève la dépendance§4 : A2-4/ace502 et ownership intégrés b0ca44922d (PR1230/1229), landed et ascendance vérifiés. TTY coordonné, contrats d’accès aux seuls backends créés/refusvoisin/repliparent/call_with confirmés, aucune mutation de ses lots. [Rapport05](../../banc/03-12-2026/05-reprise-du-temoin-magasin-sur-master.md).

WT/branche neufs banc/03-12-2026-magasin-temoin-1 depuisb0ca, seuls huit commits du témoin +correctionsdepth/comptage reportés, sans aucun ancien parent. Sourceavantdocseb660089c4, poussée. Rouges historiques de découverte et de comptage conservés ; la passe à venir qualifie la composition corrigée sur master via les vrais outils, puis F9 exact/suites requises avant dépôt sans parent. Le ticket reste ouvert jusqu’à landed/ascendance du témoin lui-même. Aucun Vertex : inventaire/coupure UNKNOWN indépendants, pas de dépense induite par cette levée.

Qualification sur base intégrée : témoin magasin 1/0/0 et aligneur 2/0/0 ; voir rapport05 du3décembre pour source, oracle et manifeste. F9 exact puis dépôt restent à obtenir ; ticket ouvert jusqu’à intégration vérifiée. Aucun Vertex.

## Clôture après intégration

Lucie confirme PR1232 fusionnée ; contrôle RO surluciepc : landed.tsv associe source4d240bbb863dde6c1a191db67ad584a63a67b278 àda818e1fdac2f87a9e27559a9f252a562e374294, ancêtre confirmé deorigin/master88bfee518aea18ba3efda6e864770b1fc37857a9. Témoin magasin1/0/0, aligneur2/0/0 et F9exact9/9 conservés au rapport05. Le témoin magasin est clos ; la première tentative réelle àdeux reste portée par son ticket équipe distinct, sans condition d’audit global supplémentaire.

## Archive du prévol antérieur à la clôture


### Prévol du3décembre : parents actualisés

[Rapport du prévol réel à deux](../../banc/03-12-2026/03-prevol-du-premier-essai-reel-a-deux.md) : master36ed0f29cc, A1a021 et declare-schema00a7 intégrés ; ED/files2 c5b intégré PR1226/36ed pendant le prévol. A2 created-backend-param-2/3c8639b425 rendu pour conflit extension/rag3weaver/README.md lors de la repose sur36ed,04:51:18 horloge pousseur, porteurTTY. Ne pas rejouer sans résolution/redépôt. La fonction du témoin1 reste absente de master, b5eb et sondee961 nonancêtres ; aucun dépôt indépendant annoncé. Après A2 intégré, banc reprend ici la repose/dépôt sans parents selon la recette ci-dessus. L’ordre§4 ne permet pas de présenter la sonde comme le dépôt requis avant l’essai réel ; prévol sans appel payé.

TTY confirme le rendu README et une consigne directe Lucie de préserver A2 intact. Banc retire sa demande de redépôt/rejeu au titre du prévol, sans modifier tête3c863 ni présumer une levée de consigne. La reprise du magasin reste conditionnée à la livraison effective de sa dépendance ; pas de décision de dérogation ici.
