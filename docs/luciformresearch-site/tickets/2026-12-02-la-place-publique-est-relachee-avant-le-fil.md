# Garder la place d'une requête publique entre réception et fin du traitement

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : borne de concurrence contournable par une course
- **Atteignable en service** : non pour le site, aucune mise en ligne autorisée
- **Touche rag3weaver** : oui (`DaemonServer`, `PublicEntry::try_enter`)
- **Pour** : t0w3r-2
- **Signalé par** : t0w3r-2, inspection du raccordement S3

## Constat et preuve

Dans `daemon_host.rs`, le fil de réception fait `p.try_enter().is_none()` : la garde obtenue est immédiatement
lâchée. Le fil de traitement reprend ensuite une place avec `and_then(|p| p.try_enter())`, mais sert la requête
même si cette seconde acquisition rend `None`. Plusieurs réceptions peuvent passer pendant ce trou et dépasser
`MAX_IN_FLIGHT`. Lecture sur la base de S3 `93c2de439c`, issue du lot S2.

## Travail attendu

Réserver une seule fois à la réception, transporter une garde possédée dans le fil et la garder jusqu'à la fin.
Écrire un témoin déterministe qui retient les traitements entre réservation et exécution : au plus la borne
entre, les autres reçoivent 503 sans fil de traitement. Ne pas augmenter la borne ni compter les workers locaux
comme une garantie équivalente.

## Pour le fermer

Témoin rouge puis vert, preuve de libération sur réponse, échec de création du fil et arrêt de l'hôte ; lot
fusionné par le pousseur. Ne pas déployer l'entrée publique avant correction de cette borne.
