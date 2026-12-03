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

## Reprise Money/Secret autorisée le3décembre

Le pousseur a rendu M1 `cec03535f064b12489832ae3fa8065f8c2ffeb05` rouge
à02:01:39, à la repose dans le train Money, sur master `1b6f2a1677` :
`ir/src/value.rs`, `src/catalog.rs`, `src/schema.rs` (sous extension/rag3weaver).
C'est un conflit de composition, pas un échec des juges M1. Les anciennes
preuves M1 restent attachées à leur source, pas à une future union.

Lucie autorise une branche neuve et sa qualification avec matériel synthétique
seulement. WT `memoire/03-12-2026-secret-money-r2`, branche
`cx-memoire-secret-money-r2`, départ master frais1b6f2a1677. Avant code :
coordination avec G du pin Money et de la base réellement consommable. Money
`a29913e91c87ef7ea6668f29943c551653121c17` est encore en qualification :
son premier train est rouge navigateur, témoin isolé vertx3 puis seconde
passe automatique. Aucun atterrissage Money présumé.

Conserver les invariants Money (unités mineures exactes, monnaie/échelle,
normalisation stricte, NULL et redéclarations) et tous les refus/garanties
Secret (sans clé, AAD, non-divulgation, lectures par poignée). Résoudre
sémantiquement les primitives partagées, puis rejouer les témoins pertinents
et les suites exigées, et attester la nouvelle tête avant redépôt.

Archive initiale à luciepc :
`~/.cache/rag3weaver-build/cx-preuves-memoire-secret-money-conflit-03dec/`,
7fichiers, manifeste SHA256
`97ffed9522fd45e125c5a6dbb40083af6642fa80e9cb8ef0565ed51325f1aca3`.
last-repose.log est un instantané global, pas faussement attribué au conflit
M1 si le pousseur l'a remplacé depuis. Reproduction Git en WT privé possible
pour archiver précisément les trois conflits, sans toucher au pousseur.

t0w3r recevra le pin réellement consommable : qualification de la composition
et base Money établies ; ancien dépôt cec ne vaut pas autorisation ni garantie
pour une autre tête. Aucune clé ou donnée réelle de Lucie.
