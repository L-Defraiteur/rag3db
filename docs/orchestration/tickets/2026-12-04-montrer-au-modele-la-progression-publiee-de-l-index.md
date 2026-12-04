# Rendre au modèle la phase et les compteurs déjà publiés par le suivi de l’index

- **État** : ouvert
- **Famille** : produit
- **Gravité** : réponse incomplète et relances inutiles
- **Atteignable en service** : oui, par show_progress dans le terminal pendant une première indexation.
- **Touche rag3weaver** : oui, hôte de l’atelier et résultat texte.
- **Pour** : orchestration et architecture
- **Signalé par** : Lucie pendant la première indexation sur la tablette le 4 décembre.

L’extrait de l’agent répète que les compteurs ne sont pas disponibles. Le flux du même backend publie une phase vecteurs à 41816 sur 118974 tandis que le texte consulte l’état occupé du catalogue. Ce signal n’établit ni la disponibilité ni l’absence d’une génération de recherche. Le dernier compteur doit correspondre au suivi en cours du dépôt demandé et ne pas survivre à sa fin. Le test doit confronter le résultat de l’outil à la trame du flux.

Le témoin ciblé lit le même échantillon de la phase vecteurs dans le flux et dans le texte de l’outil (600/1000). Après le verdict, l’ancien compteur disparaît. Contrôle réussi sur branche. La notification qui ouvre un tour est suivie séparément au ticket Archi du 16 novembre.

## Identifier la source sur la carte d’index

La carte doit répondre à « quel dossier est indexé ? » dès son affichage et garder la même réponse après succès, fin partielle ou échec, y compris si on la rouvre. Afficher le chemin du dossier source effectivement indexé sur l’hôte, même pour une cible hors Git. Pour un worktree, montrer sa propre racine. Le chemin du manifeste, de la base et le dossier courant de l’agent ne remplacent pas cette information.

Si applicable, afficher le dépôt distant GitHub sous forme hôte/propriétaire/dépôt et la branche observée au lancement. Si HEAD est détachée, afficher le commit court connu. Pour un Git local sans distant, la branche reste utile ; pour un dossier non Git, le chemin suffit. Utiliser uniquement des métadonnées visibles dans la tâche, sans URL brute ni identifiant de connexion. Réemployer l’identité du catalogue et le libellé désambiguïsé du reçu. Conserver cette identité pour l’exécution affichée même si le worktree change ensuite de branche. La progression et le verdict évoluent indépendamment de cet en-tête.

À la lecture du code, carte_si_avance compose actuellement un titre dépôt/branche ; le chemin racine et l’identité distante ne sont pas des champs du reçu de carte. Témoin demandé dans l’interface effective : depuis un dossier parent, distinguer deux worktrees homonymes, lire la racine source et les informations Git au démarrage puis après verdict et réouverture ; couvrir un dossier hors Git, un distant absent, HEAD détachée et l’absence de secrets. Vérifier la parité IDE/TTY là où la carte est rendue. Qualification visuelle à faire.

## Voir et piloter la surveillance des fichiers

La carte du dossier présente séparément la progression du premier index et l’état effectif de la surveillance des changements. Un index terminé reste consultable quand la surveillance est en pause et peut être périmé. Ne jamais déduire « active » de la seule présence de watches dans le manifeste. Si l’hôte ne confirme pas l’état, l’indiquer. Pour une source qui ne peut pas être surveillée, indiquer « non applicable ».

Prévoir sur la carte et dans les outils proposés à l’agent la lecture de cet état et les actions « Activer la surveillance » et « Mettre en pause ». Employer le même contrôle hôte sur la cible autorisée, identifiée par son handle. La simple découverte d’une cible n’autorise pas à piloter son observateur. Si plusieurs tâches partagent le même observateur, expliciter la portée de l’action avant tout arrêt qui les affecterait. Mettre la surveillance en pause ne ferme pas la tâche, ne supprime pas l’index et n’annule pas une indexation déjà engagée.

Recette sur un worktree jetable : vérifier qu’une modification externe y devient cherchable sous surveillance, suspendre, vérifier que les données déjà publiées restent interrogeables et que le changement suivant n’est pas repris par l’observateur, puis réactiver et vérifier le rattrapage. Comparer les retours des outils et les états de la carte, pendant l’indexation et après son verdict. Aucun changement de surveillance demandé sur un dépôt de travail de Lucie.

