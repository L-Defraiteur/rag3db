# Terminer search_in_files hybride

- **État** : en cours, lot1 intégré ; lot2 en reprise r3 sur PR1236 intégrée, qualification composée en cours ; Banc ensuite
- **Famille** : produit
- **Gravité** : planification, recherche de passages dans les fichiers et sorties volumineuses
- **Atteignable en service** : oui, fichiers dans les catalogues code/snapshot/atelier et sorties conservées via output:/search
- **Touche rag3weaver** : oui, recherche hybride et nœuds de graphe
- **Pour** : codeparsers
- **Signalé par** : Lucie ; docs/codeparsers/02-12-2026/01-rapport-de-la-session.md, sections En cours et Reprendre

## Reprise

Le lot 1 est poussé sur codeparsers/search-in-files : témoins rouges sur
0f549edd2e, six témoins verts et suites graph_tool/node_factories annoncés sur
076e85e69abba2ab6ab21c51b545611362370429. Les journaux bruts restent à localiser.
Le rapport ne reliait pas cette action à un ticket ; ce ticket régularise la reprise.

Valider check_features sur la tête exacte à déposer à luciepc, sous poste cpu
et timeout, avec target propre à la session et lib épinglée. Diagnostiquer tout
rouge avant rejeu. La procédure actuelle confie la passe complète au pousseur ;
le lot ne touche aucun chemin exigeant une suite additionnelle dans
required_suites.txt. Préserver les lots déjà en file. Ne pas redéposer les
poignées avant atterrissage vérifié de witness-hosts-close-2.

## Suites et clôture

Déposer le lot 1 avec son attestation et son témoin nommé. Réaliser ensuite le
lot 2 (source output:, option search de ToolOutputLimit) avec rouge puis vert,
puis élargir la mesure de qualité avec banc. Mettre à jour README et preuves
visibles avant dépôt. Fermer quand les lots autorisés sont atterris et leurs
limites documentées ; un dépôt ne suffit pas.

## Relecture du candidat à la reprise

Blocage avant dépôt : `search_in_files::search` appelle `embed_sparse` de manière
synchrone pour la question puis par lots de 16. L'échéance n'est vérifiée qu'avant
le lot suivant ; un appel lent peut dépasser `deadline_ms`, sans rendre le BM25
pourtant calculé. Le témoin existant ne mesure pas ce dépassement. Préparer un
témoin avec appel creux contrôlé par une porte, constater le rouge sur SHA figé,
puis corriger à partir des mécanismes bornés existants (voir `embedder_check::within`
et `highlight_nodes`), en préservant la reprise du cache et en bornant aussi les
travaux laissés en vol. Un thread détaché nouveau à chaque appel ne suffit pas.

Autre risque à éprouver avant dépôt : la clé de modèle du cache global est une
adresse d'objet emprunté, sans propriété ni génération. Une adresse réutilisée
après destruction pourrait retrouver les vecteurs d'un autre modèle. Il reste
à écrire le témoin déterministe de changement d'identité ; la relecture seule
ne vaut pas reproduction. Vérifier également l'absence de doublons en vol.

La passe check_features démarrée sur `8a41523818` à luciepc reste attachée à CE
SHA ; son éventuel vert ne pourra attester une tête ultérieure. Aucun dépôt du
lot n'est fait tant que ces points et la documentation visible restent ouverts.

## Validation de reprise

`check_features` VERT 8/8 sur `8a41523818`, à luciepc, sous poste cpu,
timeout 50m, plafond32G et8jobs ; journal brut et huit sous-journaux dans
`~/.cache/rag3weaver-build/archives/codeparsers-search-in-files-resume-20261202/`.
Ce vert n'atteste aucune tête suivante.

Deux contre-exemples sont publiés sur `4542cd0be0`, aucun correctif :
`a_sparse_call_held_at_its_gate_does_not_hold_the_lexical_answer` et
`a_new_embedder_at_the_same_address_never_inherits_the_previous_models_vectors`.
La commande de test est soumise au poste à luciepc ; au relevé de20h35 elle
attend sa place (pid poste3836941), sans verdict. Lire counterexamples.log et
counterexamples.rc avant toute action ; absence de rc = passe non terminée.
Le témoin à porte libère et joint sa fixture avant d'asserter, même au rouge.

Vérifier aussi le raccordement des manifestes réels : la relecture ne trouve
search_in_files que dans son graphe, pas dans templates/backends. Les fixtures
ajoutent explicitement l'outil ; cela ne prouve pas sa disponibilité aux agents.

## Deux rouges observés et diagnostic avant correctif

