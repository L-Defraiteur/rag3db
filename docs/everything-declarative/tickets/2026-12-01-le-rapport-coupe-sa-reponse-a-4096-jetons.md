# Le rapport coupe sa réponse à 4096 jetons

- **État** : ouvert (1er décembre 2026), session everything declarative, trouvé en jouant le parcours de démo.
- **Gravité** : défaut de parcours. « Générer un rapport » échoue (« the reply was cut at max_tokens=4096 (finish:
  length) ») dès que le journal dépasse une trentaine de lignes, sur DeepSeek V4.1 Flash.
- **Atteignable en service** : oui. Un journal d'une journée de travail.
- **Touche rag3weaver** : oui (`templates/ide/report.mmd`).
- **Famille** : produit

## Ce que c'est

Le graphe du rapport borne la réponse de son `LlmNode` à `max_tokens=4096`. Le rapport demandé (quatre sections, leurs
sources numérotées, sous un schéma de réponse) dépasse cette borne sur un journal de 30 lignes, et l'échec coûte l'appel.

Sur l'hôte de démo, contourné le 1er décembre par une copie du graphe dans sa seule configuration
(`templates/ide/report.mmd`, `max_tokens=16384`) : le rapport s'écrit alors en 30 à 60 secondes.

## Ce qu'il faudrait

Une borne à la mesure du journal (16 384, ou dérivée du nombre de lignes), et un journal donné au rapport qui reste
borné lui aussi (les N dernières lignes, le reste résumé en chiffres). Un témoin : un journal de 60 lignes donne un
rapport entier sur un faux modèle qui répond à la longueur demandée.
