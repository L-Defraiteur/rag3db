# Reprise du lecteur Design avec Usage — 3 décembre 2026

## Résultat et borne de dépôt

Source qualifiée exacte : **139390cd8254be77bba8ebd79bca30004f36a9ca**,
branche `cx-ed-design-reader-union-r3`. Master frais initial et final :
`b5352c2e50ea7752ed1f968028500274dc45b043`. Union de la source lecteur
`bac97d84d5fc128977aeaae600e9b0524fad687d` et de la source Usage figée
`55e25c72cd7be6c82fe270a014617c92be7cf5c9`, coordonnée avec nect4r-main.
Aucun dépôt effectué : Usage a été rendu officiellement à 09:00:44 sur
l'ancre, et son propriétaire confirme l'attente d'une disposition compatible.
L'union ne doit pas déposer indirectement ce lot rendu. L1 reste en attente
d'un pin Usage intégré ; aucun L1 porté ici.

Le [ticket lecteur existant](../../orchestration/tickets/2026-12-02-lire-les-maquettes-dc.md)
reste ouvert. Le rendu bac97 pour conflit de repose, l'ancien rouge MCP,
les verts auteur historiques et les nouveaux résultats sont conservés séparément.

## Composition et provenance

- Route Design et route Usage composées dans `ide.rs` et `host.ts`.
- Onglets et vues réunis dans `main.tsx`, sans remplacer les apports flux/langue.
- Vue Usage, usage-core, test Usage, catalogues en/fr et relais `nect4r_links.rs`
  byte-identiques à Usage55e25 ; worker du flux identique à master b535.
- Lecteur Design, test navigateur lecteur et tous les fichiers `tools/design`
  byte-identiques à bac97. Le correctif de fermeture du vrai paquet esbuild reste intact.
- Les 23 chemins du lot de maquettes de référence 07599a6ef9 sont identiques
  en OID dans l'union. Aucune édition du lot documentaire réservé à Lucie.
- Bundle app.js/app.css/bundle.json régénéré sur luciepc depuis les sources réunies,
  puis contrôle --check vert. Worker et politique du lecteur inchangés.

Premier assemblage 375cdca609 refusé par esbuild : le script de résolution
tronquait les fins de fichiers après marqueur de conflit. Rouge build.log
conservé ; correction a47024e929 reconstruite par fusion à trois entrées et
résolution bornée ligne par ligne. Rebuild/check verts dans build-a470.log.
Les sources défectueuses intermédiaires ne sont pas la tête qualifiée.

## Qualification exacte

| Chemin joué | Résultat |
|---|---|
| `python3 -B tools/design/test_reader.py` | 5 verts, aucun ignoré |
| `python3 -B tools/design/test_create_design.py` | 4 verts, vrai backend MCP et vrai compilateur |
| `node --test .../design-reader.test.mjs` sans sonde | 1 vert, aucun ignoré, headless-shell installé |
| `the_ide_enters_by_the_token_and_its_cookie_opens_its_routes` | 1/0/0, vraie route HTTP dont /ide/design |
| `daemon_host::nect4r_usage_tests::` avec navigateur requis | 3/0/0 |
| `check_features.sh` | TÊTE 139390cd82, ARBRE propre, 9/9 |

Le vrai parcours MCP liste les outils, enregistre le draft, publie deux
planches via le compilateur réel, refuse la seconde publication et relit le
reçu et le rendu avec le vrai CLI. Ni skip ni doublure du backend/compilateur.
Le test UI importe le HTML, exerce ses boutons imbriqués sous origines opaques,
refuse les faux exports et vérifie les octets du téléchargement.
Les trois Usage utilisent leur relais synthétique local prévu par leur fixture,
pas le service nect4r réel ni une clé privée.

Un premier appel Usage sans feature navigateur a donné 0/0/3 : **non qualifiant**.
Il est conservé dans native/usage-http.log, séparément des trois vrais succès
ultérieurs avec `rag3db-native,code,daemon,token-count,navigateur` et
`RAG3WEAVER_EXIGER_NAVIGATEUR=1`.