Preuve luciepc counterexamples.rc=101 sur4542cd0be0db0f0da30e63d4355321d34dd104f8 :
2failed,0passed,0ignored. Assertions exactes : réponse lexicale attendue pendant
que l'appel creux reste retenu (Timeout), et nouveau modèle à même adresse ne
calcule aucun vecteur. Pas d'erreur de compilation, pas de rejeu.

Correction prévue : modèle possédé par Arc pendant le travail asynchrone,
identité de durée de vie attribuée par registre Weak et compteur, cache par cette
identité ; un seul appel en vol par modèle, plafond global explicite, attente
par échéance monotone puis rendu lexical. L'appel synchrone d'un fournisseur
non coopératif n'est pas tuable : il reste compté en vol jusqu'à son vrai retour,
sans nouvelle vague de threads au prochain appel. Les vecteurs finis après
l'échéance alimentent le cache et la reprise. L'API possédée requiert un portage
explicite du témoin d'identité ; conserver l'assertion de séparation des modèles.

## Correctif et exposition, qualification finale à faire

Source e681508c1a jouée à luciepc :8PASS (dont les deux invariants) et1FAIL précis
sur l'absence de search_in_files dans le manifeste livré ;0ignored,rc101.
Archive : archives/codeparsers-search-in-files-core-fix-20261202/{head.txt,test.log,test.rc}.
Le portage du témoin d'identité suit l'API possédée : Weak réserve l'identité,
Arc::get_mut refuse désormais de remplacer le modèle enregistré à la même adresse ;
le cache ne garde pas les poids vivants et un nouveau modèle calcule ses vecteurs.
La porte du témoin de délai et son assertion lexicale sont conservées.

Garde des trois catalogues publiée sur6b1bb66184 :3FAIL pour entrée absente,
puis3PASS après520c91a5e2. Manifeste code réellement copié/chargé, outils et
graphes inchangés, seuls les chemins de stockage isolés par le témoin Rust.
Nouveau témoin75486156bc : appels successifs joignent le même appel retenu,
puis reprennent ses vecteurs tardifs sans nouveau calcul au cache chaud.
Qualification finale ciblée+check_features sur tête exacte encore requise.

Lot2 bloqué par dépendance réelle : archi confirme dans son fil le2décembre
que witness-hosts-close-2 n'est ni déposé ni atterri, et traite un refus cfg et
un rouge distinct de carte d'accord navigateur. Ticket archi :
docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md,
branche cx-archi-witness-close-diagnostic-02dec-r1. Ne pas redéposer tool-output-handles-2
avant atterrissage vérifié. Réutiliser ensuite OutputKeep et son routage output:,
pas un second stockage/namespace. Puis lot2 sous worktree neuf, témoins rouges
sur les mêmes contrats de capacité avant correction de ToolOutputLimit.search.

## Reprise après refus de repose du3décembre à01:42:55

Lot1 cad9e51568aa4dedd1e01a37612cf234584e825e conservé sur sa branche héritée.
Refus sur master09219ff16b : backend_code.rs, dataflow/code_nodes.rs,
dataflow/mod.rs, dataflow/node_factories.rs, lib.rs. Reproduction3voies rc1,
stages et cinq fichiers en conflit conservés dans
~/.cache/codeparsers-notes/search-in-files-repose-20261203/.
Nouvelle branche cx-codeparsers-search-in-files-03dec-r2, worktree
codeparsers/03-12-2026-search-in-files-r2 depuis master. Lire les contrats
actuels du registre et des outils avant résolution ; conserver les nœuds de
master et ceux du lot, les deux invariants délai/cache et les catalogues réels.
Qualification ciblée puis features sur tête exacte avant redépôt normal.
Aucun ancien vert n'atteste cette reprise ; diagnostiquer tout nouveau rouge.
Le lot2 output:/ToolOutputLimit.search reste en attente réelle d'Archi.

Cause des cinq conflits : le lot glob-contract a ajouté GlobNode/Factory et
son module au même point que ChunkTextNode/SparseRankNode. Recomposition depuis
les fichiers master, insertion entière des deux nouveaux nœuds (pas juxtaposition
de morceaux entrelacés de méthodes). GlobNode reste intact ; export, READ_NODES,
register_builtins et module réunissent les trois capacités. Compte code21+2=23,
base84 et DOCUMENT_NODE_COUNT de master préservés. Les factory snapshot_safe,
ToolFormat, les droits read_files et les vrais manifestes restent cohérents.
Les trois catalogues réels passent leur garde Python3/3 après résolution.

## Qualification de la résolution c5ec83d4ae

