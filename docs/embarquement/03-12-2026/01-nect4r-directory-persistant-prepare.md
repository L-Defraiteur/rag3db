# Lot3 nect4r : backend persistant préparé et qualifié sur luciepc

[PR privée41, brouillon](https://github.com/L-Defraiteur/nect4r/pull/41), tête
`57e52fc835d455eb45f179cf2f6f2938f0f1077e`, code qualifié
`0e27dd573e22b02d7644ca0328319384a89bf414` ; seuls README/rapports/ticket/manifeste
changent entre ces deux têtes. Aucun déploiement ni clé réelle. Le ticket parent
reste ouvert pour l'intégration et les suites du plan.

## Résultat

PersistentDirectory est disponible en bibliothèque sous feature native-store,
éteinte par défaut. Tenant et clés Admin/Service sont dans le cœur déclaré ;
Account, Service et Customer keys dans la base du seul tenant. Devise explicite,
Money6 partagé (structure de stockage déclarée et codec validé, pas nouvelle
primitive Money du moteur), external_id idempotent par tenant ; secret absent de
la sérialisation, empreinte SHA256/préfixe seuls.

PreparedBackend::load/open_on_disk, buffer_pool du manifeste, montage des réactions
et fermeture explicite ; un backend à la fois pour les opérations de configuration.
La racine appartient à une seule instance par verrou système. Les mutations
réutilisent les politiques du Directory sur les seuls records touchés, passent
par transaction, CatalogEvent puis get_many, et publient ensuite le cache.
resolve/key et KeyAssociations ne lisent pas la base, même pendant le verrou du
writer. Refus avant commit : cache existant conservé, candidate non publiée.
Issue de commit/publication incertaine : réouverture exigée avant réadmission.

Les ports sont ceux de3d main0f1747efab3688312d71c115c64007085aad67ee.
AppState.with_persistent_directory installe Directory et KeyAssociations sur la
même instance. KeyUsage reste séparé lot5, indisponible par défaut : les routes
conservent leur503 sans Current fabriqué. Aucun CRUD HTTP Account/Service ni
bootstrap opérateur ajouté, serveur existant toujours en mémoire.

## Preuves

Source publiée avant chaque exécution, poste CPU luciepc, plafond32G et timeout :
**124tests natifs +117sans feature,0échec/0ignoré** sur0e27dd5. Dont réouverture,
politiques sans changement du nom, expiration finale/grâce, rotation/révocation,
placement physique des3sortes de clés, appartenance et étranger sans ouverture,
external_id, devise incompatible, propriétaire de racine unique, cache pendant
writer et véritable refus d'ouverture native sans clé fantôme ni invalidation
erronée d'une clé existante.

Rouges préservés : ancien pin364a exigeant un modèle lexical ; f9cb49a perdant la
devise et sans appartenance ;500a632 sans Key dans le cœur ;382a183 invalidant
le cache après refus d'ouverture. Les refus SDKfc64 avant tests, target non marqué
et erreurs de compilation intermédiaires sont aussi conservés, sans les confondre
avec des tests joués. L'ancien target a été déplacé intact après absence de
processus propriétaire, pas marqué à la main pour obtenir un vert.

77preuves, manifeste SHA256
`5b4b753330d716ec92eccd8595046974cd5950fd23616e8e086cf05641217c8d` :
PC ~/.cache/rag3weaver-build/emb-tenant-directory-20261202-proof-manifest.json ;
copie portable tablette ~/.cache/embarquement-notes/tenant-directory-20261202,
77tailles/SHA revérifiés. Le même manifeste est dans la PR privée
`docs/tenant-directory-proof-manifest.json` ; rapport détaillé
`docs/2026-12-02-persistent-directory.md`.

## Dépendances réelles

Le loader lexical commun a été corrigé : pin
`e9a7e5b2b6f9675d4c91b300bcbba3a306609753`,4témoins natifs et check_features9/9
verts, propre. Lot rust emb-lexical-backend-02-12 déposé au pousseur avec
attestation exacte. Son parent emb-nect4r-mesure-bases a atterri PR1189/d076b4f280 ;
le dépôt du correctif n'est pas encore une preuve de son atterrissage. Vérifier
queue/log/landed avant le pin final ou une intégration.

G a préparé séparément le SDK2589, source d36b42b76f, branche sdk-ci-nect4r-20261202,
ticket `docs/optimiseur/tickets/2026-12-02-sdk-moteur-ci-nect4r.md`, recette
`docs/optimiseur/02-12-2026/sdk-ci/README.md`. Capsule privée PC
~/.cache/rag3weaver-build/sdk-ci-nect4r-20261202-01/rag3db-sdk-2589c50f6b-linux-x86_64-glibc2.43.tar.gz,
SHA256 e3b2d9d1bc66a8e60a406563bcccb74497924a4b0ffab685e5ab2878c10f3b1e.
C++ déplacé puis archive extraite/chargée en environnement isolé sans SDK installé :
BUILD_ID/vector/écriture/réouverture/maps verts. GLIBC2.43/GLIBCXX3.4.32 requis,
pas de qualification par le seul rc0 de ld-linux--list.

**À Lucie : choix publication/accès du SDK et activation CI.** Rien de cela n'a
été exécuté ici. Ensuite jouer réellement native-store sur le runner ; la CI
ordinaire test/console ne le joue pas et ne peut pas qualifier la persistance.
PR41 reste brouillon jusque-là. Mesures du cache/capacité du plan non déclarées
livrées :512Mio est une borne de fixture multi-entités, pas une capacité démontrée.
Le refus16Mio, puis une entité réouverte sous128Mio, restent distingués des coûts
PK et file d'éviction suivis par hotfixs.

## Reprendre

- PC : ~/git_workspaces/embarquement/02-12-2026-tenant-directory-store ; branche
  emb/2026-12-02-tenant-directory-store, tête57e52fc835d455eb45f179cf2f6f2938f0f1077e.
- Tablette : ~/git_workspaces/emb-nect4r-store-20261202, même branche/tête, propre.
- Target PC : ~/.cache/rag3weaver-build/target-embarquement-nect4r ; SDK2589 imposé
  par lib-des-passes, pas le symlink courantfc64. Aucune réservation de service.
- Prérequis commun : WT tablette cx-emb-lexical-backend-20261202-r1, PC
  embarquement/02-12-2026-lexical-backend ; branche homonyme de la tablette,
  têtee9a7e5b2b6f9675d4c91b300bcbba3a306609753, target-embarquement-sonde.

Lire d'abord queue/log/landed du pousseur, la PR41 et le ticket SDK G sur sa
branche si nécessaire. Ne pas rejouer les verts sans changement ni nouveau
signal ; le prochain nouveau témoin requis est la vraie CI native après le geste
réservé à Lucie. Arbre reçoit la tête qualifiée et les limites ; le ticket persistant
et les compteurs lot5 restent distincts.

Suite préparée après publication du port Services :
[adaptateur strict, migration et nouveau Reprendre](02-adaptateur-services-persistant.md).
PR46 qualifiée PC137natifs/122sans feature, PR41 préservée, aucunGO SDK/intégration déduit.
