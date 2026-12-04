# Normalisation : exécuteur natif sur copie, contrôles et limites

## Reprendre

Suite courante du 4 décembre : [compatibilité du manifeste livré](../04-12-2026/01-compatibilite-du-rejeu-isole.md),
e43487cf4e, 7/0/0 natifs et copie exacte des relectures Banc rejouée. Les états,
refus et pins du 3 décembre ci-dessous sont historiques.


PC exclusivement : `/home/lucied/git_workspaces/tty/21-11-2026-tty-card`, branche
`cx-tty-concession-capture-helper-03dec`. Source qualifiée :
`e275ef81db1bfe25ae7de48d0b39ac9e95d33c69`, 5/0/0 natifs en 0,28s
(validation-awmyu2da). Le pin f18e19c865 plus bas qualifie les quatre contrôles
initiaux, conservés sans changement. Aucun dépôt de lot ni lancement
fournisseur. Banc conserve le juge métier et seul le lancement réel.

Module réutilisable :
`extension/rag3weaver/src/daemon_host/teammate_tests/concession_normalization.rs`.
API `inspect_declared_entry(manifest, Option<graph>)`, puis
`replay_rows(manifest, graph, binding, rows)` : données seulement, nom et liaison
choisis par la livraison, jamais texte Mermaid/règle/alias/taux depuis le juge.

Ticket : `docs/tty/tickets/2026-12-03-rejouer-la-normalisation-declaree-sur-copie.md`.
Ticket juge Banc existant :
`docs/banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md`,
contrôles Python 8a339bba7b ; leurs verts ne sont pas transférés au natif.

## Réalisé et qualifié

Quatre contrôles natifs, 4/0/0 en 0,15s, confinement
`validation-0u44kkl0` VERT. Aucun test ignoré, aucun modèle doublé ou réel appelé :
ce sont des déclarations synthétiques de contrôle exécutées par le moteur réel.

- ABSENT sans entrée de normalisation livrée : SHA exact des octets lus,
  inventaire filtre/fiche, stockage non ouvert. L'interface historique est un
  contrôle synthétique de son absence d'annonce, pas un snapshot DB inventé.
- Positif : déclaration et règle persistées dans des fichiers de contrôle,
  copie privée, base native neuve, appel réel `run_graph` par nom conservé.
  Trois références inédites HT/TTC/prix inconnu produisent 240, 333 et null.
  Les SHA du manifeste (qui porte la règle liée) et du graphe sont inchangés.
- Mémo : la déclaration renvoyant OLD/120 réussit sur son ancien stock ; le même
  attendu métier rejette sa réponse sur les trois références inédites.
- Refus avant ouverture : service modèle, capacité LlmNode, injection sur la
  liaison rule, référence externe et symlink. Aucune identité supprimée pour
  contourner un refus.

Admission initiale volontairement bornée : un outil direct, sans entités de
stockage, imports, hooks, réactions ou services modèles ; nœuds ValueNode/RhaiNode
uniquement. Le runtime exige une identité d'embarquement : le contrôle déclare
ses seules métadonnées model/dimensions ; `open(conn, None)` conserve l'embarqueur
explicitement absent, sans constructeur de service. Surcharges relocalise la
base, les fichiers et le dossier de tâche sous la copie, sans modifier les
fichiers de déclaration. Aucun snapshot DB nécessaire pour ces règles pures.
Un bundle réel hors de cette capacité doit recevoir un refus explicite.

Le reçu contient les octets lus du manifeste et du graphe, leurs SHA, la copie,
le SHA des données inédites, les arguments données seuls, le vrai runID et la
réponse native avec `models.calls=0`. `origin=native_executor_control` : aucun
faux appel agent declare/read_declaration ni identifiant produit n'est fabriqué.
Le compteur est celui du graphe natif ; aucun compteur Ledger global n'est
prétendu. Les copies temporaires de test ne sont pas des backends agent livrés.

## Bruts et rouges conservés sur PC

Dossier : `/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession`.

- f7ab928344 : ABSENT 0/1/0, exécuteur absent ; validation-j7e9mcnq.
- 94fa87fa70 : ABSENT vert, rejeux 0/2/0, stub attendu ; validation-jv4_zrwr.
- ec11dd92dd : 2/2/0, identité d'embarquement requise avant ouverture ;
  validation-9l7vskdz. Diagnostic conservé, aucun correctif runtime.
- c51213ec79 : 4/0/0, métadonnées inertes explicites ; validation-zzieqdu5.
- f18e19c865 : 4/0/0, reçus exportables et dossier de tâche confiné ;
  validation-0u44kkl0. Journal `normalization-replay-final.log`, SHA256
  `3e4979055481274261afe0ce44d00293e7989abf8404dabb31f6d45483c9d97b`.

Reçus extraits du log, sans reconstruire une réponse :
`normalization-{absent,positive,memo}.receipt.json`.
Index de sept fichiers : `normalization-final-proof-sha256.txt` ; SHA des contenus
lus rapprochés avant export. Les bruts/source/remote/rc de chaque étape sont
conservés sous leur préfixe propre. Toutes ces preuves sont uniquement sur PC.

## Ce qui reste à faire