Aucune suite additionnelle imposée par required_suites.sh pour ce diff.
Pas de lib entière/NAV auteur ni de rejeu manuel du train. SDK du magasin
2589c50f6bcdb556a13d8eb9eb88e19e19235098 épinglé, jamais rebâti/remplacé ;
backend installé SHA3c29b5d7b89521b17b9f7a509b6f6fb28f5694a473853de93dbba887ebd8dc01,
Node et fermeture esbuild contrôlés avant/après. Pas d'attestation maps runtime
supplémentaire revendiquée par ces seuls pins.

## Rouges de navigateur conservés

Premier essai sans CHROME_BIN : arrêt avant navigateur, paquet Playwright
attendu absent. Correction de recette : navigateur installé explicitement.
Chromium complet 157 échoue ensuite sur le bouton de la frame ; relevés
console/DOM conservés. Contrôles minimaux srcdoc et imbriqués verts avec les
deux navigateurs ; vrai témoin vert avec headless-shell 1217, également
préféré par le harnais natif. Aucun assouplissement d'assertion, de délai ou
de sandbox. Le vert canonique n'est pas une résolution du refus Chromium
complet : [ticket distinct ouvert](../tickets/2026-12-03-le-temoin-du-lecteur-design-ne-parcourt-pas-les-frames-avec-chromium-complet-157.md).

## Paquet de preuves

PC : `~/.cache/rag3weaver-build/journaux-ed/design-reader-union-20261203-r3`.
Copie locale : `~/.cache/rag3weaver-build/design-reader-union-20261203-r3-local`.
113 fichiers du proof-manifest.json réhachés sur la copie locale, tailles/SHA
conformes ; SHA manifeste **1a6c2861f2cb0b87b5c8fd54c8bc88f2600151069007303a71ff581266bb3111**.
`qualification.json`, `protected.json`, `reference-protected.json`, logs bruts,
sondes externes, profils et verdicts de scopes sont conservés. Aucun jeton
ou environnement complet publié dans Git.

Qualifications sous poste CPU, 32GiB, swap0, j8, bus privés communs ; reprises
bornées par l'END initial, sans reset 2400. Scellement à environ 776,184s
depuis le départ dérivé END−2400 (champ explicitement dérivé, pas un timestamp
poste nouvellement observé). Les scopes rouges restent rouges ; tous les
scopes terminés ont restes[] et nettoye=true. Scope natif/features vert,
Usage navigateur vert et dernier navigateur lecteur vert. Scan indépendant
exe/cwd trouvé vide ; champs globaux illisibles ou disparus consignés, pas de
preuve d'absence FD/GPU. Target gardé 28877004800 octets, sous32GiB.

## Reprendre

- Source locale : `/home/lucied/git_workspaces/rag3db-cx-ed-design-reader-union-r3`,
  branche `cx-ed-design-reader-union-r3`, HEAD139390cd82 propre et figée.
- Source PC : `~/git_workspaces/ed/03-12-2026-design-reader-union-r3`, même HEAD,
  sous-module codeparsers82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
- Target de session conservé : `~/.cache/rag3weaver-build/target-ed-design-reader-env`,
  repris par garde réelle depuis l'ancien WT lecteur propre, provenance courante union.
- Preuves/docs : branche distincte `cx-ed-design-reader-union-proofs-r3`, WT local
  `/home/lucied/git_workspaces/rag3db-cx-ed-design-reader-union-proofs-r3`.
  Ce HEAD documentaire n'est pas la tête qualifiée et n'est pas à déposer comme Rust.
- Avant dépôt : vérifier queue/log/returned/landed et disposition Usage avec son
  propriétaire. Attendre pin compatible ou parent explicitement valide ; aucun
  doublon ni dépôt indirect du lot rendu. Si la source change, nouvelle branche
  et qualification de la nouvelle tête ; ne pas transférer ces verts.
- Ne pas clore le lecteur avant landed et ascendance vérifiées. Ne pas reprendre
  L1 avant son pin Usage intégré. Aucun service/déploiement/secret touché.