## Un bouton de carte comme raccourci d’une action déclarée

Proposition de Lucie : la carte peut offrir à l’agent un raccourci vers une opération hôte existante. Exemple de signature à éprouver : call_shortcut(handle, parameters?). La déclaration précise le libellé, l’effet, les paramètres déjà liés, le schéma des entrées restantes et les acteurs auxquels l’action est offerte. L’hôte émet la référence opaque pour la tâche et la cible. Le modèle reçoit le descripteur dans son résultat d’outil, même sans interface graphique ; l’IDE ou le TTY peut présenter la même action comme un bouton. Aucun sélecteur DOM ni clic simulé nécessaire.

Pour « Mettre en pause la surveillance de server (1) », la cible et l’état souhaité sont déjà liés. L’appel sans paramètres suffit. Pour une action paramétrable, seuls les arguments libres déclarés sont acceptés ; le client ne peut pas substituer une autre cible. Résultat attendu : reçu de l’opération et état effectif actualisé sur la carte. Un second appel ne doit jamais inverser l’effet du premier.

Le raccourci passe par l’outil et les contrôles d’autorisation de l’acteur au moment de l’appel. Un bouton d’approbation réservé à l’utilisateur ne peut pas donner à l’agent le moyen de s’auto-approuver. Un handle étranger, révoqué ou périmé ne produit aucun effet. Garder la distinction entre handle de recherche (désigne la cible) et handle de raccourci (désigne une action liée). Le nom de l’API reste une proposition.

Premier témoin sur dossier jetable : comparer sur deux états initiaux identiques le clic humain puis, séparément, l’appel du modèle sans navigateur. Vérifier la même opération et le même état final, la conservation de l’identité de l’acteur dans la trace, le refus d’un paramètre de substitution et l’absence d’auto-approbation. À qualifier avant de généraliser aux autres cartes.

### Prise ED — identité visuelle et recensement surveillance

Branche PC codex/ed-index-card-identity-04dec, base master d5beef3300. [Rapport ED 17](../../everything-declarative/04-12-2026/17-contrat-carte-index-et-temoin-prepare.md). Reçu actuel vérifié : pas de racine ni identité Git distante ; rendu IDE dépend uniquement du titre. Nouveau témoin visuel isolé préparé, NON déclaré/compilé/joué, aucun correctif. Identité/handle et instantané de lancement à arrêter avec Recherche (résolution) et Archi (suiveur) avant diff partagé ; projection TTY à coordonner avec son propriétaire. Surveillance recensée côté Backend/WatchHandle/index_states ; pas d'activation déduite des déclarations et pas de capacité publique autorisée de pause établie par cette RO. Aucun observateur, fournisseur, accès Sairen ou service lancé. La qualification de rendu et la matrice demandée restent ouvertes.

### Déclaration du témoin visuel ED avant premier run

Suite autorisée : déclaration de worktrees_index_card_identity_tests, sans nouvelle API d'identité ni correctif UI. Fixture pré-enregistrée sur racine factice uniquement pour épingler son fournisseur d'embarquement synthétique sur loopback ; double scripté pour toute génération et refus des modèles nommés. watches est vide dans cette copie, aucun observateur réel. Barrière bornée de vecteurs pour juger la vraie carte pendant un index effectif, puis verdict/relecture si le premier juge passe. Reçu chat et DOM archivés avant assertion. Test, montage et budget à publier avant exécution sous poste ; arrêt au premier rouge. Aucun contrat showMenu/call_shortcut requis pour cette preuve.

### Premier run visuel ED — arrêt sur montage avant juge d'identité

Source09cc46423b : 0/1/0/97,41s, scope validation-wnip77q2 ROUGE101/restes[]/nettoyé. Carte absente après attach_worktree60591ms ; juge racine, verdict et réouverture NON ATTEINTS. Barrière synthétique60s posée sans noter le débit de fixture : elle retient aussi la sonde synchrone avant lancement. Diagnostic recoupé avec index_nodes et le témoin natif existant qui note ce débit avant attach. Aucun correctif/rejeu après rouge ; pas de défaut de champ prouvé par cette passe. [Rapport ED18](../../everything-declarative/04-12-2026/18-premier-rouge-visuel-carte-index.md), preuves19f/5945650B PC/manifeste031cb210…72d95, film et piles conservés. Proposition de correction locale seulement : même préparation de débit factice, sans élargir délais ni toucher suiveur/observateurs. Recherche/Archi gardent contrat d'identité et suivi ; aucun champ JSON nouveau décidé ici.

