# Amorcer les quatre sessions neuves depuis les travaux du 2 décembre

- **État** : fait `d1d60fd76281e24b0c7f953ea2cad169dec8b27b` (passation publiée le 2 décembre 2026)
- **Famille** : produit
- **Gravité** : planification — quatre sessions ouvertes sans consigne ni périmètre repris
- **Atteignable en service** : non (coordination et documentation)
- **Touche rag3weaver** : non
- **Pour** : orchestration
- **Signalé par** : Lucie, le 2 décembre 2026, après l’ouverture des sessions `t0w3r-main`, `t0w3r-2`, `nect4r-main` et `nect4r-2`

## Demande

Écrire une passation immédiatement exploitable pour les quatre sessions vides. Elle doit attribuer un périmètre à
chacune, donner les premières consignes, relier les tickets existants ou ouverts pour les suites manquantes, et
empêcher qu'une session recommence un lot déjà dans la file du pousseur.

## État vérifié

- Les quatre noms de session viennent de Lucie. Les pages de référence sont les rapports du 2 décembre sous
  `docs/t0w3r/`, `docs/luciformresearch-site/`, `docs/nect4r-main/` et `docs/nect4r-2/`.
- À 19 h 17, heure de Paris, le pousseur de luciepc n'était pas en pause. `t0w3r-p0-systemd-read`,
  `logo-rag3weaver`, `public-entry-search`, `nect4r-2-tariff-tiers-3` et `ide-i18n-base` figuraient encore dans
  `queue.tsv`, ainsi que `money-core`.
- `hive-usage-page` avait une branche distante mais n'était ni dans `queue.tsv` ni `landed.tsv` ; son rapport dit que
  l'attestation `check_features` manque.

Cet instantané ne remplace pas une nouvelle lecture de la file à la reprise.

## Critères de fin

- Une page donne quatre messages de démarrage copiables, chacun avec sa page de référence, son premier contrôle, son
  prochain travail, ses dépendances et son point d'arrêt.
- `docs/README.md` pointe vers la passation du 2 décembre plutôt que vers celle du 16 novembre comme point d'entrée
  courant.
- Les tâches sans ticket reçoivent un ticket dans le dossier de leur session avant que la passation leur soit envoyée.
- La page distingue explicitement le dernier état observé des états à re-vérifier, et interdit de dupliquer une tête
  déjà en file ou atterrie.
- La page est publiée par le train docs. Ce ticket est ensuite déplacé dans `docs/tickets/closed/` avec l'état et le
  commit de la passation.
