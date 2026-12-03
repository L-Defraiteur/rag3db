# Normalisation : exécuteur natif sur copie, contrôles et limites

## Reprendre

PC exclusivement : `/home/lucied/git_workspaces/tty/21-11-2026-tty-card`, branche
`cx-tty-concession-capture-helper-03dec`. Source qualifiée :
`f18e19c86531065b1774e156911af3338db71bc7`. Aucun dépôt de lot ni lancement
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