### Reprise autorisée du seul montage de débit

Après diagnostic7267110266 : noter le débit factice dans le catalogue du backend pré-enregistré avant attach, puis refermer ce backend comme le témoin natif existant pour que le vrai premier index soit lancé à l'attache. Aucun délai, juge, suiveur, observateur, carte ou fournisseur changé. Source du harnais à figer/pousser, une seule nouvelle exécution sous poste, film et reçu conservés s'il est atteint ; arrêt au premier nouveau rouge.

### Rouge visuel d'identité acquis après seule réparation du harnais

Source9c9da952b320ed2e292e2ceb4c635ed18e863a6f : préparation débit factice + fermeture avant attach comme le témoin existant, aucun délai/runtime/observateur changé. Une passe sous poste : **0/1/0,4,05s**, carte effective `index rag3db-essai · essai0 %vecteurs 0 % (0/400 morceaux)` sans racine `/tmp/.tmpjfTB5l/rag3db-essai`. Reçu chat réel conservé : kind/manifest/repo/sujets/titre seulement, pas de champ source ; manifest pointe sous config et ne remplace pas la racine. [Rapport ED19](../../everything-declarative/04-12-2026/19-racine-absente-de-la-carte-index-en-cours.md). Scope validation-3xcy8hr1 ROUGE101/restes[]/nettoyé, film et reçu PC, manifeste18f/584151B SHAa39af29e…4aafc0. **Arrêt au premier nouveau rouge, aucun correctif ni autre passe.** À coordonner avec Recherche : identité canonique/libellé/handle à porter dans le reçu commun ; Archi garde le suiveur inchangé. Fin/relecture et autres cas restent non joués.

### RO ED du reçu canonique Recherche, avant accord de raccord

[Rapport ED20](../../everything-declarative/04-12-2026/20-reemploi-du-recu-canonique-pour-la-carte.md) : pins3996612449/68069fef79 relus, produitb5b19ed340 NON ancêtre de notre base. Réemploi proposé de target_receipt : label/root/context.target/git, index séparé. Aucun doublon Git/public_remote ; réserve SCP reste Recherche. Accord publié du point/fichiers non encore observé : pas de composition/runtime/essai. C7 peut relayer les réservations précises ; reste à convenir l'instantané unique et sa réutilisation par les cartes show_progress après changement de branche. Suiveur Archi et TTY intacts ; rouge visuel e5efa72a38 conservé, pas F9/dépôt/Sairen.

### Témoin Archi d'origine persistée — avant première exécution

Reprise C7, PC seulement. Branche `codex/archi-index-origin-witness-04dec`,
WT `/home/lucied/git_workspaces/archi/04-12-2026-index-origin-witness`.
Base docs12ed776a49/produitRechercheed118b2c7f, sans union99aed ni importUI.
Recherche confirme la déclaration dans worktrees.rs::tests libre ; elle garde
la projection canonique target_identity en préparation. Archi ajoute seulement
un module de témoin et sa déclaration cfgtest, aucun runtime.

Vrai attach_worktree sur15petits.rs : index retenu dans embedder local sousA,
checkout+commitvideB (mêmesoctets), show_progress pendant index, vraie fin puis
fermeture backend/hôte et nouvel hôte sur mêmes données, réouverture/show_progress.
Collecte brute de chaque étape AVANT première assertion de contrat, pas de
recalcul Git côté carte. OracleGit externe A/B pour comparaison seulement.
Le champ index_origin doit porter execution_id et origineA inchangés ; ancien
reçu sans capture exige inconnu explicite, pas substitution de HEADB.
Premier invariant jugé : une nouvelle exécution acceptée transporte une origine
capturée. Un échec là laissera les assertions suivantes NON ATTEINTES même si
leurs bruts ont été conservés. Aucun modèle (factoryrefuse), UI, userdataset,
file ou service public. Prépublication puis un seul exact sous verrou ; arrêt
au premier rouge, aucune correction dans ce lot de témoin.

### Premier rouge d'origine persistée acquis

