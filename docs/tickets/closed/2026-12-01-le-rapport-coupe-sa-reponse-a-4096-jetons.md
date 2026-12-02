# Le rapport coupe sa réponse à 4096 jetons

- **État** : fermé le 2 décembre 2026 par le lot `report-fresh-install`. Voir « Fermeture ».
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

## Fermeture

Le lot `report-fresh-install` (rouge f1cd55cc7a, tête 7a95e644d8, passe toute verte) : `templates/ide/report.mmd`
borne la réponse à `max_tokens=16384`, et ne donne au modèle que les `max_lines` dernières lignes du journal (200 par
défaut, un paramètre de la fiche), les plus anciennes comptées dans `earlier` ; la coupe se fait dans la fiche déclarée.
Le témoin `report_on_a_fresh_install::the_report_answers_long_and_reads_a_bounded_journal` joue un journal de 250
lignes par le vrai hôte et lit la requête envoyée au faux modèle : `max_tokens` de 16 384, au plus 200 lignes données,
`earlier` présent. La copie du graphe sur l'hôte de démo peut être retirée.
