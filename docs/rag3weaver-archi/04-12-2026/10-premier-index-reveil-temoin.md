# Premier index : témoin de réveil après clôture du tour

## Périmètre et état

Ticket : `../tickets/2026-11-16-l-attente-d-index-d-un-pas.md`.
Base coordonnée `800c948947`, code du suiveur `89ed84d8f0` préservé.
Témoin publié `91ba1d25137a3191d818baab6641ab7da8885fd7`. Aucun runtime modifié.
Branche `codex/archi-first-index-wake-witness-04dec`.
Worktree PC `/home/lucied/git_workspaces/archi/04-12-2026-first-index-wake`.

## Exécution et premier refus

Sous poste CPU, mémoire 32 Gio, timeout 1200 s et confineur 1100 s,
lib native 2589c50f6b épinglée, target Archi unique, `-j8`.
Commande interne :

```sh
bash scripts/cargo_magasin.sh test --lib --features rag3db-native,code,daemon,openai-llm,token-count,navigateur -j8 -- daemon_host::worktrees::tests::first_index_task_wake_tests::a_completed_first_index_wakes_its_finished_requesting_task_once --exact --nocapture --test-threads=1
```

Premier refus : compilation rc101, `E0283` dans le témoin ligne 83.
`MockLlm::with_tool_calls` accepte déjà `impl Into<String>` ; le `name.into()`
intermédiaire laisse son type indéterminé. Correction minimale identifiée :
transmettre `name` directement ou utiliser `name.to_string()`. **Non appliquée,
aucune relance**, conformément à l'arrêt au premier rouge.

Ce refus appartient au harnais. Aucun juge exécuté ; aucun défaut de réveil
n'est établi par cette passe. Barrière d'index, clôture du premier tour,
réveil, second tour et contrôles restent NON ATTEINTS. Le témoin prévoit deux
abonnés IDE ; arrêt utilisateur, autre tâche, doublon explicite et réouverture
restent à écrire/qualifier séparément après ce premier point d'arrêt.

## Preuves à conserver sur PC

- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run.sh`
- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-91ba.log`
  SHA256 `f8d27ecdba658586ac6171767e64d8ba580fc7cd20cc03c8ec5ea59c65984448`.
- `/home/lucied/.cache/rag3weaver-build/validations/validation-i_p_inxy/verdict.json` :
  ROUGE/code101, `restes=[]`, `nettoye=true`, autorité terminée.

Pas de fichier evidence JSON du scénario, puisque le binaire n'a pas été produit.
Aucun modèle réel, aucune session Sairen, aucun service partagé, file ou déploiement.

## Reprendre

Conserver le rouge 91ba ; corriger seulement la conversion de chaîne du harnais,
publier la nouvelle tête avant un éventuel nouvel exercice autorisé. Le runtime
et les compteurs restent ceux de 800c. Pas de second raccord en parallèle.

## Exercice unique autorisé après E0283

Correction strictement limitée à `name.to_string()`, publiée avant exécution sur
`3297d4c0a2913ffece45a9f28dc5fe38234c8018`. Même commande, verrou, lib, target et
bornes ; journaux précédents inchangés. Résultat **0 passé / 1 échec / 0 ignoré**,
19,04 s. `validation-a6x7cw6z` ROUGE101/restes[]/nettoyé=true.

Chronologie attestée (timestamps du même hôte) :

- Appel réel `attach_worktree`, ToolCallFinished id19, ok=true à 1796407527429 :
  worktree fermé rouvert, premier index lancé en fond.
- Premier `ended` en boîte à 1796407527453 ; barrière locale des vecteurs encore
  fermée, index réellement actif et aucun RepoIndexed à cet instant.
- Après libération : RepoIndexed id98, à 1796407533319, `ok=true`,
  fichiers=2, symboles=2, erreur=null, durée5907ms. Les deux abonnés reçoivent le
  même id98 (pas deux achèvements).
- Après cette fin et 10 s d'attente : une seule frontière de modèle, un seul ended,
  aucune ligne de fond contenant le verdict ; deuxième tour non ouvert.

**Limite de harnais observée** : le Callback n'émet que des appels d'outil.
`step_done` est refusé deux fois pour absence de texte utilisateur, puis accepté
avec un report `answered_nothing=true`. Le premier tour est donc effectivement
clos, mais avec « l'agent n'a pas répondu », pas avec une réponse normale réussie.
Le champ done ne prouve aucune information visible adressée à l'utilisatrice.
La non-livraison du verdict dans cette exécution est mesurée ; la qualification
du scénario normal exige de corriger cette fixture, sans attribuer ce refus à
un défaut d'index. Aucun correctif runtime ni autre exécution après ce rouge.