Exécutéc39159adaa(témoin6c6df5abec/base12ed776a49/produited118),
**0/1/0,4,65s**,validation-k23y39wvROUGE101/restes[]/nettoyé.
Séquencecollectéeavantassert : attacheA, indexréelretenu, HEADBcommitvide,
show_progressB, finindexok15/15(suiveurditbrancheA), fermeture backend/hôte
puis nouvelhôte/réouverture/show_progressB.
**Premier invariant manquant : aucun index_origin sur le nouveau reçu accepté.**
Assertions execution_id/persistanceA NON ATTEINTES ; brutmontretitreA→B et
absence d'inconnu explicite au reçu relu. Ancienreçu complet nonqualifié.
Aucun runtime, composition, UI, fournisseur ou rejeu.
[RapportArchi13](../../rag3weaver-archi/04-12-2026/13-temoin-origine-index-persistee.md).

### Raccord hôte d'origine — publication avant exercice

Branche codex/archi-index-origin-runtime-04dec, WT PC
/home/lucied/git_workspaces/archi/04-12-2026-index-origin-runtime.
ParentRecherchecc36b06e88, projectiond433b7aa9c ancêtre vérifié ; ancienparent
c391 commun12ed776a49. Témoinc391 importé strictement identique.
99aed n'est PAS sur ce parent, aucun vert ni code de réveil implicitement
composé ; nouveau champHosted indépendant, raccord99aed à préserver en union.
Recherche garde projection/résolution/public_remote ; ED prévenu du petit point
hôte carte_si_avance pour emprunt du champ, aucune UI changée.

Captureavantb.callindex depuis source normale du backend, racine canonique
recoupée au manifeste ; target_identity réutilisée sans second parseur Git.
Après journal accepté : execution_id dérivé de manifeste/journal, capsule
atomique interne index-origin.json, marqueur premier-index inchangé.
Lecture corrélée journal/manifeste/backend/racine, sans création ni Git ;
absence/invalide=>index_originnull et libelléexplicite. show_progress rend
le reçu d'origine connu même après fin/réouverture ; pas de repliHEADcourant.
Carte et texte d'attache empruntent cette capture, progression/verdict la
transportent avec execution_id. Aucun commit observé déclaré commit des octets
indexés. Échec de conservation journalisé et origine retirée, pas de stale
reçu projeté dans le processus. Coupure/crash/IO/vues alternatives non qualifiés
par le témoin natifA/B ; ne pas déduire une garantie de source figée.
Publication avant un seul exercicec391, arrêt au premier nouveau rouge ;
aucune composition UI, provider, Sairen, fusion, file ou déploiement.

### Composition explicite ED de la projection seule

Nouvelle branche codex/ed-index-card-origin-04dec sur hôte081015af755722403c50ae5291f8ce839624f11e ; cc36b06e88 et d433b7aa9c ancêtres vérifiés, union réveil99aed absente. Témoin9c9da952b3 repris octet pour octet, ancien rouge/films intacts. Aucun calcul Git, backend, suiveur ou capteur ajouté : projection de ui.index_origin, absence explicite et événements filtrés par execution_id. Le repli Rag global n'est pas une preuve de verdict pour une exécution donnée ; aucun tel repli sur cette carte. Bundle depuis sources réunies, puis exact visuel unique sous poste, reçu/DOM/film avant assertion ; arrêt au premier nouveau rouge. Pas F9/file/déploiement.

### Projection ED composée sur hôte0810 — premier nouveau rouge conservé

Sourceef8d8e1ebdc0218d0ced58ec1ba4f163b6f4cd38, codex/ed-index-card-origin-04dec : parent081015af, cc36/d433 ancêtres, sans99aed ; témoin9c9da byteidentique, production Rust/suiveur inchangés. Reçu index_origin projeté et hooks filtrés par execution_id ; bundle rebâti. Exact visuel unique **0/1/0,11,29s** : racine visible désormais, label canonique code-rag3db-essai et branche essai reçue séparément. Échec suivant sur ancien juge titre qui exige rag3db-essai · essai d'un tenant. [Rapport ED21](../../everything-declarative/04-12-2026/21-projection-origine-recue-et-refus-du-titre-historique.md), film/reçu/DOM22f PC SHA06593539…0628b. **Arrêt sans modification du juge ni rejeu** ; fin/réouverture et multi-exécution non atteintes. Scope validation-yaqu9705 ROUGE101/restes[]/nettoyé. Aucun F9/file/déploiement/Sairen. Verdict corrélé après rechargement reste à établir, pas de repli sur Rag global.

