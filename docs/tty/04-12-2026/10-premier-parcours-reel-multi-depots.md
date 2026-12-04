# Premier parcours réel TTY personnel depuis la racine multi-dépôts

## Verdict

Vrai rag3weaver-tty sur **lucie-tablette**, depuis ~/git_workspaces/sairen,
modèle personnel ChatGPT gpt-6.2-sol via relais SSH sur luciepc. Une demande utilisateur
réelle,14événements LlmCall,7run_command/3edit_plan/1list_worktrees/3step_done.
Un SEUL fetch refs/heads/release : échec de résolution du nom d'hôte SSH dans
l'outil. Aucun SHA distant établi, donc aucune consultation/création d'index,
vue/worktree release, recherche ou ouverture d'un passage de code. Pas de fallback
HEAD/origin-release en cache. Pas d'autre commande shell après le fetch échoué.
**Parcours métier bloqué, pas de succès produit revendiqué.**

Cause fine NON établie : erreur Could not resolve hostname conservée dans la trace
native privée ; elle ne prouve pas une panne DNS globale de la tablette et peut
relever de la configuration SSH ou de son accès sous les gardes. Aucun nouveau
fetch, contournement du bac, ouverture de clés ou réparation de configuration.

## Prévol et provenance

La première consigne PC a été corrigée par Lucie : aucune commande sur les dépôts
Sairen de luciepc, aucune génération sur sa copie. Seuls binaires/aides/configurations
rag3weaver expurgées y avaient été inspectés. L'exécutable TTY seul contournait le
profil : la vraie commande Fish délègue à ~/.local/libexec/ruche-tty-personnel.
Pointeur C7/passation2f4d49dd863d16a96820daa554af9a551eb8f818 vérifié.

Depuis la racine tablette : rag3weaver-tty --verifier-chatgpt, rc0 sans demande ni
modèle, accord-forfait préexistant. Aucun nouvel OAuth ni jeton exposé ; pas de repli
Vertex. Le modèle sélectionné avant l'essai réel est compatible/OpenAI/gpt-6.2-sol,
fallback refuse. Hôte dédié tablette127.0.0.1:41187, PID2240326, hors7991 et hors
hôte partagé7970. Lancement par la fonction Fish sous poste cpu, plafond mémoire32GiB.
Le catalogue backend lu avant modèle offre notamment run_command/list_files,
list_worktrees/attach_worktree/open_branch/search_code ; ce relevé n'est pas
confondu avec l'offre finale au modèle. Les vrais appels observés plus haut prouvent
les outils effectivement utilisés, pas les routes d'index/recherche non jouées.
Tunnels d'embeddings installés joignables en boucle locale, aucun calcul lancé.

## Capture et traces avant génération

Premier essai de capture de fenêtre Konsole X11 sur Wayland refusé : BadMatch /
Permission denied. Le conteneur527octets est invalide malgré rc0 de la commande ;
ffprobe n'y trouve pas d'image. Refus et traces conservés, aucune génération à ce
stade. Fenêtre et première session dédiées fermées. Aucune vidéo lourde sur tablette.

C7 autorise ensuite son remplacement qualifié : tmux dédié sur tablette, miroir SSH
lecture seule dans un écran Xvnc privé sur luciepc, Xauthority privée, pas d'écoute
TCP/RFB publique, Alacritty en rendu logiciel. Un client de commande distinct reste
sur tablette ; le miroir n'est pas rendu inscriptible. Film PC1920×1080/10images-s,
images décodées du film inspectées AVANT le premier appel réel (bannière sans modèle).
Fenêtre privée ajustée à l'écran complet, bureau personnel jamais enregistré.
Trace PTY et journal TTY transmis directement sur PC ; un FIFO privé léger fait le
relais du journal, pas un fichier de trace lourd tablette. Capture active vérifiée
avant l'envoi de l'unique demande réelle. Le film final est valide :1754,1s,
608850937octets. Il comprend une longue préparation sans modèle, puis l'essai.
L'image finale est archivée ; aucune conclusion n'est déduite d'un OCR.

La demande donne À L'AGENT de découvrir les dépôts en métadonnées puis server,
vérifier le remote sans exposer de secrets, fetch release fraîche avant toute
réutilisation/indexation, isoler le SHA et citer depuis le parent. Aucun URL,
nom d'hôte professionnel, SHA métier, corpus ou clé de Lucie dans ce rapport/Git.
Métadonnées de contrôle HEAD/branche/état suivi avant/après conservées privées :
strictement identiques. Une URL distante unique a été contrôlée sans publier sa
valeur ; aucune donnée de code métier n'a été ouverte, aucun push effectué.
Pas de lancement des autres dépôts, ni promesse d'inventaire exhaustif.

## Relances de conclusion : observation distincte

Après l'unique échec fetch, trois pas ratés se terminent automatiquement par des
step_done succeeded:false ; les deux derniers n'appellent aucun autre outil.
Les trois runs natifs et14LlmCall sont conservés. Le motif final officiel est :
«3pas de suite sans élément réussi : je m'arrête, le plan dit où j'en suis».
Le modèle reformule sa conclusion dans des générations distinctes ; ne pas
confondre cela avec deux affichages d'un texte unique ou attribuer ce résultat au
correctif TTY isolé09cf, non installé pour cet essai. Rattachement séparé au ticket
2026-12-04-la-conclusion-du-tour-se-repete-dans-le-tty.md ; aucun diff runtime ici.

## Fermeture et suite

Fin running=false vérifiée, une demande et un ended dans la boîte courante. Ctrl-C
puis fermeture normale Ctrl-D du TTY, sortie du lanceur/relai/hôte dédiés ; PID hôte,
FIFO reader, serveur tmux, Xvnc, miroir et enregistreur contrôlés fermés. Film flushé
par SIGINT du seul enregistreur avant fermeture de l'affichage. Aucun service partagé
arrêté ou reconfiguré. Données de profil/app jetable conservées, checkouts inchangés.

Avant tout autre modèle : contrôle SSH synthétique sur luciepc demandé ensuite par
C7. Aucun remote Sairen ni fichier SSH privé à toucher pour ce contrôle. Il devra
distinguer l'expansion alias/HostName et la configuration/HOME sous le vrai run_command,
sans changer de bac. Ce rapport est publié avant ce nouveau contrôle.

## Preuves privées et branche

Travail documentaire uniquement sur luciepc :
/home/lucied/git_workspaces/tty/04-12-2026-multi-repo-preflight,
branche codex/tty-multi-repo-preflight-04dec. Le ticket est repris de sa branche
orchestration autoritative, puis complété ici sans écraser ses consignes.

Preuves privées PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-multi-repo-preflight/
(fish-verifier.log, première capture invalide+ffprobe, tty-real-r2.raw/journal,
server-{before,after}-private.json, catalogue avant modèle, snapshot tâche courante,
native-current-task/*.json.zst + décodages, compteurs, index SHA).
Film privé : /home/lucied/.cache/rag3weaver-build/tty-sairen-live-gh4taocx/live.mkv,
avec métadonnées et images décodées dans ce même dossier. Aucune preuve brute,
vidéo, source professionnelle ou secret ajouté à Git. Pas de build de développement
sur tablette, déploiement, nouvelle OAuth ou relance modèle après le blocage.
