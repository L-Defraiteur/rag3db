# Montage IDE à deux agents : capture et identités raccordées aux fabriques

**Qualification sur fd06aa1219 :6PASS/0FAIL/0ignored,17.28s.** Le vrai parcours IDE sur hôte jetable aboutit avec A17 seul, rapport écrit depuis le retour de l’analyste et conclusion visible. Les six générations locales — parent3, analyste2, auxiliaire1 — sont postérieures au reçu de capture. Identités résolues vérifiées, liaisons de rôles inchangées avant/après, film conservé et dernière image relue. Common validation-eoiiahzm : VERT/code0/restes[]/nettoyétrue.

Suite du [ticket existant](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md) et du [rapport07](07-capture-prete-avant-appel.md). Aucun Vertex ni fournisseur réel appelé. B2 et cumul quotidien restent requis avant une passe réelle ; ce rapport ne les qualifie pas.

## Raccord dans le montage

Le témoin two_agent_ide_tests utilise désormais une seule CaptureGate partagée par sa fabrique ChatModel et sa fabrique with_modele_nomme. L’analyste passe donc par la même garde que le parent, ainsi que l’auxiliaire de début de tour. Le helper atelier_avec_hote configure ces fabriques avant Arc/se_connaitre ; les helpers existants gardent leur comportement par défaut. Aucun agent_adapters.rs, MeteredLlm ni usage_ledger modifié.

Le module de banc team_model_factories compare la source résolue complète à la source attendue figée : modèle, nom, fournisseur/protocole, adresse et autres réglages typés. Cela se fait **avant** d’appeler la fabrique de connexion. Il contrôle ensuite le nom du client retourné **avant chaque generate**, puis laisse la CaptureGate vérifier le reçu et écrire son admission avant d’atteindre le double. Une identité erronée n’est donc pas simplement découverte dans une facture après coup.

Le prévol partagé verify_role_bindings suit la sélection effective du parent : rôle large s’il résout un modèle, sinon défaut déclaré/ChatModel. Il résout delivery-analyst, small et vision par l’hôte et refuse tout repli signalé ou modèle attribué au mauvais rôle, même si ce modèle est autorisé pour un autre rôle. Dans cette fixture, large est explicitement vide, ce qui sélectionne le défaut déclaré du parent ; pas le défaut Gemini du régime.

| Rôle vérifié | Identité attendue locale | Fabrique / générations observées |
|---|---|---|
| orchestrator, défaut déclaré |scripted-orchestrator |ChatModel /3 |
| delivery-analyst, agent analyste |scripted-analyst |with_modele_nomme /2requêtes SSE réelles vers le double loopback |
| small, auxiliaire |scripted-auxiliary |with_modele_nomme /1génération auxiliaire au total |
| vision |scripted-auxiliary |résolution vérifiée ; aucune image demandée dans ce scénario |

Le manifeste source et les fichiers privés roles.json, catalog.json, agents.json sont hachés avant lancement et après conclusion : identiques. Les événements de fabrique conservent rôle de politique, phase, modèle, empreinte de source et heure. Les sources attendues sont celles de la fixture ; elles ne sont pas recalculées depuis une identité inconnue pour la rendre acceptable. Le contrôle porte sur les déclarations et l’identité exposée par le client local ; ce n’est pas une attestation d’un serveur distant.

## Parcours et capture

Même demande, même CSV, même oracle que094d : trois lignes dont A17 prête mercredi, B04 annulée et C21 du jeudi. Le parent reçoit le résultat fini de l’analyste, qui a réellement lu ces lignes avec read_file seul, écrit reports/dispatch.md depuis ce retour et conclut. La source reste inchangée et les deux pièges sont exclus du rapport.

Le navigateur ouvre le projet, rattache le dépôt et attend la quiescence de l’index privé. Les identités sont vérifiées, puis prepare_model_capture persiste son reçu avant le clic Lancer. Les six admissions nommées sont strictement postérieures à ready_at_ns ; deux portent exactement le modèle des deux requêtes HTTP de l’analyste. Tous les contrôles d’identité du cas admis sont verts.

Film final :338images/10.3s, terminé explicitement après un checkpoint du rendu courant. Ce checkpoint réutilise Film::frame avec une vraie capture CDP pour conserver le dernier état, même si le retour est plus rapide qu’un nouvel événement screencast. Dernière image relue : outil de délégation, édition du rapport, A17, source et conclusion visibles dans le fil. L’image initiale peut précéder le rendu de la page ; elle n’est pas présentée comme une image de résultat.

Trace.json conserve le reçu, les admissions, sources résolues, événements de fabriques, journaux de tâche, requêtes SSE, retour enfant, texte visible et fichier résultant. Le champ historique actual_model_calls=false y signifie aucun modèle réel/payant ; six générations de doubles ont effectivement joué. Le parent a3appels d’outil et le retour enfant trace read_file : chemin nécessaire en4outils, découverte list_files facultative omise comme dans la preuve précédente. Aucun nombre d’appels n’est imposé à la future passe réelle.

