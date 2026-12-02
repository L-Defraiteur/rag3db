# Services HTTP — reprise arbre principal du 3 décembre

Lucie attribue le volet HTTP du ticket nect4r
`docs/tickets/2026-12-02-service-http-management-missing.md`. Ce ticket reste
OUVERT jusqu'aux preuves console et CI, en plus des routes. Base nect4r main
1d402b6bd3e8a3894cd723d690e146c8f495cdfc, après console Keys/Service-access.

## Contrat et coordination

Quatre routes : GET/POST /v1/services, GET/PATCH /v1/services/{service_id}.
Auth Admin ou session partagée avec Keys ; Origin sur écritures cookie ; tenant
issu exclusivement de l'authentification. Pagination liée au tenant, PATCH
absent/null/valeur y compris tokens/min, Money6 exact et devise du tenant.
Aucun provider, service de Lucie ou vraie clé. Pas de déploiement.

ServiceDirectory (list/get/create-only/update-only Result) et ServiceUsage
(observations et projection explicite de création) injectés séparément,
indisponibles par défaut. Absence établie404 distincte de l'erreur stockage503.
Contexte et compteurs absents ou incohérents refusés avant mutation ; aucune
devise, date de création ni observation n'est inventée. L'adaptateur doit
retourner le record réellement commité ; un échec ne prouve pas un rollback.

Embar a communiqué le contrat minimal PR41/57e52fc : ServiceRecord id/name,
put_service UPSERT et lecture Option, sans liste ni distinction d'indisponibilité.
Cela ne couvre pas budgets/limits/created_at requis par OpenAPI. Le nouveau port
service_context.rs publié2737d0d lui a été transmis ; son adaptation reste chez
Embar, sur son cache/transactions. Aucun fichier de son lot ni SDK modifié.
Les observations/admission du lot5 restent séparées. La console a reçu le
contrat de préparation ; pin final après qualification CI.

## Témoins

2737d0d : cinq vrais HTTP compilés puis rouges404,0PASS/5FAIL/0ignored,rc101.
Les deux refus de compilation intermédiaires sont conservés distincts : import
avant commentaire de module, puis String au lieu de &str dans Money::new.
56afee5 : cinq mêmes juges verts ;120 Rust sans features,121 avec console,
122 frontend,0FAIL/0ignored,build/check-dist verts.

Parcours : Admin/session et origine, Service bearer sans repli cookie ; même ID
sur deux tenants et données propres, PATCH étranger refusé sans mutation ;
pagination et curseur inter-tenant ; dates et budgets exacts, PATCH trois états ;
refus contexte/stockage/usage/observation devise étrangère sans write ; erreur
de stockage jamais transformée en absence404. Fixtures uniquement dans tests.

Source code56afee5, tête29cc7981311dedda20fe5173345882cdb0a11f29 de la
[PR43](https://github.com/L-Defraiteur/nect4r/pull/43).
Manifeste nect4r docs/service-http-proof-manifest.json SHA
fe93f691b7f109c37cd0ebfb21819a8c21beb670fcac9a198297e248e9ba60fd.
20fichierssource/log/rc sur luciepc cache/arbre-service-http-03dec ; copie locale
cache/arbre-service-http-03dec-local-r1,20réempreintes taille/SHA,0écart.

## Reprendre

WT luciepc ~/git_workspaces/arbre/03-12-2026-service-http, branche
arbre/2026-12-03-service-http, target dédié session
~/.cache/rag3weaver-build/target-arbre/02-12-2026-nect4r-lot0. Poste cpu,timeout,
jobs8. Pas de nettoyage des lots voisins ni de ressources réelles.

PR43 fusionnée en **8040ce5c1f6e41c96becfe3a48698c0a5783ce97**, après deux
jobs SUCCESS du run46994836473 (test4m01,console2m00), sur tête29cc798.
Dernier fetch : main inchangé avant fusion, arbre fusionné identique à la tête
qualifiée ; état propre et absence de rebase vérifiés après fetch final.
Fusion Git sur branche distincte, auteur et committer personnels Gmail vérifiés,
sans force. Le refus API d'adresse personnelle déjà documenté n'a pas été rejoué.
WT d'intégration arbre/03-12-2026-service-http-integration,
branche arbre/2026-12-03-service-http-integration, tête8040ce5 égale origin/main.
Logs/reçus CI et fusion conservés en plus dans la racine PC des preuves.
Le contrat qualifié et le pin8040ce5 ont été transmis à nect4r-main pour
l'intégration console, et à Embar pour l'adaptation persistante. Le champ budget
nul n'expose aucune devise : un nouveau budget nécessite un contexte explicite,
pas une inférence UI. Aucune clôture du parent sur cette seule livraison HTTP.
Le ticket parent reste ouvert : ne pas clore sur les seuls cinq juges HTTP,
ni assimiler les fixtures à la persistance ou à l'admission réelle des budgets.

Ancien dépôt documentaire Keys-r2 relu queue/log/landed : PR1190 fusion
f6fb611e9b0ec31a5a650e4fa93e81a2d9966e4e, pas de redépôt. Le rouge d'en-tête
précédent reste historique ; les tickets nouveaux emploient le format canonique.


Ressources : target session26557527328octets au relevé, sous32Go ; aucun
processus de test restant dans ce lot, ni hôte persistant activé. Preuves/WTs
et branches conservés, sans toucher les lots voisins ou les ressources réelles.
