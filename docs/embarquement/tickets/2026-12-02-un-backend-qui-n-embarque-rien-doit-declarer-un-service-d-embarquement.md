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