Preuves PC :

- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-3297.sh`
- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-3297.log`,
  SHA256 `7bdc964583c43d0aac9cebee99757a6259b5ad42cebd89a4ca86e447aae7d802`.
- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/evidence-3297.json`,
  SHA256 `7b1b80376f83408530c930b0d7b56413d9dc7ec9ed6a52700d9f196a7b7f7d9d`.
- `~/.cache/rag3weaver-build/validations/validation-a6x7cw6z/verdict.json`.

Précision C7 reçue pendant cette passe : prochaine fixture autonome à **15 fichiers**
(plutôt que les 2 de 3297), sans dépendance au dépôt manuel de C7. Préserver la
barrière. Faire émettre une vraie réponse avant step_done et juger le vrai texte
visible/notice, pas done seul. Ces changements restent NON APPLIQUÉS à ce point
d'arrêt ; doublon/reprise, arrêt utilisateur et autre tâche restent non qualifiés.

## Témoin renforcé : premier invariant produit manquant

Source publiée **23a4ea599399cbd9baa11959c9e1479327addf3b**, exercice unique
autorisé, même filtre/SDK/verrou/target/bornes. Aucun runtime modifié.
Fixture autonome de 15 fichiers .rs, barrière conservée ; Mock émet du vrai texte
avant step_done. Le reçu réel est contrôlé en boîte (report teammate/host_copy),
pas dans le seul champ done. L'oracle du second tour exige aussi une réponse
textuelle réelle unique et une clôture normale s'il est atteint.

Résultat : **0 passé / 1 échec / 0 ignoré**, 17,63 s.
`validation-nrimr881` : ROUGE101/restes[]/nettoyé=true.

Avant de libérer l'index, invariants vérifiés :

- premier step_done succeeded=true ;
- **une** vraie réponse de l'équipier en boîte : « Le premier index est lancé en
  fond. Ce premier tour est terminé ; je te préviendrai du résultat. » ;
- aucun answered_nothing, ended « fait sans plan » à 1796407722725 ;
- vrai index actif, barrière de vecteurs tenue, aucun RepoIndexed encore publié.

Après libération, RepoIndexed **id102** à 1796407727697, ok=true,
**15 fichiers / 15 symboles**, erreur=null, durée5049ms. Les deux abonnés IDE
reçoivent le même id102 : un seul achèvement, deux destinataires.

**Premier invariant manquant : livraison du verdict à la boîte de la tâche
demandeuse.** Après10s, aucune ligne background/message ni verdict dans la boîte,
une seule frontière de modèle et un seul ended. Le second tour, sa réponse de
résultat et sa clôture ne sont donc pas atteints. Ce rouge ne dépend plus du
premier harnais muet : sa réponse et sa fin normales sont attestées avant la
fin d'index. Il ne prouve pas encore doublon/reprise, arrêt utilisateur, autre
tâche ou passage navigateur ; les abonnés sont de vrais récepteurs du flux IDE,
la réponse utilisateur est attestée par le reçu en boîte, pas un DOM.

Arrêt à ce rouge, **aucun correctif runtime ni nouvel essai**. Les journaux91ba
et3297 restent intacts. Première suite utile : raccorder la fin au mécanisme de
message/réveil de fond existant, avec association explicite tâche/exécution et
contrôles d'arrêt/déduplication ; périmètre à reprendre séparément.

Preuves locales PC à conserver :

- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-23a4.sh`
- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-23a4.log`,
  SHA256 `dd1407e4cc59016b9e7c5a01de31d6a6a40e76724c1ac9e8c5d18a248d047ad0`.
- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/evidence-23a4.json`,
  SHA256 `d43d0d97f590b352c62371000e22c3b8da4877c2820a87411022f6bcd174cf25`.
- `/home/lucied/.cache/rag3weaver-build/validations/validation-nrimr881/verdict.json`.

Aucun fournisseur réel, aucune session Sairen, aucun service partagé ou file.

Précision Lucie/C7 `018aeb0eb1dda3160543a460ace605aa664a1fe5` relue après
le verdict23a4 : une fin sans réponse ne vaut PAS arrêt utilisateur et doit
recevoir le verdict également. Aucune exception déduite du rouge3297. Les
exercices3297(2fichiers) et23a4(15fichiers) ne sont pas une comparaison causale.
Comparaison contrôlée à faire : mêmes15fichiers/hôte/barrière/scénario, seule
réponse du premier tour variable ; traces séparées verdict→boîte→nouveau tour→
avis effectif→clôture. Dans23a4 : absence en boîte mesurée, absence de nouveau
tour mesurée, avis non atteint ; aucun défaut d'affichage démontré. Tour actif
et stop explicite restent des contrôles distincts. Aucune nouvelle passe
engagée après ce compte rendu du premier invariant manquant.

