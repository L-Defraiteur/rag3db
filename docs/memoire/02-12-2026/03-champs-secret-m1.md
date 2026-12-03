# M1 : champs Secret chiffrés, qualification auteur

Départ donné par Lucie après dépôt de `memoire-turn-backfill` à 21 h 18 min 46 s.
Lot neuf `cx-memoire-secret-fields-m1`, base `f4f3ba741a`, commit produit qualifié
`4ef139bae09920579fd4751cc5cfb35b2a01f59a`. Les commits suivants de ce lot ne
changent que les preuves et la documentation. Aucun secret ni fichier de clé réel
n'a été lu : les clés des témoins sont synthétiques, temporaires, hors Git.

## Ce qui est raccordé

Le champ déclaré `type: secret` utilise le type partagé de l'IR. Son schéma JSON
reste un schéma standard de chaîne. `PreparedBackend` monte le vrai parcours
`EntityRecordNode` put/get. Le catalogue chiffre avant mise en file ; les nœuds
communs Insert/Update authentifient aussi les enveloppes transportées à leur
véritable destination. Les lectures typées get/get_many/find_by_field et
l'enrichissement des recherches projettent une poignée et last4. Les projections
qualifiées sont prises en compte sans renommer les colonnes existantes.

La brique commune est `secret_fields::{Envelope, KeyWrapper, FileKeyWrapper}`.
XChaCha20-Poly1305, nonce aléatoire de 24 octets, DEK aléatoire par valeur,
enveloppement distinct sous une maîtresse de fichier. L'AAD du champ lie format,
cellule, entité, UUID, champ, génération et last4. Le HMAC de reconnaissance
emploie une clé dérivée de la maîtresse ; aucune empreinte simple de la valeur.
Les clés temporaires et la maîtresse en mémoire sont effacées à leur destruction.

Le chargeur exige `RAG3WEAVER_MASTER_KEY_FILE`, fichier canonique absolu,
régulier, du propriétaire courant, 32 octets, mode 0600, hors Git, y compris les
worktrees et dépôts nus. Liens symboliques et physiques refusés. Sans clé,
écriture explicitement refusée, sans repli en clair. Lecture de poignée possible
sans clé. Les erreurs de validation Secret omettent les valeurs.

La documentation autonome de la crate est
[`secrets.md`](../../../extension/rag3weaver/docs/secrets.md).

## Témoins rouges puis verts

| tête | observation conservée |
|---|---|
| `882f528707` | parcours déclaré rouge : type Secret absent |
| `c297457702` | 3 primitives rouges sur leurs contrôles positifs, compilation réussie |
| `b8811e0422` | primitives 3/0/0 ; rouge de harnais, séparateur du paramètre Mermaid manquant |
| `d54b938438` | déclarations dangereuses refusées ; rouge réel de divulgation dans l'erreur de validation |
| `2f1a2707b9` | écriture/relecture/refus sans clé et AAD acquis ; défaut de projection qualifiée atteint |
| `c44223950f` | 3 verts, 4 rouges : ancien schéma, relation imbriquée, dépôt nu, projection qualifiée |
| `4ef139bae0` | tous les témoins et suites ci-dessous verts |

Qualification à luciepc, sous poste cpu, 32 Go, high désactivé, quota 4 CPU, j8,
target privé de la session conservé :

| ensemble exécuté | verts / échecs / ignorés |
|---|---|
| primitives et frontières Secret, CPU sans features | 7 / 0 / 0 |
| e2e Secret, vrais graphes et base native temporaire | 2 / 0 / 0 |
| e2e_code_sync, exigé par les chemins | 27 / 0 / 0 |
| e2e_fichiers_entite, contrôle du miroir existant | 3 / 0 / 0 |

Les deux filets du lanceur sont exécutés séparément à chaque suite ; ce ne sont
pas de nouveaux juges M1. Les 7 + 2 fonctions M1 sont neuf juges, pas un juge
par assertion ou par appel SQL. Aucun ignoré n'est compté comme vert.

L'e2e vérifie le refus sans clé sans ligne partielle, la réponse put et la
lecture get, l'enveloppe physique, son ouverture indépendante et le refus d'un
AAD modifié, get_many/find_by_field, create/update directs, une valeur très
courte sans divulgation via last4, le maintien de la valeur après un refus, et
l'absence des valeurs synthétiques dans tous les fichiers réguliers du dossier
de la base après fermeture. Les 223 gabarits ou une qualification GPU ne sont
pas revendiqués par ces témoins.

## Preuves et dépôt

Les treize fichiers de qualification et de diagnostic sont réempreintés à
luciepc, copiés localement et comparés : zéro écart. Le
[manifeste](03-champs-secret-m1-qualification.sha256) a pour SHA256
`cb5a7b6660c4ac00cdf1a8fdf22a0a6fd0ed7f219f7db8e5b56244c1ba6abc28`.

- luciepc : `~/.cache/rag3weaver-build/cx-memoire-secret-fields-m1-02dec/` ;
- local : `~/.cache/rag3weaver-build/cx-preuves-memoire-secret-fields-m1-02dec/`.

L'attestation obligatoire de la tête exacte est `check-features.log`, à jouer
après ce rapport, arbre propre et gitlink à jour, avant tout dépôt. La file,
`log.tsv` et `landed.tsv` du pousseur font foi pour l'état du dépôt
`memoire-secret-fields-m1`. Le dépôt ne vaut pas atterrissage ; le ticket reste
ouvert jusqu'à cette vérification. Prévenir t0w3r-main au dépôt.

## Reprendre et limites

Worktree local et distant : `~/git_workspaces/memoire/02-12-2026-secret-fields-m1`,
branche `cx-memoire-secret-fields-m1`. Target à luciepc :
`~/.cache/rag3weaver-build/target-96-4ad3`. Avant une nouvelle commande, lire la
file et le journal ; diagnostiquer tout rouge, préserver les journaux antérieurs.

Secret ne peut être ni identité, ni texte indexé, ni original rawOf. Les formes
imbriquées, relations Secret, dérivées Secret, valeurs par défaut du stockage historique et miroirs de
fichiers Secret sont refusés ; rien n'est silencieusement persisté en clair.
Le SQL brut est privilégié et peut voir les enveloppes chiffrées. Pas de migration
automatique d'un ancien champ en clair. Résolution hôte des poignées, injection,
rotation, versions métier et audit complet restent M2–M5, non livrés par M1.
Aucun geste de provisionnement, migration ou révélation réservé à Lucie n'a été
fait. Le lot backfill et les autres worktrees sont conservés.