Aucun backend réel ni bundle DB final n'est disponible ici. Banc fournira le
bundle effectif figé, l'entrée et sa liaison de données observées, ainsi que les
vrais reçus d'écriture/lecture des agents. Il faudra alors distinguer attribution,
persistance et généralisation, et qualifier toute capacité supplémentaire requise.
Le TRANSFORM inline, ses alias et HT×1.2 historiques restent inchangés, hors réel.
L'enfant Ruche persistant reste un rouge indépendant ; aucun vert ici ne le clôt.

## Compatibilité du helper avec la liaison gardée

Archi livre f6d002128756e30eeab13d277e4453e6b6f4eda5, 59 natifs et F9 9/9
selon sa qualification, preuves documentaires 525b4d914adf1c600142515edb1a3e65e1babd56.
Aucun de ces tests n'est revendiqué comme exécuté par TTY. Vérification PC directe :
le blob `concession_two_agents.rs` est identique sur ce pin et notre branche :
`826a98995a520ae95b1fecc967980e0d8c26e689`. Helper produit inchangé depuis
3bdbd11ad615840fc83eaf35662581f2110fe83e ; aucun hook supplémentaire nécessaire.
Banc a reçu le constat et compose seul le runtime avant son prévol/lancement.
Aucune composition concurrente, ADC ou connexion fournisseur chez TTY.


## Complément qualifié : colonnes documentaires et mémo du stock réel

Le schéma initial `{ref,base,prix}` et OLD/120 restent des contrôles synthétiques ;
ils ne prouvaient ni le schéma documentaire ni le mémo des quatorze annonces.
Le nouveau contrôle lit le XLSX original par `read_workbook` et `sheet_value`
natifs, en-tête2 et exclusion TOTAL : quinze lignes, dont le doublon, quatorze
annonces. Trois clones conservent leurs colonnes et toutes leurs cellules sauf
Réf/Prix. Ils portent de nouvelles références, 12 345 HT, 23 456€ TTC et
sur demande : résultats attendus 14 814, 23 456 et prix absent/null.

Le contrôle persiste le TRANSFORM et les alias du plan historique, sans les
modifier, ainsi que la pièce modeles.json réellement lue. Un nœud Rhai de pure
représentation emballe les lignes dans `{sheets:[{name:"Stock VO",rows:...}]}` ;
il ne contient aucune normalisation métier. Seules les lignes entrent ensuite
par le paramètre rows des appels natifs nommés. Le runner et les quatre contrôles
initiaux sont identiques au pin f18e19c865 ; le fichier de référence historique
et les quatre pièces XLSX/JSON/CSV/oracle ont été comparés octet pour octet.

L'oracle de contrôle rapproche les quatorze références, prix/statuts et énergies
des annonces.csv plus la ligne sur demande du générateur. Il vérifie également
les six réponses/prix du filtre de l'ancien attendu-sur-demande.json. Le mémo
conserve ensuite les quatorze sorties complètes effectivement obtenues : son
rejeu sur le stock d'origine rend exactement ces sorties et satisfait ces mêmes
attendus ; sur les trois clones inédits, il renvoie encore l'ancien stock et
échoue. Ce n'est pas une nouvelle exécution complète du parcours catalogue IDE
ni un verdict d'auteur agent. Tous les artefacts sont synthétiques test-only.

Le seul ajout à concession_two_agents.rs est un accesseur de six lignes aux
constantes du plan historique, sans exécuter aucun appel ni fabriquer de reçu.
Les fabriques, le profil et les helpers de préparation sont inchangés. Le constat
antérieur de blob strictement identique avec Archi était exact sur le pin f18 ;
le nouvel accesseur change ce blob sans changer leur comportement/API.

### Qualification et preuves PC

- 061c96ea15 : 0/1/0, ancien contrôle laisse quinze sorties au lieu de quatorze ;
  validation-84z20jmb, normalization-documentary-before.log conservé.
- 082a93a2bb : 4/1/0, comparateur JSON entier/décimal (11300/11300.0) ;
  validation-wn7h0nkp, normalization-documentary-after.log conservé.
- d7c934485e : 4/1/0, liaison rule résiduelle du mémo refusée ;
  validation-spt4tmj8, normalization-documentary-numeric-comparison.log conservé.
- e275ef81db : 5/0/0, 0,28s, aucun ignoré, validation-awmyu2da VERT.
  Correction de comparaison numérique seulement, sans tolérance, parsing de
  texte ni conversion prix inconnu→zéro ; artefact mémo corrigé, runner inchangé.

Sous le même dossier de journaux PC : `normalization-documentary.receipt.json`
contient les quatre appels réels historiques/positif/mémo-original/mémo-inédit,
leurs runID, arguments données seuls, contenus lus et SHA avant/après, plus les
attendus et trois lignes inédites. Les quatre reçus sont également extraits en
`normalization-documentary-{historical,positive,memo_original,memo_heldout}.receipt.json`.
Chaque réponse native compte zéro appel modèle. Aucun faux ID declare/read ni
attribution agent ; les artefacts ne sont jamais fournis au parcours réel.

`normalization-documentary.provenance.json` consigne les SHA des quatre pièces
et le contrôle d'identité du runner/référence. Index de dix fichiers :
`normalization-documentary-proof-sha256.txt`, SHA256
`3f089d9dcf1bd5ae33e882b72c9799e9f966f958655b37029aca81da9b1135fc`.
Journal final `normalization-documentary-final.log`, SHA256
`ad6146bfcd5e4834f4787c2b83c45b8282a821dd0cd36d1a044f5257b7c309bc`.
Aucun provider, ADC, paid, dépôt de lot ni copie de preuve vers tablette.
