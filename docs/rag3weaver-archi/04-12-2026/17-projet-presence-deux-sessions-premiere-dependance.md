# Projet et présence : premier témoin publié, dépendance de build

## Mandat et sources

Ticket existant orchestration
2026-12-04-travailler-a-deux-agents-depuis-une-racine-multi-depots,
version **c21cb3b5a26e01b99fe7465cf679dfa4f13d8201** ;
rapport Mémoire055d3b6157 relu, ses doubles/imports conservés séparément.
TTY reste seul propriétaire du vrai lancement tablette ; aucune donnée
Sairen, profil personnel ou registre de pairs réel consulté ici.

Branche `codex/archi-project-presence-witness-04dec`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-project-presence-witness`.
Basec21cb3b5a2, témoin prépublié288d7a6eff, oracle par session précisé puis
prépublié **7b1f3f5992eb47ea8227a4ddd98285e195f12cf8** avant essai.
Seuls module cfgtest, déclaration projects_tests et ticket changés.
Aucun runtime/publicAPI/UI/import mémoire modifié. TTY a confirmé absence
de verrou ; ED informé de la seule déclaration de test.

## Contrats existants relus (RO, pas des succès du témoin)

- projects.rs : projects.json déclare id/name/repos/backends. Une même
 racine/repo peut figurer dans deux projets ; déclaration != droits.
 projects() expose les projets résolus sur les backends ouverts.
- set_task_project(parent,task,project) résout un projet connu et persiste
 Tache.project. Sans sélection, project_of_task retombe sur le projet
 implicite du repo, pas sur un choix entre projets déclarés.
- TTY main : dossier courant→folder_repository→resoudre/open_folder ;
 conversation nouvelle/reprise/nommée. La requête ordinaire à
 POST/ide/teammate/mailbox transmet backend/task/kind/text/gate, pas project.
 Depot du client contient id/manifest/repo/branch, pas association projet.
 Aucun choix projet ordinaire trouvé dans ces chemins.
- La route hôte accepte project connu et appelle set_task_project ;
 actuellement cet appel intervient APRÈS post_to_teammate, qui peut lancer
 l'équipier. Réserve d'ordre à éprouver, pas cause dynamique attribuée ici.
- Tache.agent_key persistée, nom d'affichage, identité de session et adresse
 de boîte sont distincts. TeammateFiles.key=parent/task ; le dépôt se fait
 par l'API mailbox avec backend/task, pas par le seul nom de l'agent.
- send_to_session est conditionné à Step.pair ; pair utilise nom/adresseUDS
 d'un registre de sessions, sans preuve de filtrage projet dans ce contrat.
 Une seule tâche tenue par ce pair par hôte ; ce n'est pas un annuaire de
 membres autorisés du projet. Aucune activation ni lecture du registre réel.

projects.rs et tty/main.rs ont été comparés entrec21 et la branche de départ
de la revue : blobs identiques. Une absence dans un gabarit ou un relevé RO
ne vaut pas capture du catalogue réellement proposé au modèle. Ce dernier
reste à obtenir par le témoin natif, bloqué avant lancement ci-dessous.

## Témoin prêt mais NON EXÉCUTÉ

Fixture : racine horsGit avec2enfantsGit synthétiques ; projects.json existant
déclare aurora-fixture et borealis-fixture, tous deux membres de la même
racine et repo-a. Pas de champ root nouveau, pas de nouvelle API.

Deux vrais processus TTY --plain sont prévus avec daemon.json privé, noms
de conversations explicites ordinary-a/b, même cwd, sans --repo ni projet
injecté. Ce n'est pas le test d'un lancement sans nom de conversation ni
d'une collision d'horloge. Hôte réel jetable, registre de pairs explicitement
privé, Callback local observant GenOptions.tools/frontières et ne simulant
ni choix de projet, ni présence, ni livraison.

Une troisième tâche de contrôle doit vérifier set_task_project seulement
après observationA/B, sans lui faire réussir les sessions par injection.
Premier oracle : chaque session reçoit une résolution/proposition des deux
projets déclarés, plutôt qu'une association implicite silencieuse.
Pairs visibles, adresses, réception/accusé et isolation restent des étapes
distinctes, pas des conséquences d'un catalogue de projets.

## Premier refus réel : garde metadata avant buildTTY

Recette sous posteCPU32G/timeout1200/confineur1100, targetArchi unique,j8,
SDK2589c50f, d'abord :

```sh
bash scripts/cargo_magasin.sh build --manifest-path tty/Cargo.toml --bin rag3weaver-tty --features vue --locked --offline -j8
```

Le garde refuse lors de cargo metadata dans tty :

```text
error: failed to download `crossterm_winapi v0.9.1`
attempting to make an HTTP request, but --offline was specified
```

**Dépendance précise** : archive/résolution Cargo absente du cache sous la
restriction --offline choisie par la recette de ce témoin. Cette restriction
n'était pas une nouvelle politique imposée par Lucie et ne prouve ni un
défaut du TTY ni une incapacité de sa plateforme. Le garde refuse avant le
build du binaire ; aucun paquet n'a été récupéré, aucune relance effectuée.

Confineur `validation-eg8si436` : **ROUGE,code2,restes[],nettoyé=true**.
ZÉRO juge exécuté : ne pas annoncer0/1 de test.
Aucun client, hôte de fixture ou Callback lancé ; aucune empreinte de
binaire produite, aucun evidence-7b1f.json attendu du témoin. Le journal
de build et le reçu du garde sont les preuves de cette première tentative.
Arrêt immédiat au premier rouge ; pas de diagnostic produit confirmé.

## Preuves et reprise

Dossier PC `/home/lucied/.cache/rag3weaver-build/archi-project-presence-20261204/`.

- run-7b1f.sh, pilote figé et propre ; source-7b1f.json ;
- run-7b1f.log SHA256
 `f5c481c5c8814d77b3fe337446450ccdf64702c5be6c6e97205959b0facb73a0` ;
- build-tty-7b1f.log SHA256
 `b3c4bc9ea9d922d920bae8a4e7e8aefa02d9eaef2f2df14456d63d660db90ec5` ;
- manifeste8pièces manifest-7b1f.json SHA256
 `a4caeb7f72fc5d0aa890a1bf10c8b541e48633ebf484fec67ea71e94254532ae`.

Aucun job actif ; worktree propre et preuves conservés. Première action
utile : rendre disponible la dépendance de lockfile par le chemin habituel
Cargo, puis reprendre la recette sur une tête/commande figée. La présente
tentative ne justifie pas une nouvelle API ni un correctif projet.

## État des maillons

- **Bloquant pour exécuter ce témoin** : résolution Cargo offline ci-dessus.
- **Non bloquant pour préparer le contrat** : API projets/association relues ;
 lien racine→choix→session et moment de publication à coordonner avecTTY/ED.
- **NON ATTEINTS** : deux démarrages ordinaires effectifs, choix de projet,
 catalogue final, identité/visibilité des pairs, adresse, envoi et réception
 réelle à la frontière du modèle. La mémoire reste chez son porteur.

Aucune donnée professionnelle, génération réelle, UI, file ou déploiement.
