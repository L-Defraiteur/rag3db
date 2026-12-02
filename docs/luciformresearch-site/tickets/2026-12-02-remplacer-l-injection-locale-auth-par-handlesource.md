# Raccorder les références de l'authentification à HandleSource et au coffre

- **État** : ouvert, dépend de M2 et du coffre (2 décembre 2026)
- **Famille** : intégration
- **Gravité** : planification ; l'injection locale est transitoire
- **Atteignable en service** : non, pas de mise en ligne autorisée
- **Touche rag3weaver** : oui (`accounts::SecretSource`, lanceur de l'entrée publique)
- **Pour** : t0w3r-2, avec mémoire et t0w3r-main
- **Signalé par** : t0w3r-2, reprise S3

## Constat

S3 reçoit une capacité de résolution de références `secret://…`. Le coffre et `HandleSource` M2 ne sont pas
encore livrés. L'injection locale prévue avant le coffre passe par un fichier explicitement désigné par
`RAG3WEAVER_AUTH_SECRET_FILE`, privé, régulier, possédé par l'utilisateur de l'hôte et non lié symboliquement.
Il est chargé une fois par l'hôte ; le manifeste ne porte que les références. Les tests utilisent des fichiers
synthétiques ; aucun fichier réel n'a été lu ni créé pendant le lot.

## Travail attendu

Après fusion réelle de M2 et du coffre, fournir l'adaptateur de leur capacité sous `accounts::SecretSource`,
puis raccorder le lanceur à la source déclarée. Respecter les garanties et règles de rotation du coffre et
éviter une requête réseau au coffre par requête HTTP. La migration des valeurs appartient à Lucie.

Dépendance : `docs/memoire/tickets/2026-12-02-livrer-les-champs-secret-chiffres-et-le-refus-sans-cle.md`,
plan `docs/t0w3r/02-12-2026/04-l-admin-et-le-coffre.md`.

## Pour le fermer

Adaptateur sur master, témoins sur références manquantes, rotation et absence de valeur dans les réponses et
journaux. L'injection locale n'est plus le chemin nécessaire au lanceur. Aucun secret créé ou migré par un agent.