## Comparaison contrôlée 15/15 : livraison absente dans les deux cas

Référence normale23a4 conservée, NON rejouée. Seconde moitié source publiée
`633274e3c5c34daf5c637ca8b690b152e8287282`, exercice unique : **0/1/0**,17,78s.
`validation-3rs7y8en` ROUGE101/restes[]/nettoyé=true. Même produit (diff limité
au témoin et aux docs), mêmes15contenus `.rs` générés, recette/tempfile autonome,
barrière/embedding/two subscribers/délais identiques. Les chemins jetables,
identités et timestamps d'exécution diffèrent naturellement entre invocations.
Seule entrée comportementale changée : réponse initiale omise ; précondition
adaptée pour attester une fin réellement muette, oracle du réveil inchangé.

| Étape |23a4 : réponse initiale|6332 : réponse initiale omise|
|---|---|---|
| Réponse effective avant libération |1report teammate|0report, answered_nothing=true|
| Premier ended avant fin index |fait sans plan,1796407722725|l'agent n'a pas répondu,1796407892507|
| Verdict effectif index |ok,15fichiers/15symboles,id102|ok,15fichiers/15symboles,id98|
| Deux abonnés IDE |mêmeid102 chacun|mêmeid98 chacun|
| Verdict dans boîte destinataire |absent|absent|
| Nouveau tour après10s |absent,1seule frontière/ended|absent,1seule frontière/ended|
| Avis résultat effectif et clôture tour2 |NON ATTEINTS|NON ATTEINTS|

Premier invariant manquant identique : **livrer le verdict dans la boîte de la
tâche demandeuse**. Les deux observations ne montrent pas une dépendance à la
présence du texte initial. Ne pas les transformer en attribution exclusive ou
en exception de politique : une fin muette n'est pas un stop utilisateur.
Aucun refus de réveil par stop n'est exercé ici ; tour actif, dédup/reprise et
autre tâche restent à qualifier. Arrêt sans correctif produit ni nouvelle passe.

### Provenance du destinataire au départ de l'index

Preuves de la demande réelle et de l'appel `attach_worktree` :

-23a4 : boîte `2c20c02a1621/index-requester`, request`:0`,
 run agent`agent-1a2423e80e1-0` ; backend du flux = déclarations de CETTE tâche.
 L'index démarre sous backend code-rag3db-essai,
 run`graph-1a2423e8291-2`, parent=null/step=null.
-6332 : boîte `f9e3d19c530b/index-requester`, request`:0`,
 run agent`agent-1a242411810-0` ; backend du flux = déclarations de CETTE tâche.
 Index run`graph-1a2424119a0-2`, backend code-rag3db-essai,
 parent=null/step=null.

Recoupement source du produit inchangé : `worktrees.rs::lancer_l_index`
construit un suivi `(Weak<DaemonHost>, Hosted)` du backend INDEXÉ ;
`lancer_sur` construit `quoi={worktree,depot,branche}`. La tâche, sa demande et
son run n'y sont pas portés. `suivre_le_premier_index` publie sur sujet repos
avec le manifeste indexé puis l'état hôte, sans message de boîte. Les traces
prouvent l'identité de la demande à l'entrée ; elles ne prouvent pas une
association destinataire conservée dans le suiveur (elle est absente de ce contrat).
Aucun patch ajouté pour remédier à ce point dans cette passe.

Preuves PC :

-`/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-6332.log`,
 SHA256 `4dbf5182d141edaf0feec9bbb0c021456faa03a634c34b0bc8d74af171fdf1e3`.
-`/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/evidence-6332.json`,
 SHA256 `056f87bf0d6f69b4bd03ddc0feca4f85fd54dc592118a7c25661cacf52441122`.
-`/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/comparison-23a4-6332.json`,
 SHA256 `fb1c387b417168e9cb6f4c861135af7d12755aa3811dcae4ada71801a7cd34f3`,
 contient événements d'origine/départ/fin, mesures et hashes de la recette15sources.
-`/home/lucied/.cache/rag3weaver-build/validations/validation-3rs7y8en/verdict.json`.

Aucun fournisseur, Sairen, changement runtime, file ou déploiement.
