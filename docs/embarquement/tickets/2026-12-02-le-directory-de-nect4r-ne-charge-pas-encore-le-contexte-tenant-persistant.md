# Le Directory de nect4r ne charge pas encore le contexte tenant persistant

- **État** : ouvert (3 décembre : backend préparé PR41/57e52fc,124natifs+117sans feature verts PC ; intégration et CI native en attente)
- **Pour** : embarquement, backend déclaré du lot3 ; arbre principal pour le raccord HTTP3d
- **Famille** : produit
- **Gravité** : moyenne : la mémoire seule ne restaure pas l'identité ni les politiques après arrêt, et ne suffit pas aux réponses de clés complètes
- **Atteignable en service** : oui, le serveur utilise MemoryDirectory par défaut ; backend persistant qualifié sur bases privées PC, pas intégré ni activé
- **Touche rag3weaver** : oui, son usage en bibliothèque par nect4r ; ne pas ajouter de logique métier nect4r dans son runtime

## Acquis et manque

nect4r PR38, mainaa12fbb264f7abbc851b8b8d1d75f83df5d01574 : Directory/NewKey,
PATCH, rotation atomique, politiques conservées et appliquées au chemin HTTP,
Money6 strict ;107tests locaux et CI verte avant fusion. Rapport
`docs/embarquement/02-12-2026/03-nect4r-key-directory-qualified.md`.

Le contrat de PR38 ne comprenait pas la persistance. La préparation PR41 fournit
maintenant les deux étages, Tenant/Account/Service (dont Account.external_id),
les clés persistées et le cache tenu par les événements/relectures du catalogue.
Elle n'est pas encore intégrée : voir
`docs/embarquement/03-12-2026/01-nect4r-directory-persistant-prepare.md`.
Directory::tenant_currency peut être absent ; MemoryDirectory exige un contexte
explicitement enregistré avant émission, sans EUR/USD ni prix de fournisseur
utilisé comme défaut. KeyRecord.account est une chaîne, pas une preuve
d'existence ou d'appartenance de compte.

Key.currency est requis par le draft d'API, et Current demande spend/tokens/reserved.
Les vrais compteurs sont une dépendance séparée du lot5. Ni une devise ni des
zéros ne doivent être fabriqués pour déclarer3d complet. Les clés portant un
plafond refusent503 key_limits_unavailable avant fournisseur en attendant les
réservations ; ne pas retirer ce refus avant qualification de leur remplacement.

## Suite autorisée à préparer et critères de fin

Composer les backends déclarés de rag3weaver : cœur séparé, base par tenant,
connexions respectant le buffer_pool du manifeste, cache mémoire sur le chemin
chaud, et lectures/événements pour le tenir. Reprendre le plan nect4r et les
mesures déjà conservées ; la primitive mémoire PK chez hotfixs est un chantier
moteur distinct, pas un prétexte pour figer87Mio comme coût normal par tenant.

Témoins rouges avant fix : restaurer le Directory après réouverture de bases
privées (empreintes, révocations, expiration finale/grâce, modèles, réseaux,
trace, Money6/devise), aucun secret clair conservé ; compte/service étranger
404 sans ouverture de sa base ; mutations transactionnelles et échec d'écriture
sans admission fantôme. Prouver que resolve/key ne lisent pas une DB dans le
chemin chaud. Choix de plafond de bases ouvertes à mesurer, pas extrapolé sans borne.

Le raccord3d doit refuser le contexte absent, ou déclarer son indisponibilité dans
le contrat HTTP sans faux champ observé. La devise est une donnée explicite du
tenant, pas un arbitrage implicite depuis un exemple de documentation.
Le lot5 qualifie les compteurs/réservations avant toute activation de plafonds.
Aucun déploiement, clé réelle ou essai fournisseur payant sans autorisation séparée.

## Préparation qualifiée, intégration encore requise