À luciepc, sous poste CPU32G,8jobs, timeout35min, lib2589c50f6b épinglée :
76PASS/0FAIL/0ignored (1.58s hors compilation), filtres search_in_files,
graph_tool,node_factories,glob_listing. Les deux contre-exemples historiques
et l'appel creux unique/reprise tardive sont verts ; schémas/ports, comptage
et droits des fabriques sont éprouvés avec les contrats actuels.
En complément, le vrai parcours de vue glob lit aussi les fichiers non commités :
view_glob_tests1PASS/0FAIL/0ignored,9.52s, timeout10min, même tête et target.
La garde Python des trois manifestes livrés est3/3.

Archives PC : ~/.cache/codeparsers-notes/search-in-files-repose-20261203/
{targeted,view-glob}/{head.txt,test.log,test.rc}, refusal.log et états du conflit.
La recherche et ses témoins sont identiques au lot cad9e51568 ; la section
GlobNode/Factory est identique à master09219ff16b (contrôle preservation.txt).
Le target CP unique a été repris par la garde officielle après vérification
sans utilisateur de son verrou Cargo ; aucun autre target emprunté.

La tête suivant ce constat ne change que le ticket. Dernière étape avant
dépôt : check_features sur cette tête exacte et propre ; lire final-features/
avant toute reprise, ne pas rejouer un journal fini. Les anciens verts8/8
ne sont pas réutilisés ; le lot2 demeure bloqué par sa dépendance Archi.


## Lot1 intégré : preuve du3décembre2026

