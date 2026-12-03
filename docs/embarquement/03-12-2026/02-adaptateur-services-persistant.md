# Adapter le Directory persistant au contrat HTTP Services

[PR privée46, brouillon](https://github.com/L-Defraiteur/nect4r/pull/46), tête
3e1845f00e75e92df12340ce0e9421ea837b04fb ; code qualifié
`aa29924bba5b9c06789d1ccae148ec36c3a571e6`. Suite distincte de PR41/57e52fc,
préservée sur sa branche. Contrat Services PR43/main8040ce5, puis console PR44/
mainc8449cd fusionnée normalement41f2d31. Diff Rust/Cargo/backends/tests nul
entre source qualifiée et tête finale ; console identique à mainc8449cd.

## Résultat préparé

PersistentDirectory implémente le ServiceDirectory Result d'Arbre, sans modifier
service_context.rs (SHA891cdc341d47de6e547dc4b6f591168c1ba2f63a7d91200f2f39a2a15f50b058).
Le même cache et la même instance alimentent Directory, KeyAssociations et
ServiceDirectory par AppState.with_persistent_directory. ServiceUsage reste un
port indépendant, indisponible par défaut ; le1313 du témoin HTTP est une fixture,
pas un compteur ou une admission du lot5.

ServiceRecord contient réellement tenant/id/name/budget Money6/limits/created_at.
Le schéma les exige ; la date passée à create est persistée et conservée lors de
PATCH/réouverture. create alloue une identité neuve et vérifie l'absence dans la
transaction. update refuse le manquant/étranger depuis le cache autoritatif sans
ouvrir de base, puis relit la présence et les valeurs dans la transaction avant
patch/ingestion/commit/relecture. Le retour est l'état committé, pas l'intention.
L'upsert minimal put_service de PR41 n'est pas détourné : il est retiré de cette
suite. La branche d'origine reste inchangée.

Les trois états de patch, y compris les champs imbriqués, sont conservés sans
fabriquer un objet limits absent. Les deux mises à jour concurrentes disjointes
conservent leurs effets. list/get lisent la mémoire et distinguent absence et
indisponibilité ; l'échec d'ouverture native avant commit conserve les données
admises sans publier une candidate. Incertitude de commit/publication : réouverture.

## Représentation entière et migration

Le portu64 a exposé un défaut réel aussi dans les limites des clés :
`Storage("limits: tokens_per_minute: expected signed integer")` pouru64::MAX.
Le mapper natif actuel est signé. Un codec de stockage commun Key/Service emploie
un décimal canonique explicitement déclaré (texte natif), avec contrôle strict
et plageu64 à la lecture. Aucun float, changement du JSON HTTP integer ou nouvelle
primitive moteur. La pleine plage est relue intacte pour Service et Key.

Les schémas Key/Service changent explicitement : un ancien fichier déclaré est
refusé avant l'ouverture de sa base, sans réécriture pour obtenir un vert. Une
vraie base Service au schéma minimal ancien est construite au témoin, puis refusée
avec son fichier inchangé. Aucune date/politique ajoutée à d'anciennes données,
aucune migration réelle exécutée. Migration explicite requise avant une reprise
sur des données anciennes.

## Preuves

Sources publiées avant exécution sous poste CPU luciepc, plafond32G et timeout,
SDK2589 imposé par lib-des-passes :

- 8c2681f :6témoins nouveaux rouges ;
- c60ce89 :8témoins rouges, dont la limite Key non signée ;
- aa29924 :8témoins verts3.42s, puis137natifs/122sans feature,0échec/0ignoré.

Dont réouverture date/politiques, patch complet, update seul, étranger sans
ouverture, devise, concurrence, vrai refus natif sans publication, legacy incomplet
refusé, pleine plageu64 et POST HTTP201 sur la même instance persistante avec
Usage explicitement simulé. La suite existante garde rotation/révocation et les
deux étages de clés ; aucun fournisseur/service/clé réelle utilisé.

16preuves inventoriées dans le manifeste privé
`docs/persistent-service-adapter-proof-manifest.json`, SHA256
`ca7739977491c0152a5c5aecb1efeb44fc56b14b3ef4e6be7013461290828830`.
Bruts PC ~/.cache/rag3weaver-build/emb-service-adapter-20261203-*, manifeste
~/.cache/rag3weaver-build/emb-service-adapter-20261203-proof-manifest.json ; copie
portable tablette ~/.cache/embarquement-notes/service-adapter-20261203,
16tailles/SHA revérifiés. Les77preuves et rouges de PR41 restent séparés/préservés.

## Reprendre et dépendances

WT PC ~/git_workspaces/embarquement/03-12-2026-service-directory-adapter,
WT tablette ~/git_workspaces/emb-nect4r-service-adapter-20261203 ; branche
emb/2026-12-03-service-directory-adapter, tête3e1845f00e75e92df12340ce0e9421ea837b04fb.
Target PC unique target-embarquement-nect4r repris par la garde officielle après
fin du lot précédent. PR41 reste57e52fc ; la nouvelle préparation contient le
backend initial plus son adaptateur, pas une autorisation de fusionner les deux
indépendamment. Rapport privé docs/2026-12-03-persistent-service-adapter.md et
ticket docs/tickets/2026-12-03-adapt-persistent-services.md.

Vérifier queue/log/landed avant toute intégration du loader lexical e9a7e5b2b6.
Publication/accès SDK et activation CI native restent réservés à Lucie, puis
qualifier le vrai runner. La CI ordinaire ne joue pas native-store. Aucun workflow,
SDK installé, service ou déploiement n'est modifié. Les budgets persistés ne
qualifient pas leur admission ; compteurs/réservations restent lot5. Opérateur,
migrations et mesures de capacité du plan ne sont pas déclarés livrés ;512Mio est
une borne de fixture et non une capacité de production démontrée.