PR privée41, tête57e52fc835d455eb45f179cf2f6f2938f0f1077e ; code qualifié
0e27dd573e22b02d7644ca0328319384a89bf414 :124natifs/117sans feature,0ignoré.
Rouges et77preuves conservés, manifeste SHA256
5b4b753330d716ec92eccd8595046974cd5950fd23616e8e086cf05641217c8d.
Raccord aux ports3d main0f1747e, même instance Directory/KeyAssociations.

Prérequis loader lexical e9a7e5b2b6 :4natifs+features9/9 verts, lot pousseur
emb-lexical-backend-02-12 (parent de mesure atterri PR1189/d076b4f280).
SDK CI G préparé/déplacé/isolé vert, ticket
`docs/optimiseur/tickets/2026-12-02-sdk-moteur-ci-nect4r.md` sur sa branche
sdk-ci-nect4r-20261202. Publication/accès/activation restent à Lucie ; qualification
native sur le runner ensuite. Garder PR41 brouillon et ce ticket ouvert jusque-là.
Les mesures cache/capacité et le raccord opérateur du plan restent à faire ;
512Mio de fixture ne les remplacent pas. KeyUsage/réservations restent lot5.

## Adaptateur au port Services qualifié le3décembre

Préparation distincte PR46, tête3e1845f00e75e92df12340ce0e9421ea837b04fb ;
codeaa29924 :137natifs/122sans feature verts,0ignoré. Le port ServiceDirectory
d'Arbre et la console principale sont conservés ; budget/limits/date réellement
persistés, contrôle dans la transaction, ancien modèle incomplet refusé avec
migration. Codec commun pour la pleine plageu64 Key/Service, sans changement HTTP.

Voir le rapport03-12-2026/02-adaptateur-services-persistant.md et le ticket
2026-12-03-le-backend-persistant-doit-respecter-le-port-services.md.
La branche PR41 reste intacte ; choisir le couple final avant intégration.
Dépendances SDK/CI native réservées à Lucie inchangées, lot5 toujours distinct.

## Historique lexical conservé de la branche e9a7e5b2b6 (2 décembre)

Le pin364a49362e et origin/master au début de la reprise exigent encore
models.embed/embeddings même sans signal vectoriel. C'est le ticket existant
2026-12-02-un-backend-qui-n-embarque-rien-doit-declarer-un-service-d-embarquement.md,
porté alors par emb-nect4r-mesure-bases12e2 (depuis atterri PR1189/d076b4f280). Pas de modèle inventé
ni d'adresse factice pour le contourner. Un témoin pur du vrai loader et un
témoin natif privé de réouverture sont publiés avant correction dans
backend_optional_embedding_tests.rs. La capacité dense absente doit rejoindre
Catalog::without_embedding_model, déjà existant, sans source/signature/dette
dense inventée ; les déclarations explicites et signaux denses restent contrôlés.
Cette correction commune précède le pin du backend nect4r.

Le témoin natif du loader lexical, source342b2a11eb/SDK2589, ouvre le
catalogue sans modèle puis refuse sa première insertion sous buffer_pool16Mio
(tampon plein, réouverture requise). Ce rouge est conservé dans
emb-lexical-backend-20261202-native ; il ne qualifie pas la réouverture. Le
témoin suivant prend128Mio, borne d'essai et non politique par tenant. Le coût
PK déjà suivi et la file d'éviction restent des dépendances moteur distinctes.

## Reprise du lot lexical après verdict officiel du3décembre05:29:08

Lot emb-lexical-backend-02-12/e9a7e5b2b6 rendu rouge pour conflit de repose sur
b5352c2e50 dans ce ticket ; absent de queue/landed à la reprise. Le rouge n'est
pas un échec du témoin : aucune qualification composée n'est acquise par lui.
Nouvelle branche cx-emb-lexical-backend-20261203-r2 depuis b5352c2e50 ; correctif
repris en3fichiers sans conflit de code. Le corps récent de master est conservé
intégralement, avec les préparations PR41/46, les preuves et les limites SDK/lot5 ;
les informations lexicales de l'ancienne branche sont ajoutées ci-dessus.
Requalification sur tête publiée avant redépôt, sans changer SDK ni PR privées.