## Refus prouvés et rouge préalable

Rouge b9ca47df84 :1FAIL/0ignored,0.09s, validation-rpw53t3m. Le chat reçoit un modèle différent du modèle déclaré, et sa fonction est effectivement appelée une fois. Le compteur1 figure dans la première cause conservée ; ce n’est pas un échec de transport.

Sur le montage gardé :

- Client de chat inattendu : refus d’identité avant sa fonction,0callback.
- Client nommé inattendu : même refus,0callback ; l’assertion distingue ce refus d’un simple blocage capture.
- Modèle, fournisseur/protocole, adresse ou nom de source nommé modifié :4refus avant connexion,0appel de la fabrique interne. Le cas provider=vertex est refusé sans authentification ni lecture d’identifiants.
- Capture non prête avec sources/clients corrects : les deux fabriques réelles de l’hôte privé refusent generate,0callback parent et0requête HTTP enfant.
- delivery-analyst ou large redirigé vers le modèle auxiliaire pourtant autorisé :2refus du prévol,0appel de fabrique, avant lancement de tâche.

Premier vert4966123b98 :5PASS/0ignored,5.68s, validation-zr7wa2gh. Le renforcement fd06aa1219 ajoute la sélection effective large et son témoin de mauvaise affectation, puis rejoue ces6tests. Les refus unitaires avant lancement n’ont pas de film de tâche ; leurs JSON et journaux sont conservés. Le parcours admis complet est filmé. Aucune preuve précédente n’est effacée.

## Preuves et reprise

Sous `~/.cache/rag3weaver-build/`, copies PC/tablette identiques en taille/SHA, sans écrasement ; SHA256 de proof-manifest.json :

| Dossier | Fichiers / SHA256 du manifeste |
|---|---|
| banc-team-factories-red-20261202-b9ca47df84 |4fichiers / cbd79cebd7a6f55ed0979df1fb6fe30ce07b6b603c2cc43d5922f300233ebe18 |
| banc-team-factories-green-20261202-4966123b98 |68fichiers / ee20d3c57d35afd1e350d6d354c54fb377dd569d8e45df293c4d41776e89a3b8 |
| banc-team-factories-final-20261202-fd06aa1219 |355fichiers,14 041 883octets / 6d0c5f4d89bff00211a691d3c19b8ea14fe51b0cfb91dd964677c260e758a298 |

Dans le dossier final : trace.json, les cinq JSON de refus, guarded-film/frames-* avec reçu/admissions/JPEG, film `guarded-film/2026-12-02-231139-IDE_two_agents_with_guarded_model_factories-fd06aa1219.webm`, run.sh/run.log/lib-pin.txt et verdict public. Dérivé de vérification sur tablette : verification-summary.json, SHA256 b0973e1a8f0ceb41c2cbf48e4274440cd111bb3cc42e2e0cd1479b5513f67d2c ; il n’est pas inclus dans le manifeste des fichiers PC.

Worktrees tablette/PC : `~/git_workspaces/banc/02-12-2026-equipe-ide-deux-agents`, branche poussée `banc/02-12-2026-equipe-ide-deux-agents`. Source exécutée fd06aa1219 ; target PC réutilisé `~/.cache/rag3weaver-build/target-banc/02-12-2026-equipe`. PosteCPU/32G, portée commune, aucun GPU ni service modifié. Qualification ciblée, pas de F8 complète ni d’atterrissage revendiqué. Ne pas rejouer ce vert sans modification ou question nouvelle.

Suite avant Vertex : intégrer et qualifier le raccord B2 ainsi que le cumul10USD/jour, et conserver les fabriques protégées lors du remplacement des doubles par les clients réels. Le rapport Archi05 a été relu au commit fe73f991e8f2d2a56c574866b8beb082d7c92075 : interface B2 indépendante qualifiée sur ef64dae3dd84ca81d297cefe6424559f34871335 (42/42,18B2+24Ledger,0ignored ; checks tests sansfeatures/daemon verts), sans raccord provider qualifié. Scope.reserve doit remplacer la réservation ordinaire du même MeteredLlm, pas s’empiler avec elle. Aucun import de ce lot dans le montage ici. Au nouveau relevé luciepc, ed-daily-cap et witness-hosts-close-2 restent en file. L’autorisation autonome de Lucie est acquise, mais le prévol réel reste incomplet.

## Actualisation du3décembre : cumul indépendant

La dépendance ed-daily-cap a atterri75c2e02387. Le [rapport de cumul quotidien](../03-12-2026/01-cumul-quotidien-sur-registre-de-demo.md) qualifie sur5560e1f4e9 les tentatives/hôtes/processus partageant un registre synthétique, identités d’acteurs, refus avant appel et reste dérivé du Ledger. B2/provider reste une qualification distincte, aucun Vertex dans cette étape.
