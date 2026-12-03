# Livrer les champs Secret chiffrés et le refus sans clé

- **État** : ouvert, composition Money/Secret qualifiée sur Money atterri ; attestation exacte puis redépôt à contrôler.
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

## Reprise autorisée du 2 décembre

Branche propre `cx-memoire-secret-fields-m1`, base `f4f3ba741a`. La file,
`log.tsv` et `landed.tsv` de luciepc confirment le dépôt du backfill ; il n'est
pas encore atterri. Aucun partage de son worktree pendant le passage du relais.

Le premier témoin passe par `PreparedBackend` et les graphes déclarés
`EntityRecordNode` put/get. Le schéma JSON reste standard (`string`), la
déclaration de stockage porte `type: secret`. Il observe la réponse, une
lecture normale et la colonne physique, puis le refus sans clé sans écriture.
Les seules clés sont des octets synthétiques dans un dossier temporaire hors
Git, mode 0600. Publication du témoin avant son premier essai.

Frontières à protéger : identité et texte indexé excluent les secrets ; les
nœuds communs d'écriture protègent aussi les chemins hors outil ; les lectures
projettent une poignée et last4. Les miroirs `files` sont refusés explicitement
pour les entités Secret tant que leur restauration d'enveloppes n'est pas
qualifiée. Aucun schéma de rotation, résolution hôte M2 ou migration réelle
n'est déduit de M1. Les journaux, instantanés et erreurs font partie du
contrôle de non-divulgation, pas uniquement la colonne SQL.

## Rouges publiés et observés

- `882f528707` : le vrai parcours du backend refuse `type: secret` au
  chargement (`unknown variant`), 0/1 ; journal `red.log`.
- `c297457702` : trois témoins de primitive, 0/3 ; les contrôles positifs
  échouent sur les refus explicites de la primitive non implémentée, pas
  sur une erreur de compilation. Journal `crypto-red.log`.
- `6fa1398e63` : déclarations interdites et non-divulgation des erreurs
  ajoutées avant correction ; deuxième rouge déclaré conservé dans
  `guards-red.log`.

Racine des preuves à luciepc :
`~/.cache/rag3weaver-build/cx-memoire-secret-fields-m1-02dec/`.
Aucun de ces rouges ne constitue un résultat du chiffrement ou du refus
correct d'une clé. Le raccord et sa qualification restent en cours.

### Diagnostic du premier raccord

Sur `b8811e0422`, les trois témoins de primitive sont verts (0 ignoré).
Le parcours déclaré reste rouge avant exécution : le générateur du témoin
a omis le séparateur obligatoire ` -- ` de `%% param: record json!`.
C'est un défaut de harnais, non une qualification du produit. Le corriger
seul, puis observer le parcours avant toute autre correction. Journaux
`crypto-v1.log` et `e2e-v1.log`, ancien rouge conservé.

### Diagnostic de l'erreur de validation

`d54b938438` : 1/2 e2e, déclarations dangereuses refusées ; le témoin
`qZ9` montre que le validateur d'EntityRecord recopie une valeur Secret
refusée dans son erreur. Corriger le rendu des erreurs des écritures Secret
et des paramètres déclarés du backend, sans modifier la validation elle-même.
Le refus de schéma garde le chemin, jamais la valeur. `e2e-v2.log` conservé.

### Contrôle des autres entrées et des projections

`2f1a2707b9` atteint écriture chiffrée, lecture déclarée, refus sans clé,
déchiffrement indépendant avec AAD et get_many ; le témoin s'arrête sur
find_by_field, dont les colonnes Cypher sont qualifiées (`n.value`) :
le harnais attendait seulement `value`, et le projecteur ne traite pas
encore cette forme. Respecter les noms déjà rendus et projeter toutes les
colonnes qualifiées du champ ; ne pas changer tout le dialecte pour M1.

L'audit identifie aussi trois entrées à éprouver avant correction :
validation des Secret dans l'ancien CatalogConfig (identité/default),
propriétés de relation Secret imbriquées, et fichier de maître dans un
dépôt Git nu. Ajouter les témoins, les publier, les voir rouges ; les autres
entrées du catalogue doivent préserver le même refus que le backend déclaré.

`c44223950f` : les quatre témoins de frontière sont rouges, les trois
primitives restent vertes, aucun ignoré (`edges-red.log`, 3/4/0). Causes
directes : validate_schema ne valide que les KB ; DDL relation ne regarde
que Secret au premier niveau ; chargeur ne détecte que .git ; projecteur
ne lit que les noms courts. Correction partagée des règles Secret, sans
changer les noms de colonnes déjà rendus ni le contrat des autres champs.