### Reprise autorisée du seul oracle de titre

Après968ebc88e7 : sélectionner la même carte par le repo et l'execution_id du reçu, comparer intégralement le label canonique dans son en-tête et la branche observée dans son champ sémantique. Pas deux contains permissifs. Produit, racine, prédicats/délais de fin et rechargement inchangés. Instrumentation de preuves par étape seulement ; une passe exacte après gel/push et arrêt au premier nouveau rouge. Aucun repli global, F9/file/modèle réel/déploiement.

### Oracle sémantique ED corrigé seul — rouge de verdict au rechargement

Source7bf427369aee70bae62f12f301de08a59e623ca7, produit/bundleef8d inchangés : égalités complètes label et branche dans la carte liée au même repo/execution_id ; racine/fin/rechargement inchangés. Une passe exacte **0/1/0,28,90s**. Identité/racine passent ; fin corrélée fini/terminé atteinte. Après rechargement, même origine et même execution_id mais état en-attente, pas de verdict terminal corrélé : juge de relecture rouge. [Rapport ED22](../../everything-declarative/04-12-2026/22-identite-et-fin-correlees-puis-verdict-perdu-au-rechargement.md), reçus/DOM de chaque étape et film PC, 23f/2268052B SHA26fdbb2c…c1700. Scope validation-1ewybodk ROUGE101/restes[]/nettoyé. Arrêt sans correctif/rejeu ; pas de repli Rag global, F9/file/modèle réel/déploiement. À coordonner hôte/UI : source de réhydratation du verdict pour cette exécution, distincte de l'origine persistée déjà acquise.

### Reprise ED22 — replay HTTP borné par abonnement partagé

Base neuve69628845f3, ancien rouge conservé. Source hôte/API/suiveur inchangés. Couture prévue : un contrôleur de fins en mémoire du SharedWorker (même abstraction pour le repli sans worker), une seule relecture transitoire /ide/flux?sujets=repos&depuis=0 à la demande ; fusion des terminaux par backend/execution_id avec le direct. Fermeture après chevauchement confirmé par les battements des deux abonnements, borne35s et pas de reconnexion de cette lecture. Pas de flux permanent par carte ni polling. Les pages neuves demandent l'instantané du worker, pas le dernier verdict global. Lacune/epoch renouvelé/absence de fin : historique inconnu explicite, jamais fini par Rag. Source publiée avant même exact navigateur, premier nouveau rouge arrêté. Pas F9/file/déploiement.

### ED22 nominal vert avec mémoire du worker et replay HTTP borné

Source27242e440cd72c39c0894fcc195a126ab4966e9b sur branche neuve codex/ed-index-terminal-replay-04dec, Rust/témoin7bf identiques746entrées. Même exact navigateur **1/0/0,9,96s** : identité puis fin corrélée et verdict retrouvé après rechargement, même execution_id. Contrôleur partagé en mémoire, une relecture HTTP repos/depuis0 transitoire≤35s sans retry/per-card permanent, inconnu explicite hors terminal correspondant, aucun Rag global/API/suiveur/stockage durable. [Rapport ED23](../../everything-declarative/04-12-2026/23-verdict-retrouve-par-le-flux-partage-borne.md), preuves26f/1016527B PC SHA1302540d…8d6feb, scope validation-ptuq0y1o VERT0/restes[]/nettoyé. Rouge ED22 intact. Pas F9/file/déploiement.

**Réserve RO ouverte :** compteur liveBeats conservé à travers les reconnexions du direct ; un ancien compteur ne prouve pas l'inscription de la nouvelle connexion lors de la fermeture du replay. Contrôle de la remise de cache avant nouvelle trame host/epoch également non joué. Cas nominal stable seul qualifié ; coupure/epoch/lacune/fallback/multi-exécution navigateur NON JOUÉS. Témoin de transport à préparer avant garantie générale sans trou ni dépôt ; aucun correctif/test ajouté dans ce tour de revue. Pas de preuve de replay HTTP à froid déduite d'une restitution qui peut venir de la mémoire du worker.
