# Livrer les champs Secret chiffrés et le refus sans clé

- **État** : ouvert, lot M1 après le dépôt du backfill des tours ; aucun code M1 écrit.
- **Famille** : produit
- **Gravité** : capacité manquante, préalable au coffre ; ne jamais remplacer le chiffrement par du clair.
- **Atteignable en service** : non comme champ chiffré livré ; le contrat est convenu, pas l'implémentation.
- **Touche rag3weaver** : oui, schéma, stockage et brique de chiffrement réutilisable.
- **Signalé** : accord mémoire/t0w3r du 2 décembre 2026, repris au départ donné par Lucie.

## Contrat et porteur

Mémoire porte M1 ; t0w3r-main consomme la brique, sans seconde implémentation.
Sources : rapport mémoire du2décembre, section Reprendre/Secret, et
`docs/t0w3r/02-12-2026/04-l-admin-et-le-coffre.md`, section « La brique commune ».
Créer le lot dans son propre worktree depuis master frais, après traitement du
lot prioritaire du tour sans vecteur.

Accord à réaliser : Envelope::seal/open sous une clé de données fournie par
l'appelant, XChaCha20-Poly1305 par chacha20poly1305, nonce24octets aléatoire,
AAD liant adresse/version ; KeyWrapper distinct, première réalisation par un
fichier32octets0600 hors dépôt nommé par RAG3WEAVER_MASTER_KEY_FILE. Type de
champ secret et enveloppe persistée {v,key_id,nonce,dek_wrapped,ciphertext}.
Sans clé, écriture refusée explicitement, jamais de repli en clair. La relecture
normale rend une poignée, jamais la valeur. Le raccord des poignées par l'hôte
et HandleSource vient avec M2, pas acquis par la présence d'un type Rust.

## Témoins à prépublier puis voir rouges

Écrire puis relire un champ secret par le vrai parcours du backend : poignée
et aucune valeur dans la réponse ou les octets persistés. Écriture sans clé
refusée. Ajouter les juges de la primitive : roundtrip avec AAD exact, refus
après changement d'adresse/AAD ou altération des bytes, fichier de clé hors
profil refusé. Les tests emploient uniquement des clés synthétiques privées ;
ils ne lisent aucun secret ou fichier de clé de Lucie.

Le détail de l'API/schéma et les témoins restent à écrire, publier et observer
rouges avant correction. Aucun résultat rouge/vert ni capacité livrée ici.

## Critères de fin

Parcours déclaré du champ secret branché et validé, enveloppe authentifiée,
refus sans clé et confidentialité des réponses/persistance prouvés ; suites
des chemins et attestation de tête, lot déposé puis réellement atterri par le
pousseur. Informer t0w3r-main au dépôt M1. M2–M5, migration des secrets réels,
rotation/versions/audit complets et commandes réservées à Lucie restent séparés.
