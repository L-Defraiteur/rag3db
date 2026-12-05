# Consigne d'échec et variantes applicatives modifiables

## Pin pour composition

Source exacte qualifiée : **c161636f3221b0c6233db22d6d03cf1bd92abf36**, branche `codex/ed-teammate-terminal-instructions-05dec`, PC `/home/lucied/git_workspaces/ed/05-12-2026-teammate-terminal-instructions`, base masterd5beef3300. Produit depuis **1d1eedf0d8fe80df90c68bab33573d1d29794d4c** inchangé ; les commits suivants corrigent uniquement les réponses du double et conservent les diagnostics.

Un scénario natif utilisateur : **1/0/0, 1,86s**, deux demandes successives, deux générations, même PID116613 et même exécutable. Scope **validation-xzthidma VERT0/restes[]/nettoyé**. Pas de modèle/fournisseur réel, commande métier, TTY réel, F9, matrice, dépôt ou déploiement. Aucun vert de choix projet ou de mécanisme TTY transféré.

Ticket existant : `docs/orchestration/tickets/2026-12-04-la-conclusion-du-tour-se-repete-dans-le-tty.md`, conservé ouvert pour ses suites distinctes. TTY gardait son témoin de choix projet et son client ; aucun diff du gabarit repéré lors de la reprise, fichier identique àb64cd94d9c. Archi garde projects.rs et contexte dans teammate.rs ; C7 Step::tool_defs/browser. Notre audit confirme **teammate.rs byteidentique àmasterd5beef** : boucle, gardes, limites et contrats d'outils ne changent pas.

## Consigne effectivement servie et clarification

Le chemin réel est `Step::system_prompt` (gabarit livré system.md + règle de contenu non fiable), ou `DaemonHost::user_prompt("system")`, lu à chaque pas dans chat::run_chat_turn. Le prompt principal possédait donc déjà une surcharge personnelle sans rebuild. Il n'a pas été remplacé par un nouveau moteur.

L'ancien gabarit disait : «remaining says what is left» ; tout texte non vide démarre pourtant un autre pas. Il ne distinguait pas une intervention extérieure d'une continuation effectivement entreprenable.

La ligne livrée précise maintenant : remaining décrit une action concrète à entreprendre au prochain pas, pas la conservation d'un blocage. En cas d'échec extérieur définitif sans action autorisée immédiatement entreprenable, expliquer le blocage une fois dans la réponse finale, conserver **succeeded=false**, enregistrer l'échec dans done et mettre **remaining=""**. La clôture ne devient pas un succès métier. Ne pas supprimer du travail réellement faisable pour forcer une fin. Une vraie question/approbation passe par le protocole offert ; remaining ne fabrique pas une attente humaine persistante.

Le mécanisme était déjà isolé par TTY : rouge78d8b2e695 et contrôle b64cd94d9c/d6473a2b74, même refus externe code73 et mêmes champs sauf remaining. Le rapport TTY du5décembre établit la fermeture en échec avec remaining vide, contre répétitions lorsque remaining décrit une intervention extérieure non faisable. **Aucune de ces commandes ni de ces deux passes n'a été rejouée ici.** Leur libellé générique ended=fait sans plan n'est pas réinterprété en succès métier.

## Variantes auparavant codées en Rust

Les textes de `chat.rs::system_prompt` et le paragraphe d'édition de code sont maintenant livrés dans `templates/teammate/prompts/` :

- backend_system.md : texte applicatif commun, variables `{$change_declarations}` et `{$code}`.
- declarations_approval.md et declarations_auto.md : variantes du mode de déclaration existant.
- task_code.md et readonly_code.md : variantes tâche/lecture seule.
- code_edit.md : façons déclarées de modifier un fichier.

Extraction mécanique du texte, sélection des mêmes modes. Les fonctions publiques purement génératrices gardent les valeurs livrées ; le chemin réel run_chat_turn emploie la résolution personnelle/livrée existante `user_prompt` puis `prompts::fill`. Aucun nouveau moteur, stockage, registre ou permission.

Pour personnaliser le prochain pas : écrire le fichier de même nom sous **`<racines_de_code.config>/templates/teammate/prompts/`**. Les fichiers non vides personnels remplacent leur fragment, ils ne sont pas ajoutés en doublon. Le repli livré est embarqué normalement au build ; **modifier le source livré du dépôt n'est pas promis sans rebuild**. C'est l'édition de la surcharge personnelle qui prend effet au prochain tour, sur le même hôte/binaire ; pas une modification rétroactive d'une génération en cours.

