# Passation codeparsers du4décembre2026 — reprise Claude le5 au matin

## Pause et périmètre

Pause demandée par Lucie pour aujourd'hui : plus de produit, build, essai,
modèle payant ou relance. Cette sauvegarde documentaire est la dernière action.
Tout travail se déroule exclusivement sur luciepc ; aucun transfert de preuve
vers tablette, aucune suppression de worktree, fichier personnel ou target.
Reprise le5 seulement selon les consignes de Lucie/orchestration et les propriétaires.
Aucun dépôt en file, fusion, déploiement ou commit dans l'arbre principal.

## Réalisé depuis la précédente reprise

Recherche fichiers et sorties d'outils terminée : sourceacf153ab11 intégrée
par PR1238 dans d81e1f10aa6226a7dc5efdf0be03823046301a62. Le parent hybride
reste ouvert pour les mesures/échantillons du Banc, pas une nouvelle passe CP.
État consigné sur718d5c5a552419b99cfc47635934377f1b5a325b.

Nouveau mandat sur le ticket pièces existant :
[juge de concession / suite formats](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
contrat ED dca5a00a0d. Ne pas créer de ticket doublon. ED possède le conseil,
le choix d'action selon catalogue effectivement offert et l'arrivée des pièces.
TTY possède la bibliothèque de reconnaissance/lecture ; CP possède FileSource,
WorkingTree et le raccord commun du nœud ReadFileNode/read_file_with.

1. Premier témoin du vrai ReadFileNode publié avant correction, e48c4c62e6 :
   texte ordinaire et hors source verts, XLSX accepté à tort en texte, rouge2/1/0.
   [Rapport initial](01-read-file-pieces-frontiere-octets.md), branche conservée intacte.
2. Inventaire de FileSource : aucune API commune d'octets trouvée. Contrat coordonné
   avec TTY, preuve et décisions dans [contrat/raccord](02-contrat-source-octets.md).
3. Nouvelle capacité ByteRead = Unavailable/Missing/Stream, défautUnavailable pour
   les sources texte seules. Première implémentation WorkingTree uniquement.
   Aucun ajout d'accès local derrière Snapshot, GitCommitSource, ComponentFiles,
   Observed ou source distante. Gardes chemins/racine/secrets avant ouverture.
4. Composition minimale des modules archive/xml/format_probe exacts du pin TTY
   22cc3a47958074c4258ba7af92e75b767cda5d1f, trois liens ajoutés au Cargo.lock.
   Pas de lecteur structuré, worker, outil agent ou moteur parallèle ajouté.
5. Nouveau témoin flux unique rouge sur0a4d964344 : compteur APItexte=1 attendu0.
   Arrêt/diagnostic avant correction. Le même flux sert maintenant à la sonde
   puis au texte UTF8 strict, plafonné8MiB ; budgets sonde distincts256KiB,
   128opérations,256entrées,64KiBXML. Incomplete/Limit/IO : refus technique.
   Le XLSX reconnu est refusé comme texte, sans conseil codé CP. Raw inchangé.
6. Contrôles de version FD/occurrence : Changed sur mutation détectée ; pas de
   promesse d'immuabilité atomique du filesystem ni de verrou durant le retour.

## Tests réellement exécutés et limites

Source qualifiée **49917e7f41bc3957250da1e2ea10fb5a2042148c**, Cargo --locked,
poste cpu, timeout20min,8jobs, target CP unique32Go, lib magasin2589c50f6b.

- 13PASS/0FAIL/0ignored,0.03s : trois cas initiaux, flux unique, Changed,
  texte-only, budgets, Missing, secret et symlink ; témoin sonde exact TTY joué
  dans le graphe verrouillé du consommateur. Reconnaissance métadonnées XLSX,
  pas qualification des cellules/feuilles ni des autres lecteurs de TTY.
- 31PASS/0FAIL/0ignored,12.73s sous filtre code_tools : raw texte exact/hash,
  édition sous empreinte, chemins/secrets et contrôles existants. Journaux de
  fermeture FTS des fixtures temporaires conservés, aucune garantie de persistance
  déduite des verts. Pas de fournisseur réel utilisé.
- Check minimal rag3db-native,code VERT ; **code implique documents** dans Cargo,
  ce check n'est donc pas une preuve sans documents.
- Vrai check sans code/documents : --no-default-features --features rag3db-native,
  VERT17.72s. Aucun jeu code-sans-documents inventé ni feature modifiée pour cela.
- Exécutions intermédiaires3 puis9verts conservées comme intermédiaires ; lock
  généré avant publication finale explicitement signalé. Pas d'attestation propre
  de pin final extrapolée à ces passages.
- Pas de F9 complet, passe globale, test navigateur, modèle réel ou déploiement.
  Aucun de ces résultats n'est revendiqué. Aucun dépôt au pousseur autorisé ici.

## WIP, dépendances et première action utile

Le raccord ciblé est qualifié, **non intégré et non déposé**. Dernière tête de
qualification documentaire avant cette passation :54b7a33ae513302d8d755df6b86212439baa2fb5.
La passation ne modifie aucun octet Rust qualifié. Vérifier git log et le SHA
HEAD distant de la branche pour identifier le commit portant cette passation.

Première action utile de Claude : lire le rapport02 et le contrat ED, recouper
avec C7/ED/TTY leurs nouveaux pins et l'offre effective avant tout diff partagé.
Ne pas relancer les mêmes tests par défaut. Si intégration demandée, composer
sur parent compatible et appliquer la procédure courante de qualification/dépôt ;
les résultats locaux ici ne valent pas une intégration. Ne déposer qu'avec mandat.

Le lecteur structuré reste un problème distinct : TTY a transmis le rouge agent
sur e6d4b603cc, list_files voit pieces/stock.xlsx,41outils proposés sans lecteur
structuré. Sonde et refus texte CP ne rendent pas ce lecteur offert à l'agent.
Repères et refus outside du lecteur n'ont donc pas été exercés dans ce scénario.
ED garde le conseil ; son format de retour et sa composition de catalogue restent
à coordonner, aucun vert CP transféré. Banc garde ses suites de qualité ouvertes.

## Chemins PC et branches publiées

- Raccord : /home/lucied/git_workspaces/codeparsers/04-12-2026-read-file-bytes,
  branche cx-codeparsers-read-file-bytes-04dec-r1, source49917e7f41,
  documentation54b7a33ae5 avant passation ; HEAD distant vérifié après sauvegarde.
- Premier rouge : /home/lucied/git_workspaces/codeparsers/04-12-2026-read-file-pieces,
  branche cx-codeparsers-read-file-pieces-04dec-r1,
  17a4d34c07191da877598b19a23690c1ad9a8713 (témoin rouge e48c4c62e6).
- Suivi recherche : /home/lucied/git_workspaces/codeparsers/03-12-2026-search2-landed-pc,
  branche cx-codeparsers-search2-landed-pc-03dec,
  718d5c5a552419b99cfc47635934377f1b5a325b.
- Diagnostic navigateur distinct :
  /home/lucied/git_workspaces/codeparsers/03-12-2026-browser-diagnostic-pc,
  branche cx-codeparsers-browser-diagnostic-pc-03dec,137268542269f88367f17eaa428c5f6b357503fd.
- Target réservé CP : /home/lucied/.cache/rag3weaver-build/target-codeparsers-search-in-files,
  lié au raccord04-12 ; ne pas effacer ni réaffecter sans contrôle propriétaire.

## Preuves locales à conserver, restes et verrous

Sous /home/lucied/.cache/codeparsers-notes/ :
- read-file-pieces-20261204/ : rouge initial, erreurs de montage distinctes,
  fixture.sha256 et manifeste8pièces06e9f34d26802c4fca76c91ad05e255499c71c6ec3755187a435c7ccba5b3aa3.
- read-file-bytes-20261204/ :16pièces, manifeste
  5615e829ae324ca29f5f6ce519f34fe263b373dfd1608e935796126661a976d6,
  rouge flux unique, contrats, régressions, checks, composition exacte et journaux.
- output-search-browser-20261203-120945/ : refus démo distinct, cause non établie.
- output-search-lib-timeout-20261203-103530/ : timeout historique lib124 et relevé
  Embar, conservés ; la correction fixture intégrée ne réécrit pas leur attribution.
- output-search-composed-20261203/ : qualification du lot recherche intégré.

Vérification de pause : tous les worktrees CP listés sur PC sont propres avant
cette passation ; aucune commande cargo/rustc/témoin liée aux travaux04-12 encore
active lors du contrôle. Aucun verrou poste maintenu par CP, aucun équipier lancé
par cette session. C7/TTY/ED ont reçu les pins et les limites du raccord.
Aucun changement publiable laissé local, aucun reste non publiable connu ; les
preuves et targets restent privés sur PC et ne sont pas ajoutés à Git. Aucune
copie unique tablette connue des lots récents ; pas d'inventaire historique exhaustif
ni d'accès à la tablette pendant cette sauvegarde. Aucun fichier personnel supprimé.
