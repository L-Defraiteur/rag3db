# Premier témoin du choix de projet TTY — 5 décembre

## Verdict : refus de prévol, aucun verdict produit

Source du harnais **0928d604d191280c4addbdb77447d6097b90dce4**, branche
codex/tty-project-choice-synthetic-05dec, directement sur produit
e4ec99625e3250f863192fa2f38313690c894c61.
Une seule tentative de préparation, arrêt AU PREMIER ROUGE.
**Aucun test natif exécuté, aucun client TTY, hôte de fixture ou modèle démarré.**

La recette a donné au build --manifest-path tty/Cargo.toml le target hôte
de CE worktree, dont .arbre-du-target porte la crate racine :
/home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated/extension/rag3weaver.
Le build TTY attend une provenance finissant par /tty. garde_target refuse
donc AVANT Cargo/compiler le client. Le target n’a pas été réaffecté ;
aucune empreinte effacée, aucun contournement RAG3WEAVER_TARGET_REPRENDRE.

C’est une erreur de RECETTE TTY, pas un défaut de e4ec ou preuve d’absence du
choix interactif. Le build a rc1 ; confinement validation-iv9tvvxy ROUGE.
Le premier témoin séquentiel ancien d’Archi et son HTTP31b5 ne sont pas
substitués à la passe manquante. Aucun vert distant transféré.

## Montage publié, non encore exécuté

Un module privé projects_tests/tty_project_choice.rs et sa déclaration,
aucun diff produit/client/hôte partagé. Un seul TTY RICHE sous PTY local,
pas --plain, dans une racine synthétique sans dépôt professionnel.
Deux projets déclarés dans projects.json : Aurora fixture et Borealis fixture,
tous deux liés à la même racine. Endpoint/token de fixture privés seulement ;
aucun --repo ni champ projet dans la demande, aucun set_task_project du juge.

Le double doit recevoir le contexte hôte puis proposer les libellés réellement
reçus, sans sélectionner automatiquement. Après fin de cette présentation,
le pilote saisit «Je choisis le projet Borealis fixture.» via le PTY, comme une
réponse utilisateur ordinaire. Le double observe cette réponse ; il n’invente
pas un succès d’affectation ni une API non offerte.
Le juge compare le registre natif à ce choix et conserve offre/boîte/terminal.

Ce montage commence par les maillons démarrage→contexte→réponse ordinaire→choix
persisté. Si la sélection manque, arrêt AVANT reprise ; il ne prétend pas avoir
déjà qualifié la survie à la reprise. Le contrôle passif prévoit un refus du
verdict produit si un outil projet existe mais n’est pas utilisé par le double :
cette situation demanderait d’adapter le témoin, pas d’accuser le runtime.
Aucune de ces branches n’a été atteinte dans la passe présente.

Le PTY et son HOME/XDG de fixture sont privés. Les gardes de terminaison des
enfants et du serveur sont dans le harnais ; aucune nouvelle ACL ni politique.
Le choix interactif reste distinct du HTTP31b5 qui fournit project au lancement.

## Coordination et séparation

Archi a confirmé la recette bfdf2fe6e1 séquentielle (deux clients --plain),
qui n’est PAS incluse dans e4ec ; son HTTP31b5 sur e4ec est qualifié.
Il ne change aucun client et porte une autre passe concurrente indépendante.
TTY ne pose aucun verrou sur projects.rs ni montage de teammate.rs.
Le delta de ce lot est exclusivement test-only et nouveau fichier privé.

Le contrôle de conclusion d6473a2b74 reste sur sa branche personnelle séparée :
pas de cherry-pick, de requalification ni d’amalgame avec ce refus de prévol.
Aucun travail Sairen/tablette, modèle réel, paiement, fetch ou service externe.

## Preuves et reprise bornée

WorktreePC : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Target hôte conservé :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Cargo.lock privé ancien et target TTY historique non touchés.
Poste cpu, mémoire32GiB, jobs8, plafond annoncé32GiB ; disque disponible147GiB
au prévol. Bibliothèque native2589c50f… épinglée, sous-module82df8c08f inchangé.
Aucun build de développement/tablette ni archive lourde.

Preuves privéesPC : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-choice
source.txt, build-tty-r1.log/rc, verdict confinement et preflight-summary.json.
Manifest proof-sha256.txt SHA256 : **0affceed865b6fcf2707c67232f2635c4706dd898bcd6b2b5b7b57b0620472cb**.
Aucun processus de fixture actif ; la garde a nettoyé ses descendants.

Première action utile à la reprise : donner au build client un target TTY NEUF
avec provenance /tty, distinct du target hôte et de l’ancien target TTY.
Ne pas effacer/réaffecter les targets existants. Puis, seulement si le build
passe, lancer une unique passe ciblée du témoin sur CE binaire dont le SHA
sera conservé. Arrêter au premier nouveau rouge ; ne pas revendiquer reprise
ou choix tant que le maillon précédent n’a pas passé.

Ticket existant multi-dépôts actualisé ; aucun merge/enqueue/déploiement.
