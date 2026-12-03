# Un backend qui n'embarque rien doit quand même déclarer un service d'embarquement

- **État** : ouvert (2 décembre 2026, embarquement ; relevé par la sonde des bases par tenant de nect4r)
- **Pour** : qui tient le chargement du manifeste (`PreparedBackend::load`) ; embarquement peut le prendre
- **Famille** : produit
- **Gravité** : basse. Un backend sans aucun signal dense (les bases de tenant de nect4r : comptes, débits, sessions)
  est refusé au chargement sans `models.embed` ni `embeddings` ; il faut lui déclarer un service factice (une adresse
  injoignable, `model: "none"`), et l'ouverture dit ensuite « embarqueur absent… vecteurs en dette ».
- **Atteignable en service** : oui, pour tout backend sans recherche par le sens.
- **Touche rag3weaver** : oui, `src/backend.rs` (le chargement du manifeste)

## Ce que c'est

Le 2 décembre, le manifeste de la sonde (deux entités, `signals: []` partout, aucune recherche dense) est refusé par
`PreparedBackend::load` : « ce backend ne déclare pas d'embarquement : `models.embed` (ou `embeddings`) est requis ».
`needs_embeddings()` rend pourtant `false` pour ce même backend une fois la déclaration factice ajoutée.

## Ce qui reste à faire

1. Un témoin rouge : un manifeste sans aucun signal dense et sans service d'embarquement se charge et s'ouvre, sans
   avertissement de vecteurs en dette.
2. N'exiger la déclaration que si `needs_embeddings()` le demande.

## Correctif et reprise autorisée

Correctif lexical e9a7e5b2b6 :4témoins natifs et check_features9/9 verts sur
l'ancienne base ; rouge logique source1b850455d8 avant correctif conservé.
Verdict officiel3décembre05:29:08 : lot rendu pour conflit de repose dans le
ticket Directory persistant sur b5352c2e50, absent de queue/landed. Reprise
autorisée par Lucie sur branche neuve cx-emb-lexical-backend-20261203-r2 ;
composition qui préserve les informations récentes des deux branches puis
requalification exacte avant redépôt normal. Ce ticket reste ouvert en attendant
l'intégration ; aucun modèle factice, SDK ou préparation PR41/46 modifié.
Rapport docs/embarquement/03-12-2026/03-repose-du-lot-lexical.md.