La ligne landed.tsv relue sur luciepc associe search-in-files-1,
source58b906facb6f2b8d796838c0067d85ab256dc018 et tête finale qualifiée
7264d3abc804105c52251d928c4c79bd6fe737ee.
[PR1217](https://github.com/L-Defraiteur/rag3db/pull/1217) est MERGED,
commit4a61159b1e9b1afaf7f621b7aecbc0003bb6068a. Ce commit et la tête finale
du train sont tous deux ancêtres de origin/master relu (merge-base vérifié).
Le redépôt avait été accepté à02:10:06 avec rang1 restauré ; check_features
VERT9/9 sur la source exacte58b906facb, en complément des76 témoins ciblés,
du parcours de vue glob et des trois catalogues détaillés ci-dessus.
Les journaux bruts restent dans search-in-files-repose-20261203/ à luciepc ;
landed.tsv et la réponse structurée PR1217 sont conservés dans son sous-dossier
lot1-landed/. L'étape annoncée comme restante avant dépôt est donc accomplie.

Le parent reste ouvert : lot2 sorties d'outils (output:/ToolOutputLimit.search)
puis échantillon/mesure de qualité du Banc. Le train FD vient seulement d'être
pris ; ce départ ne constitue pas un atterrissage ni un déblocage. Attendre le
signal Archi puis vérifier fusion/ascendance et les dépendances effectives
avant toute reprise du lot2 ; ne pas créer de stockage concurrent à OutputKeep.

## Départ du lot2 après intégration des poignées

Signal Lucie : tool-output-handles-2 source85adb322e3 intégré PR1225,
landed36ed0f29ccce2079d9eb98d6cb44509393a1c2b9. Ligne landed relue sur PC,
ascendance origin/master vérifiée. Nouvelle branche cx-codeparsers-output-search-03dec-r1,
worktree codeparsers/03-12-2026-output-search depuis ce master.
Les refus navigateur ancre/worker et leurs diagnostics restent distincts,
conservés dans le ticket2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md
sur cx-codeparsers-handles-browser-diagnostic-03dec ; aucun ancien vert réassigné.

Portée lot2 : search_in_files sur poignées output: du keep actif, même moteur
BM25+sparse sous échéance/cache ; option search sur les sorties des outils,
sans transmettre cette option à l'outil d'origine ni contourner ses droits.
Réutiliser OutputKeep et read_result ; refuser autre scope/expiration sans
recherche sur un chemin ambiant. Le résolveur ne reçoit aucune autorité sur
un autre keep. Le wrapper sert les sorties de l'agent ; les chemins de fichiers
restent aux graphes déclarés et à leurs politiques.
Témoins rouges sur SHA publié avant correctif : récupération d'un passage
absent de la coupe, exposition/consommation de search, expiration ; puis
parcours réel de l'équipier utilisant le catalogue livré et read_result.
Qualification PC sous poste32G/timeout, target CP unique et features exact-head.
Le parent reste ouvert pour le Banc ; pas de clôture sur un simple dépôt.


Rouges lot2 : aedfa64ebb donne3FAIL/0PASS/0ignored,rc101 : passage masqué
introuvable, option non exposée, expiration non vérifiée à la lecture.
Preuves PC output-search-20261203/red/. Premier témoin d'équipier b7edac9814
rougit sur sa précondition « passage hors coupe », pas sur la recherche :
5000 lignes numériques courtes tenaient encore dans le préfixe. Ce rouge de
fixture est conservé dans red-tool/ ; les lignes sont allongées (sortie totale
sous1Mio) pour rendre la précondition vraie, sans toucher à la borne produit.
Rejouer ce seul témoin publié avant d'attribuer son prochain rouge au produit.

Deuxième rouge de fixture3f9ccda6ff, red-tool-hidden/ : même précondition.
Lecture affinée du brut : la commande elle-même est recopiée dans la sortie,
et contenait le marqueur en clair. Le shell construit désormais le marqueur
par concaténation de deux littéraux awk ; le marqueur complet n'est présent
que dans stdout à la ligne5000, pas dans l'en-tête de commande. Les deux
rouges de fixture restent conservés ; aucune borne produit modifiée.


Rouge fonctionnel du vrai outil enfin constaté sur c9338804b7 :1FAIL,rc101,
précondition hors coupe vérifiée ; search_in_files refuse la poignée comme
chemin absent de la source. Preuves red-tool-source/. Le correctif compose
un résolveur OutputKeep scoped/expirant avec une capacité de classement
injectée au wrapper ; modèle sparse du backend de l'agent, BM25/cache/délai
communs au lot1. Les appels fichiers gardent leur graphe et politique ; les
appels mêlant fichiers et poignées sont refusés explicitement pour ne pas
confondre ces autorités. Option search consommée avant outil, erreur conservée,
sortie entière gardée pour relire les lignes des passages ; aucune portée globale.


Premier correctif a9344e9119 :2PASS/2FAIL,rc101 dans core-green/ (nom historique,
pas un verdict vert). Unitaire : passage trouvé4996–5007 mais assertion cherchait
la chaîne5000 ; l'assertion vérifie désormais la plage structurée qui contient
5000, sans toucher au découpage. Équipier : zéro passage pour le marqueur du
pipeline de fixture ; commande unique awk et lecture du keep près de5000
vérifient maintenant que la sortie source contient bien le marqueur AVANT
l'assertion de recherche. Aucun vert déclaré sur ces deux rouges conservés.


## Lot2 : qualification ciblée verte

Sur54705a1555,50PASS/0FAIL/0ignored,17.70s hors compilation, poste CPU32G,
8jobs, timeout30min, target CP unique et lib2589c50f6b. Le vrai parcours
d'équipier prend une commande awk unique, vérifie que le marqueur est absent
de la coupe et présent vers la5000e ligne du keep, appelle search_in_files,
puis read_result avec le chemin/la plage du passage rendu ; récupération vérifiée.
Les6 tests output_search couvrent passage caché, schéma/consommation de search,
expiration, refus scope/manquant/mixte sans dispatch, lien sortant, modèle sparse
et réutilisation de cache. Sont aussi verts : poignées historiques, context_rewrite,
résultats bornés, fabriques/ports et recherche des fichiers/invariants du lot1.
Garde des3 catalogues Python verte. Aucun des refus navigateur historiques
ancre/worker n'est rejoué ni requalifié par ces tests.

Preuves PC : ~/.cache/codeparsers-notes/output-search-20261203/targeted-final/
{head.txt,test.log,test.rc}. Les sous-dossiers red/,red-tool/,red-tool-hidden/,
red-tool-source/,core-green/ conservent tous les rouges, y compris les défauts
corrigés de fixture ; core-green/ est rouge2PASS/2FAIL malgré son nom.
README, descriptions des gabarits et nouveautés explicitent portée, unités,
option search et refus des sources mixtes. Le commit suivant ne modifie que
ce constat et des commentaires/espaces : mêmes instructions Rust qualifiées.
Étape restante avant dépôt : check_features sur sa tête exacte et propre,
preuves final-features/ à lire avant toute reprise. Le parent reste ouvertBanc.

Relecture avant dépôt : la recherche garde le brut puis borne les passages.
Si ces passages dépassent eux-mêmes la borne, keep réutilise run/tool/call et
peut remplacer le brut par sa vue classée. Nouveau témoin de double coupure
publié avant correction ; attestation commencée sur cca1988860 reste attachée
à cette tête, ne pourra pas servir après correction. Ajouter l'identité de
contenu au nom du fichier évite cette confusion brut/vue tout en réutilisant
OutputKeep et ses anciennes poignées lisibles ; pas de stockage parallèle.


Rouge double coupure11d04b29f8 confirmé :1FAIL/0PASS/0ignored,rc101,
assertion « a second cut must never replace the whole original output with its
ranked view ». Preuves red-double-cut/. Correction dans la primitive keep :
clé de fichier run/outil-appel-empreinte(contenu). Brut et vue restent distincts,
les anciennes poignées sans empreinte restent lisibles ; même namespace,
même portée et même durée de vie. Aucune prétention de vert sur ce changement
avant qualification ciblée et nouvelle attestation exact-head.

## Lot2 : qualification finale après double coupure

Sur16cefb3187,52PASS/0FAIL/0ignored,25.53s hors compilation, poste CPU32G,
8jobs, timeout30min, même lib/target. Le nouveau témoin de double coupure
vérifie que la réponse classée reste bornée ET que le brut entier existe
encore. Un témoin backend supplémentaire monte son modèle sparse publié
puis appelle le vrai wrapper : le signal sparse est actif, ses appels sont
comptés et le passage garde sa poignée scoped d'origine. Le parcours réel
commande→search_in_files→read_result et les50 témoins précédents restent verts.
Preuves : output-search-20261203/targeted-final-r2/{head.txt,test.log,test.rc}.

La tête suivant ce constat ne change que le ticket. Dernière attestation à
produire sur cette tête exacte/propre : final-features-r2/. Le9/9 précédent
sur cca1988860 reste conservé mais ne sert pas au dépôt final. Garde des trois
catalogues inchangée et README livrés ; le parent reste ouvert pour l'atterrissage
puis l'échantillon du Banc. Les refus navigateur ancre/worker ne sont ni effacés
ni rejoués dans cette qualification ciblée du lot de recherche.

## Refus du lot2 le3décembre à09:20:19 : contrat de preuve

Source refusée05ef51342a conservée sur cx-codeparsers-output-search-03dec-r1.
Train955a9e6672 puis isolé2e4a8f8dc7 sur b0ca44922d : tous deux0PASS/1FAIL/0ignored,
respectivement7.48s/7.21s, assertion tool_output_search.rs:73 « the target passage
must be outside what the model saw ». Les passes n'atteignent donc pas les
assertions de recherche/récupération. Lot rendu officiellement à09:20:19.
Archives intégrales des deux répertoires pusher-20261203-091759-464-search-in-files-2{+1,}
sur PC : ~/.cache/codeparsers-notes/output-search-refusal-20261203-092019/,
6 fichiers avec manifeste SHA256 ; originaux conservés. Aucun rejeu avant lecture.

La source du témoin est identique (SHA25670226fd6c58e69ebe62940b263ea8a289f5aae92ef28e6cad83aff699f304b94)
entre auteur05ef et isolé2e4 ; la table before_model_call et run.mmd sont aussi
inchangés. Le brut ne journalise pas le texte de la coupe au moment du refus :
ne pas inventer quel fragment contenait le marqueur, ni nommer un fournisseur
comme cause observée.

Cause établie du défaut de PREUVE : la fixture utilise la table livrée qui
active tool_output.summary et résout le modèle small via l'hôte. Elle exige
l'absence d'un marqueur dans TOUT le texte du modèle, alors que le résumé peut
légalement le citer. ToolOutputOffload::spill ajoute explicitement ce résumé ;
le témoin context_rewrite a_huge_output_reaches_the_model_cut_with_its_raw_path_and_a_summary
et LIGHT_SUMMARY montrent déjà ce contrat (résumé citant un passage hors coupe).
L'absence n'est donc pas garantie par la fixture ; ni bug de recherche ni flake
ne sont établis par ces deux refus.

Reprise sur branche/worktree neufs cx-codeparsers-output-search-03dec-r2 depuis
b0ca44922d. Réconciliation du lot refusé sans changement de runtime ; contrôler
uniquement sa table isolée : summary off, pas de modèle small externe, mêmes
seuils et coupe on. Capturer les observations avant assertions, vérifier que
le marqueur existe dans le brut conservé, est hors du texte livré et se récupère
par les vrais outils. Qualification contrôlée seulement APRÈS ce diagnostic.
Le parent reste ouvert pour atterrissage/Banc ; refus navigateur distincts inchangés.

## Reprise r2 : qualifications après diagnostic

Source0890e17f6e8cd24287aa701f42330b56acf224d6, arbre propre : même runtime
que2e4a8f8dc7 (diff vérifié hors ticket et témoin). La fixture hérite des seuils
et de la coupe livrés, mais summary=off et light_model.models=[] dans le dossier
code-roots/config propre à ce témoin ; l'assertion vérifie que l'hôte lit effectivement cette table.
Les trois résultats observés sont journalisés AVANT les assertions.

Runner officiel run_e2e.sh --lib avec le même jeu que le refus, sans token-count
ni navigateur :1PASS/0FAIL/0ignored,2.13s,rc0, confinement VERT validation-___mond6.
L'ancien auteur utilisait token-count/navigateur en plus : différence conservée,
pas déclarée cause par elle-même (le délestage estime les caractères/4).
Observations capturées : coupe17123 octets sans zirconneedle, passage4996–5007,
read_result retrouve le marqueur. L'original conservé est aussi vérifié.

Puis52PASS/0FAIL/0ignored,27.13s, même jeu officiel, poste CPU32G,8jobs,
timeout30min, confineur validation-k5wxptog VERT. Les contrôles scope/expiration,
double coupure, cache/modeles et registres restent verts. La garde des trois
catalogues est verte. Preuves PC output-search-refusal-20261203-092019/
{controlled-witness,targeted}/{head.txt,test.log,test.rc} ; validations conservées.
Les deux refus officiels et leurs validations sont copiés sur les deux postes :
16 fichiers de official-manifest.json vérifiés, aucun écart. Ni ces rouges ni
le contenu ancien non capturé ne sont remplacés par les nouvelles observations.

La tête suivant ce constat ne change que le ticket. Dernière étape avant
dépôt : check_features sur cette tête exacte/propre, journaux final-features/.
L'ancienne attestation de r1 ne sera pas fournie. Le parent reste ouvert pour
l'atterrissage et le Banc ; les refus navigateur restent distincts.


## Verdict officiel10:35:30 : témoin vert, lib expirée

Source031e7f9dfac73ed81552844badecf246cf1b7e04, train66069dc543 sur88bfee518a.
Journal officiel relu : ROUGE lib(code=124), passe rc1, lot rendu à10:35:30 ;
source r2 dans returned.tsv, absente de queue.tsv et landed.tsv. Pas d'OOM
ni de cause du dépassement attribués à partir de ce seul code.
Le témoin nommé du lot est VERT1PASS/0FAIL/0ignored,6.01s sur cette même passe.
Les e2e lectures30/0 et code36/0 sont également verts ; ils ne qualifient pas
la lib entière, dont aucun résultat final PASS n'est annoncé.

Archive PC : ~/.cache/codeparsers-notes/output-search-lib-timeout-20261203-103530/,
répertoire complet pusher-20261203-095819-095-search-in-files-2 copié,
pusher-log.tsv,returned.tsv,manifest.json (11 fichiers au premier inventaire).
Les preuves du témoin et du verdict restent ensemble, distinctes de la précédente
archive09:20 des deux refus de fixture et de ses qualifications auteur.

### Relevé Embar avant expiration, distinct du verdict final

[Rapport RO Embar60c2a35d86](https://github.com/L-Defraiteur/rag3db/blob/60c2a35d86/docs/embarquement/03-12-2026/05-attente-du-test-profil-etranger.md),
branche cx-emb-activation-ro-20261203-r1, parent activation du12novembre.
À10:25:34, lib2554485 vivante, thread2708149 model_source en wait4,
fixture Python2708151 en poll ; pas de verdict à cette borne du relevé.
Stderr de fixture : SystemExit dans stop puis RuntimeError release unlocked lock.
Le site précis et la causalité ne sont pas établis : Command.output du binaire
exact ET Drop/waitpid de fixture sont deux sites source possibles ; lectures
pile/syscall refusées, aucun contournement. L'ancien ticket13novembre concernait
une panique de connexion AVANT enfant : pas de réouverture ni de cause commune
inférées. L'attente ne prouve pas une régression search_in_files.

Archive Embar PC archives/emb-activation-ro-20261203-101944,13 fichiers,
manifeste51c3869193485fc3dd12b2a611f5a1110aeab415dd12eb291dd25bebfbde5762,
copie portable vérifiée selon Embar. Ce relevé RO antérieur n'est pas présenté
comme un verdict de passe ni comme un diagnostic causal complet.

### Condition de reprise à confirmer avec Embar

Porteur activation/fixture : Embar. Clarifier le site d'attente et le cycle de
vie de l'enfant sur les preuves conservées, puis identifier la correction ou
le changement externe qualifié nécessaire. Définir les témoins pertinents et
la preuve de fin/fermeture bornée avec le porteur, avant une nouvelle passe du
lot de recherche ; vérifier ensuite le parent compatible et son ascendance.
Tant que cette condition n'est pas établie, aucun redépôt identique de031e7f9dfa,
aucun transfert du vert du témoin à la lib. CP ne lance ni fournisseur, ni signal,
ni rejeu de ce test d'activation dans ce mandat de coordination.
Ce suivi vit sur une branche documentaire séparée ; tête refusée et file
préservées. Le ticket reste ouvert pour lot2/Banc ; refus navigateur distincts.


### Condition concertée avec Embar après témoin privé

Embar a reproduit un mécanisme sur la fixture exacte66069dc543/Python3.14.10,
témoin2600c3f079 sous poste CPU32G et timeout20s : SIGTERM ordinaire sort
rc0 avec arrete ; SIGTERM injecté pendant Condition._acquire_restore/Thread.start
produit SystemExit puis release unlocked lock, absorbé par socketserver,
fixture encore vivante sans arrete après0.6s. Le reproducer retourne rc0 car
il constate le défaut : ce n'est PAS une correction verte. Mécanisme compatible
avec les traces, site Rust historique wait4 toujours non prouvé.

[Ticket propriétaire Embar](https://github.com/L-Defraiteur/rag3db/blob/c8f9a56a88/docs/embarquement/tickets/2026-12-03-un-arret-de-fixture-peut-etre-absorbe-pendant-le-demarrage-d-un-thread-http.md),
branche cx-emb-activation-ro-20261203-r1, rapport05 complété surc8f9a56a88.
Embar confirme les critères de sortie : correction préservant l'intention
d'arrêt, juge sortie bornée + événement arrete rouge puis vert, puis le Rust
exact profil_etranger_entre_processus_est_refuse sur un parent composé compatible.
Un bornage qui masquerait un enfant survivant ne suffit pas. Aucune correction
n'est encore qualifiée ; pas de simple rerun/redépôt de031 ni train complet.
L'en-tête du ticket propriétairec8f9 est encore hors format check_tickets :
porteur averti de le mettre en conformité avant son dépôt, sans importer ce
fichier dans la branche CP ni modifier sa preuve.

Preuves Embar finales17 fichiers selon son signal, vérifiées sur deux postes,
manifeste bb3715e05507fb2e53fba6541ba05166c0022bb503bc1a39f9a9cf9d76da9e27.
L'archive CP du verdict, témoin, validations officielles et relevé60c2a35d86
copié contient42 pièces dans complete-manifest.json, vérifiées sur PC et
sur tablette, aucun écart. Le manifeste Embar13 du relevé initial a été relu
avec l'empreinte51c386…5762 attendue. Observation du témoin OFFICIEL conservée :
summary off, coupe17162 octets sans marqueur, passage5005–5016, marqueur relu.
Ces observations qualifient le témoin, jamais la lib124 ; aucun appel fournisseur,
signal ou rejeu CP de l'activation n'a été exécuté dans cette coordination.

## Reprise r3 après intégration officielle de l'arrêt de fixture

Signal Lucie : PR1236 VERT rc0, source23bc7477cc1f48b851920e754bd7ceb70d8b97ab,
landed b60d1dc733f93435445adea22fe5c00547857e38. Fetch master puis ascendance
vérifiés, lignes de rejeu11:34:37 VERT et push11:35:45 relues sur luciepc.
Nouveau worktree codeparsers/03-12-2026-output-search-r3 et branche
cx-codeparsers-output-search-03dec-r3 depuis ce master intégré, pas depuis031.

Vérifier la composition du lot r2 et la conservation des fichiers du correctif
Embar ; exercer sur CETTE version le témoin de passage caché, le test Rust exact
profil_etranger_entre_processus_est_refuse et le témoin d'arrêt pendant démarrage
de thread, puis contrôles ciblés et attestation des features sur tête exacte.
Redéposer normalement seulement après verts, sans requalifier le passé.
Les archives du timeout42 pièces restent préservées sur les deux postes,
et les précédents refus de preuve/navigateur restent distincts. Le parent
reste ouvert pour l'atterrissage et le Banc.


Composition préparée sans conflit : patch r2 repris depuis b0ca44922d..031e7f9dfa,
base r3 b60d1dc733. Quatre fichiers activation/fixture identiques octet pour octet
au pin Embar23bc7477cc (parent-files.json) ; implémentations tool_outputs/search_in_files
et témoin de passage caché identiques à031. Archive timeout42 pièces revérifiée
sur tablette, aucun écart. États d'application et patch conservés sous
~/.cache/codeparsers-notes/output-search-composed-20261203/. Aucun ancien vert
réassigné : les tests d'intégration sont à jouer sur cette nouvelle composition.

## r3 : tests sur la composition b3171d54ff

Jeu officiel sans token-count/navigateur, lib2589c50f6b, target CP unique,
poste CPU32G,8jobs, timeout25min/confineur900s. Trois filtres EXACTS,
3PASS/0FAIL/0ignored en2.92s :
- daemon_host::teammate_tests::tool_output_search::a_hidden_command_passage_is_searched_by_the_exposed_tool_and_read_back ;
- model_source::activation::tests::profil_etranger_entre_processus_est_refuse ;
- model_source::activation::tests::residence_fixture_stops_during_request_thread_start.
Confinement VERT validation-9ve9iqlt. Puis les52 contrôles recherche/sorties,
cache/scope/expiration/double coupure, registres et context_rewrite :
52PASS/0FAIL/0ignored,27.27s, timeout30min/confineur1200s,
confinement VERT validation-n1po6vs5. Pas de service distant réel sélectionné.
Garde des3 catalogues Python verte. Aucun ancien vert réassigné à r3.

Preuves PC : ~/.cache/codeparsers-notes/output-search-composed-20261203/
{exacts,targeted}/{head.txt,test.log,test.rc,validation/}, plus parent-files.json
et états/patch de composition. Les archives du timeout restent intactes et
séparées. Ces tests vérifient la reprise sur parent intégré ; ils ne changent
pas l'attribution historique du wait4.
La tête suivant ce constat ne change que ce ticket : mêmes octets Rust testés.
Étape restante avant dépôt : check_features sur cette tête propre exacte,
journal final-features/ à lire avant toute reprise ; redépôt normal seulement
si vert. Le parent reste ouvert jusqu'à atterrissage et pour le Banc.

## Lot2 intégré : vérification du03/12/2026 après PR1238

Lecture directe de landed.tsv sur luciepc : `search-in-files-2`, source
`acf153ab11a1686d7562cd2da2acff01235cb98a`, tête intégrée
`d81e1f10aa6226a7dc5efdf0be03823046301a62`.
Le journal officiel indique repose sur10ef90e2bb à12:11:52,
train CP+ED VERT rc0 à12:27:25, puis [PR1238](https://github.com/L-Defraiteur/rag3db/pull/1238)
poussée à12:28:36. Après fetch, d81e1f10aa est ancêtre de origin/master.
Le verdict complète la qualification ciblée de la source ; il ne remplace pas
les traces des refus précédents ni une mesure du Banc.

La capacité intégrée permet à l’agent d’interroger les résultats conservés
`output:` par `search_in_files`, de chercher via l’argument `search` des outils
éligibles, puis de récupérer le passage avec `read_result`, même si la sortie
initiale est tronquée. Le témoin exposé
`a_hidden_command_passage_is_searched_by_the_exposed_tool_and_read_back`
a exercé ce parcours. Les limites de portée, expiration et disponibilité des
sorties conservées restent celles d’OutputKeep.

Banc et Embar reçoivent ce verdict et ce parent intégré. La dépendance d’arrêt
de fixture PR1236 est conservée dans cette composition ; l’archive du timeout
lib124 et le relevé Embar60c2a35d86 restent préservés.
Le refus navigateur fd0ae15f21 du12:09:45 (attente de conclusion de démo,
116/1/0) reste suivi séparément : diagnostic documentaire1372685422,
`docs/codeparsers/tickets/2026-12-03-le-parcours-demo-attend-sa-conclusion-dans-le-train-recherche.md`
sur `cx-codeparsers-handles-browser-diagnostic-03dec` ; non intégré à ce stade.
Le vert ultérieur du train ne démontre pas sa cause ni une correction de ce refus.

Le parent reste **ouvert pour les suites du Banc** : échantillon représentatif,
mesure de qualité et verdicts fondés sur leurs propres preuves. L’intégration
des lots de recherche ne ferme aucune de ces suites et ne leur transfère aucun vert.

## Reprise après pause depuis l’app de bureau —03/12/2026

Vérification effectuée exclusivement sur luciepc : worktree propre
`~/git_workspaces/codeparsers/03-12-2026-search2-landed-pc`, pin précédent
8a24199cd9de54c34bfa172c4b11879c5a893c83. Après fetch, le commit intégré
d81e1f10aa6226a7dc5efdf0be03823046301a62 reste ancêtre de origin/master ;
la ligne search-in-files-2 de landed.tsv confirme source acf153ab11 et cette tête.
Le travail produit des lots1/2 est terminé. La dépendance restante du parent
est l’échantillon représentatif et le verdict qualité du Banc, propriétaire de
ces mesures ; aucun nouveau résultat Banc n’est revendiqué par cette reprise.
Pas de relance de passe identique, de build, de test ni de copie vers tablette.
Le suivi documentaire de cette branche reste distinct de l’intégration produit.
