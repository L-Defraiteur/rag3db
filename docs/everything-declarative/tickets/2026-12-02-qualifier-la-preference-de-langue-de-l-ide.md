# Qualifier la préférence de langue gardée par l'hôte

- **État** : en cours, reprise le 2 décembre 2026 après le départ donné par Lucie.
- **Famille** : produit
- **Gravité** : planification ; débloque la langue anglaise par défaut et le choix français conservé.
- **Atteignable en service** : oui, par GET/POST /ide/preferences après intégration du lot.
- **Touche rag3weaver** : oui, daemon_host/preferences.rs et route IDE.
- **Pour** : everything declarative ; nect4r-main dépend de cette route pour i18n.
- **Signalé par** : rapport ED du 2 décembre, section Reprendre ; départ Lucie du 2 décembre.

Source ed-ide-preferences2619363d0224c20d4bea15db5cc83f9f22f0d5f9.
Rouge f38984bf28aa8c679ba41a9db1934c48c4b4d20b observé dans
journaux-ed/types-langue1-rouge1.out : le choix fr relu rend None.
La passe suivante a été arrêtée à la pause (SIGTERM15, pas OOM) ; aucun
verdict vert ou échec produit n'en est déduit.

Reprise ciblée sur luciepc dans ed/02-12-2026-ide-preferences, propre et exact,
target propriétaire existant target-ed-langue1-nav-1826 (2.55Go au départ,
marqueur exact, aucun processus attribué avant reprise). Pas de création
d'un target par essai, ni utilisation du target du pousseur. Sous poste cpu32G,
timeoutglobal3000, témoinlib900 puis attestationfeatures2400 bornés par l'outer.
Logs neufs journaux-ed/reprise-langue-20261202-1, états privés frères,
libfc64 épinglée. Aucun service partagé/provider/hôte de démo modifié.

Fin attendue : témoin1/0/0 et CHECK_FEATURES VERT8/8 sur la tête exacte ;
dépôt au pousseur en suite lib, PR fusionnée/ancêtre de master, puis informer
nect4r-main. Au premier rouge, diagnostic avant toute nouvelle exécution.

## Diagnostic et réparation de recette — reprise 2

Première reprise : temoin.rc=2 AVANT compilation/test. Cause : le script
isolait XDG_CACHE_HOME mais ne fixait pas RAG3DB_LIBS_DIR ; lib_du_magasin.sh
cherchait donc la lib sous journaux-ed/reprise-langue-20261202-1/cache/rag3db-libs.
Ce rouge est conservé ; ce n'est pas le rouge causal du produit ni un verdict
sur son correctif. Erreur de recette ED identifiée avant rejeu.

Recette réparée, seule différence sémantique : RAG3DB_LIBS_DIR pointe explicitement
vers /home/lucied/.cache/rag3db-libs. Identifiant fc64 complet inchangé, BUILD_ID
et MANIFESTE concordants, quatre empreintes MD5 attendues vérifiées (lib/header/
include build_id/vector), SHA256 mesurés dans pins.json avant la première
invocation. Aucune publication/copie/reconstruction du magasin, aucun changement
du lien courant. Export SDK unique par entrée cargo_magasin/check_features,
LD non préenrichi par le parent ; XDG et états de test restent privés.

Journaux NEUFS reprise-langue-20261202-2, même source2619363d02, même target
propriétaire target-ed-langue1-nav-1826, posteCPU32G et bornes identiques.
Pas de suite navigateur entière ni lib entière, seulement témoin puis F8.
Qualification en cours ; aucun PASS/dépôt/déblocage i18n anticipé.

## Rouge de qualification diagnostiqué avant correction

Recette2 : témoin fonctionnel VERT1/0/0 (0.22s), puis F8 arrête sur
rag3db-native,daemon. Le check_features ancien masque ses sorties Cargo par
défaut ; reproduction ciblée du SEUL jeu refusé dans reprise-langue-20261202-3-red
sur la source2619363d02 inchangée : rc101/E0433, preferences_tests.rs:6 ne trouve
pas daemon_host::atelier_fichiers, gardé par feature code. Ce rouge réel est
conservé AVANT correction. Le correctif prévu borne le module de fixture aux
features code+rag3db-native ; aucune route ni règle produit modifiée, aucun
skip du témoin attendu sous son vrai jeu. La prochaine attestation conservera
CHECK_FEATURES_LOGS par jeu, pas seulement son résumé. Nouveau nom de branche
ed-ide-preferences-2, sans réécriture de la branche publiée.

## Correctif et qualification acquis

Branche neuve ed-ide-preferences-2, tête publiée
258df3f81df44ddab35d30bcb7b9a33e6a55a7d9 : seul ajout à2619363d02,
`cfg(all(test, feature="code", feature="rag3db-native"))` sur le module
preferences_tests. Aucun corps de route/persistance modifié. Rouge E0433 vu
avant ce correctif, puis même jeu rag3db-native,daemon VERT dans F8.

Reprise4 : témoin1/0/0 (0.11s), attestation CHECK_FEATURES VERT8/8, rc0,
HEADexact/arbrepropre. Journaux par jeu conservés sous
journaux-ed/reprise-langue-20261202-4-green/features. SHAattestation
3e12a2c2f5df1736512e3d7844fc56dcc57c8e289a502eef8ad026ad44d4b162 ;
SHAtemoin715df32c2e9319a2e377bfe367b7c5ad0ec57ff82653d40b60109807f317935e.
Receipt qualification.json fbc4f98b50627270a2780fcca41856354244c7f0db62623b5850f9bd28e80f57.
Quatre empreintes SHA lib/header/vector finales identiques aux pins initiaux,
aucun processus attribué au WT/target après fin. Target conservé6.52Go.

Un premier contrôle de lecture final comptait aussi le VERT des tickets parmi
les jeux ; refus d'assertion de ce contrôle, sans nouvelle invocation produit.
Lecture corrigée : chaque nom des huit jeux attendu une fois + verdict final ;
aucun journal ou ancien verdict réécrit, aucun test rejoué pour ce compteur.

Demande de dépôt rust ed-ide-preferences-2, témoin en suite lib, attestation
exacte passée au pousseur. La fin du dépôt et l'atterrissage seront relevés
séparément ; aucune présence sur master ou pose hôte de démo anticipée.

Dépôt ACCEPTÉ par le pousseur à21:58:00 : ed-ide-preferences-2,
tête258df3f81df44ddab35d30bcb7b9a33e6a55a7d9, témoin lib, attestation
exacte de reprise4. Ligne queue relue. nect4r-main reçoit le déblocage source
qualifiée/dépôt accepté, distinct d'une fusion master ou d'une pose hôte.
Ticket toujours ouvert jusqu'à PR fusionnée et contrôle d'ancêtre.
