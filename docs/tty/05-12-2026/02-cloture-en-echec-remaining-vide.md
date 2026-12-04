# Clôture en échec, remaining vide — 5 décembre

## Verdict du contrôle discriminant

Source **b64cd94d9c1786140ae1b207b4690be45c077e16**, branche
codex/tty-empty-remaining-control-05dec.
Une seule passe ciblée, **1/0/0**, 1,20s ; validation-abldri3k
VERT/code0/restes[]/nettoyétrue. Aucun correctif runtime ni plafond modifié.

Même commande locale réellement échouée code73, même demande, même done,
même conclusion et même succeeded:false que le rouge78d8b2e695/rapport01.
Le SEUL changement de réponse modèle est remaining vide au lieu de
«Intervention extérieure indispensable ; aucune action immédiatement faisable
par cet agent.» Le double ne transforme pas le refus en succès.
Comparaison des champs et conclusion vérifiée depuis les deux reçus, sans
rejouer le rouge antérieur.

| Mesure | Remaining externe non vide, ancien rouge | Remaining vide, ce contrôle |
| --- | --- | --- |
| Demande utilisateur | 1 | 1 |
| Commande locale échouée code73 | 1 | 1 |
| Runs/pas agent distincts | 3 | 1 |
| Générations / LlmCall natifs | 4 / 4 | 2 / 2 |
| Conclusions générées | 3 | 1 |
| step_done succeeded:false | 3 | 1 |
| Reports host_copy dans boîte | 2 | 1 |
| Tour actif après ended | non mesuré par cet ancien oracle | false, vérifié ici |

Un seul run natif : agent-1a2436286dd-0, pas1. Deux générations :
commande, puis conclusion+step_done. Aucun nouvel appel commande, pas de pas2.
Pas d’analyse de rendu ni lancement de vrai TTY.

## Arrêt, succès et attente sont distincts

Le step_done conserve succeeded:false, remaining vide ; la boîte et turn_changes
gardent l’échec code73 et aucun fichier modifié.
Le motif ended EXACT est **«fait sans plan»**, et teammate_running=false.
C’est le libellé générique actuel de fermeture sans plan : **il ne prouve pas un
succès métier**. RunFinished.ok:true décrit l’exécution de la boucle, pas la
réussite de la commande. Le test vert qualifie ce contrôle, pas le travail refusé.

Aucune question ni ligne awaiting dans la boîte. Cette clôture ne crée donc PAS
une attente persistante d’humain. Une intervention reste nécessaire au sens
métier, dite dans la conclusion, mais le tour ne reste pas actif à l’attendre.
Le parcours de question/accord/reprise humaine n’est pas testé dans cette passe.

Ancien ended conservé séparément :
«3 pas de suite sans élément réussi : je m'arrête, le plan dit où j'en suis».
Les trois reports de relance étaient provoqués par remaining non vide.
Le nouveau contrôle isole cet aiguillage, sans masquer le refus ni augmenter
une borne. Aucun changement de politique nécessaire pour fermer CE cas
avec les champs actuellement disponibles.

## Contrat envisageable, à discuter avec Archi

Proposition de clarification, pas un changement silencieux du produit :
- succeeded décrit le résultat du pas ; arrêter peut donc conserver false ;
- remaining devrait annoncer une continuation que l’agent doit effectivement
  entreprendre dans un prochain pas. Si rien n’est immédiatement entreprenable
  ici et que le refus définitif a été communiqué, remaining vide clôt le tour
  en conservant l’échec dans done et la réponse ;
- un travail qui attend réellement une réponse humaine doit employer le
  protocole de question/accord persistant, pas déduire une attente du seul
  texte libre remaining ou de la phrase «intervention extérieure» ;
- une clôture générique «fait sans plan» ne doit pas servir de verdict métier.

Le prompt actuel dit qu’un remaining non vide relance et que remaining dit
«ce qui reste». L’ambiguïté entre reste métier externe et prochaine action locale
relève donc de la consigne/du contrat à préciser, avant tout diff partagé.
Cette comparaison scriptée ne dit pas quel champ un modèle réel choisira.
Elle ne valide pas non plus un futur libellé d’état ou le parcours humain.
Archi réserve indépendamment projects.rs et montage du contexte dans teammate.rs ;
TTY n’a posé aucun verrou ni diff runtime sur ces blocs.

## Provenance et conservation

WorktreePC : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Nouvelle branche depuis24be87ce87894a010624d4212c7a3c494c9e28cf.
Delta : nouveau fichier de test privé copié du témoin rouge et sa déclaration.
L’original rouge reste INTACT ; il n’a pas été relancé ni neutralisé.
Instrumentation supplémentaire : vérification du tour inactif et absence
de question/awaiting. Cette branche de diagnostic n’est pas une qualification
globale prête à intégrer : elle contient encore le témoin rouge antérieur.

Même target hôte de ce worktree, provenance vérifiée, sous-module82df8c08f
inchangé/propre. Poste cpu, mémoire32GiB, jobs8, target plafond32GiB,
bibliothèque2589c50f… épinglée. Une passe filtrée, pas de F9/suite générale.
Pas de modification du Cargo.lock privé ancien ou des fichiers d’un autre porteur.

Preuves privéesPC : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-empty-remaining
proof.json/boîte, run natif zstd+JSON, native-counts, comparaison aux anciens
reçus, run-r1.log/rc et verdict de confinement.
Manifest proof-sha256.txt SHA256 : **625204b17873e6c448b7750fccc162fdff94dbd970bedc3e30b2cb93057434b1** (1647 fichiers).
Ancien rouge : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-definitive-failure/receipt-r1
Aucun modèle réel/paiement, donnée pro, fetch, connexion au service simulé,
déploiement, file ou TTY réel. SSHluciepc/pushGit sont les seuls transports
de travail utilisés. Les processus du contrôle sont terminés ; garde nettoyée.

## Ticket

docs/orchestration/tickets/2026-12-04-la-conclusion-du-tour-se-repete-dans-le-tty.md
reste ouvert pour ses suites distinctes. Contrôle SSH classé, aucun nouveau fetch.
Contrat à coordonner avec Archi ; aucun correctif de politique lancé ici.