La règle `OBSERVED_CONTENT_RULE` reste hors de la liberté de remplacement applicative : si le prompt assemblé ne la contient pas, elle est ajoutée. Le contrôle observe une occurrence exacte par capture, y compris quand le system.md personnel ne contient lui-même que le gabarit sans cette règle. Les gardes de fichiers/outils, racines, permissions et plafonds sont inchangés. Le texte de cadrage projet project_first et le gabarit apps/code/chat.json restent distincts ; ce lot ne revendique pas la migration de tous les prompts du produit ou des agents enfants.

## Témoin unique, rouge puis contrôle final

Nouveau fichier privé `teammate_tests/terminal_prompt_templates.rs` ; seule déclaration ajoutée au module de tests. Il capture les vrais tours système transmis à CallbackLlm par le chemin normal d'une demande utilisateur. Aucun texte de consigne n'est injecté dans le contexte par le juge.

1. Source **1a29768d31** : rouge0/1/0,0,91s, une génération. Ancienne phrase ambiguë effectivement reçue, consigne d'échec définitif absente. La phase personnelle n'est pas atteinte.
2. Source produit **1d1eedf0d8**, contrôle green-v1 **resté rouge**0/1/0,1,90s : consigne corrigée reçue, marqueurs personnels reçus ensuite, mais3générations contre2attendues. L'attribution initiale à la déduplication était une hypothèse insuffisamment établie, pas une cause exclusive démontrée.
3. Source **e17f911432**, green-v2 **resté rouge**0/1/0,2,39s : la boîte enrichie prouve une relance par la garde d'annonce de modification : «le compte rendu dit modifiée, et aucun fichier n'a changé». C'est le propre texte du double («consigne personnelle modifiée») qui provoquait cette vérification de fichier.
4. Correction de harnais seule **c161636f32** : réponses neutres et distinctes «Instructions A/B reçues.», sans annonce de travail, compteur strict2 inchangé. Même scénario **1/0/0,1,86s**. Aucun garde ni assertion n'est assoupli.

La première demande reçoit le gabarit livré clarifié. Puis le test écrit des system.md et task_code.md personnels sous la vraie config hôte temporaire et poste une deuxième demande sur la même tâche. La seconde génération voit les deux marqueurs personnels, l'ancien texte Rust de tâche n'est plus dupliqué, et la règle contenu non fiable reste présente exactement une fois. Le PID/exécutable sont les mêmes ; aucune compilation/reconstruction entre ces deux demandes. Les deux step_done synthétiques gardent succeeded=false/remaining vide : ce n'est pas un succès métier fabriqué.

Le contrôle des instructions est donc vert, sans observation d'adoption par un modèle réel. Une seule fonction/scénario, pas une matrice ; les deux erreurs de montage sont conservées et les reprises étaient limitées à leur diagnostic. Les variantes approval/auto/readonly n'ont pas chacune reçu un scénario supplémentaire. Pas de réexécution des témoins historiques ou de passe globale.

## Preuves et limites

PC exclusivement : `/home/lucied/.cache/rag3weaver-build/journaux-ed/teammate-instructions-20261205-{red-v1,green-v1,green-v2,green-v3}`. Captures système réelles shipped-before-assert.json/personal-before-assert.json, boîte de la phase personnelle, source/pilotes/logs/rc, SDK/target, audit de conservation du runtime et reçus privés du superviseur.

Manifeste `/home/lucied/.cache/rag3weaver-build/journaux-ed/teammate-instructions-20261205-proof-manifest.json` : **65 fichiers /338669 octets**, rehash0écart, SHA256 **623c713978af6695465b2d3277a4a35a7bf75fce853adcafc50dd273b5455776**. Aucun film créé pour ce contrôle sans UI, aucune preuve copiée vers tablette ni commise brute en Git.

Source disponible pour composition explicite avec les lots C7/Archi/TTY ; ne pas transférer ce vert à une future union sans vérification de ses deltas. Aucun dépôt en file. Le ticket de conclusion reste ouvert pour les comportements client/attente et autres suites ; la qualification ici est celle du texte reçu et de sa personnalisation, pas celle d'un choix spontané de modèle.
