# Les scripts de passe d'archi exigeaient « CHECK_FEATURES VERT 8/8 » en dur

- **État** : fermé le 5 décembre 2026. Voir « Fermeture ».
- **Gravité** : un lot tout vert refusé au dépôt, après sa passe complète, dès que master compte une feature de plus.
- **Atteignable en service** : non (le poste de travail seulement).
- **Touche rag3weaver** : non (les scripts de passe d'archi, `~/.cache/rag3weaver-build/archi-lot*.sh`, hors dépôt).
- **Famille** : moteur
- **Pour** : rag3weaver archi.
- **Signalé par** : archi, le 5 décembre 2026, à la passe de `card-ack` ; c7 a demandé le ticket.

## Le constat

Les quatre scripts `archi-lot.sh`, `archi-lot-v1.sh`, `archi-lot-g0.sh` et `archi-lot-b2.sh` ne déposaient un lot que si
la dernière ligne de l'attestation valait exactement `CHECK_FEATURES VERT 8/8`. Le script `check_features.sh` de master
joue neuf jeux depuis le 5 décembre : toute passe verte finissait par « PAS VERT : … non déposé ». Le lot
`b2-team-bounds` (tête `9fcca8ebc6`, tout vert, `CHECK_FEATURES VERT 9/9`) a dû être déposé à la main, avec son
attestation (`CHECK_FEATURES_LOG`).

## Fermeture

La garde lit désormais `N/N`, quel que soit N : `tail -1 $J | grep -qxE "CHECK_FEATURES VERT ([0-9]+)/\1"`. Elle a été
essayée sur `9/9` et `12/12` (acceptés) et `8/9` (refusé). Les anciennes versions sont gardées à côté (`.avant-nn`).
Une passe déjà lancée garde le texte de son script : `b2-team-bounds` est le seul lot touché.