## Qualification auteur finale

Produit `4ef139bae0` : 7/0/0 unitaires CPU, 2/0/0 e2e Secret,
27/0/0 e2e_code_sync et 3/0/0 e2e_fichiers_entite. Les treize preuves
réempreintées sont identiques local/luciepc ; les anciens rouges sont gardés.
Rapport et reprise : `docs/memoire/02-12-2026/03-champs-secret-m1.md`.
L'attestation de tête et le dépôt `memoire-secret-fields-m1` restent des
opérations distinctes, consignées au journal du pousseur. Ne pas déduire
M2–M5 ni un geste réel de Lucie de ce vert.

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

## Composition préparatoire r2, non qualifiée

G confirme le pin source Money a299, inchangé depuis dépôt, et recommande
la qualification sur Money réellement atterri avant redépôt. Le train
0c441ea2a1 n'est pas utilisé comme base produit. Les sources a299 et cec
sont composées en privé par patches nets avec git apply --3way --index.
L'archive conserve bases/ours/theirs et marqueurs avant résolution ; elle
est une reconstruction déclarée, pas le journal original du pousseur.

Les résolutions gardent Money et Secret comme variants distincts, les deux
primitives money_fields/contains_secret, les deux politiques NULL et les
validations Money avant chiffrement/mise en file. config.validate appelle
validate_secrets et garde money_spec pour chaque champ. La devise/échelle
sur FieldDef et SimpleFieldDef restent celles de Money. Tous les ajouts
Master et nouveautés sont conservés.

Un juge de composition est écrit avant qualification :
a_money_and_secret_record_keeps_exact_units_and_refuses_before_mutation.
Vrai backend déclaré, entier au-delà de2^53, carte Money native, devise et
échelle du champ, NULL, refus de flottant/devise/scale dans la valeur,
prévalidation de lots ingest/update, refus sans clé et maintien du chiffré.
Clé privée synthétique seulement. Les deux tests qui manipulent la variable
de clé partagent une garde de fixture, pas une clé réelle. Aucun Cargo,
compilateur, modèle, DB ou service lancé pour cette préparation.

M1 n'a pas de constructeur Secret<T> : la composition prouve la coexistence
Money+Secret chaîne dans une même entité ; aucun Secret<Money> prétendu.
Les anciens rouges Money et M1 restent attachés aux sources originales.

## Base réellement atterrie, reprise r3

Money a299 est intégré par le pousseur à02:34:19/PR1218 dans
`7264d3abc804105c52251d928c4c79bd6fe737ee`, après seconde passe automatique
(lib3555/0/147, navigateur116/0/0). Fresh fetch et ascendance vérifiés.
Nouvelle branche `cx-memoire-secret-money-r3`, WTlocal
`memoire/03-12-2026-secret-money-r3`, depuis ce master exact. Seul le delta
M1 est porté depuis la composition préparatoire76208 ; aucune duplication
des commits Money, aucun train non atterri pris comme base. Tous les chemins
produit s'appliquent proprement ; le conflit documentaire de ticket garde
l'historique M1 et la reprise, rien de Money n'est retiré.

Qualification prévue sur tête publiée/propre, poste CPU32G/highmax/j8 :
7unitaires Secret CPU,8unitaires Money,6Money-field natifs,3e2e Secret
(dont le juge Money+Secret),code_sync27 et miroir3 ; puis check_features
sur la tête exacte avant redépôt. Les comptes restent attendus, pas acquis.
Toujours matériel synthétique ; pas de Secret<T>, hôte, migration ou clé réelle.

## Qualification de composition sur Money intégré

Source `a1c0015b2e37a4619b08e0a469cf94121ccb4783`, base Money intégrée
7264d3abc8 :3/0/0 e2e Secret (dont juge commun),6/0/0 Money-field,
27/0/0 code_sync,3/0/0 miroir,7/0/0 SecretCPU et8/0/0 MoneyCPU.
Aucun de ces comptes ne réutilise la preuve de G. Onze fichiers/fonctions
Money sont identiques à la base intégrée.50fichiers de preuves et conflits
réempreintés sur les deux hôtes,0écart ; SHA du manifeste brut
be96a2a5b28d727e2b3bcfeb38f96d6689e47fb66c349b931a9449f2b503d2af.
Rapport/reprise : docs/memoire/03-12-2026/02-composition-money-secret.md.
Attestation de la tête exacte et redépôt restent distincts ; t0w3r n'est
pas débloqué par le seul prototype r2. Toujours matériel synthétique seul.
