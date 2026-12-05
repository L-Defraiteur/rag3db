# Vue de PR partagée : premier passage arrêté à la compilation

## Résultat du 5 décembre

**Bloquant pour la qualification : harnais non compilé.** Source exacte publiée
`5ac1c30c03176d94b55b39923bc4f12c15e02e9d`, branche
`codex/recherche-pr-view-sharing-05dec`. Un seul passage sous poste sur luciepc,
retour Cargo 101. Trois diagnostics E0283 concernent la même expression de
`shared_pr_view_tests.rs:20` : `with_tool_calls(vec![("views".into(),"{}".into())])`.
La signature attend deux `impl Into<String>` ; les conversions explicites sans
cible rendent l'inférence ambiguë. Diagnostic de harnais, aucune conclusion
sur un défaut produit à partir de ce rouge. Correction minimale possible :
passer directement les deux chaînes ; NON appliquée, aucun rejeu.

Aucun ELF de ce témoin, aucun test exécuté, aucun catalogue observé, aucune
vue créée par ce passage. Le premier maillon fonctionnel n'est pas encore
mesuré. Ni la découverte, ni les droits de lecture, ni la réutilisation, ni la
restriction base/tête aux lignes modifiées ne sont qualifiés.

## Réemploi étudié et relais architecture

Les outils `views/use_view/open_view/close_view` sont exposés par le client MCP
(`daemon_client::outils_des_vues`). Leur présence dans ce client ne prouve pas
leur présence dans les outils offerts au modèle natif. Le témoin prépublié
capture ce dernier catalogue ; le contrôle HTTP reste séparé et n'est pas
injecté au modèle. Le diff de vue existant vise le non-poussé, pas une garantie
de restriction de recherche aux lignes modifiées entre deux SHAs arbitraires.
Une vue entière et un masque de diff sont deux objets distincts.

Pour C7 → Archi : coordonner le catalogue commun après observation effective.
Aucun changement runtime, catalogue ou registre n'a été fait ici. Les droits,
le projet et l'ensemble des vues de B sont des prérequis synthétiques explicites,
pas une preuve de leur attribution automatique. Le marqueur hors diff est
prévu dans la fixture mais son exclusion n'a pas été jouée.

## Reprendre

PC : `/home/lucied/git_workspaces/recherche/05-12-2026-pr-view-sharing`.
Ticket : `docs/recherche/tickets/2026-12-05-reutiliser-une-vue-de-pr-depuis-le-parent-et-restreindre-au-diff.md`.
Preuves privées PC :
`/home/lucied/.cache/rag3weaver-build/recherche/pr-view-sharing-20261205-15`.
Conserver `run/cargo.jsonl`, `compile.stderr`, `qualification.log`,
`returncode.txt`, contrôles de source et manifeste ; `test.log` et
`observed.json` absents puisque compilation refusée. Ancien ELF qualifié
préservé séparément et référencé dans `prior-elf-preserved.json`.

Première action utile : correction du seul typage du harnais, puis nouveau
passage explicitement autorisé ; aucun vert antérieur transféré. Aucun accès
GitHub, Sairen, fournisseur, déploiement ou file. Aucun correctif produit.

## Reprise autorisée : premier résultat natif, arrêt avant la vue de A

Correction de harnais publiée et exécutée exactement sur
`cd5b5b667ed994047a235fbdba7019ba6ddc5d62` : seuls les deux `.into()`
de l'appel `with_tool_calls` sont supprimés. Aucun changement de critère ni
produit. Compilation réussie, puis une seule invocation du même témoin :
**0 vert / 1 rouge / 0 ignoré, 0,54 s**, retour 101.

**Bloquant pour qualification : second défaut de préparation du harnais.**
Ligne29, la copie des gabarits vers `fixture-source/templates` échoue car le
répertoire parent `fixture-source` n'existe pas. Le message brut de `cp` est
conservé. Le backend atelier synthétique s'est ouvert ; l'attache du dépôt et
la vue de A ne sont pas atteintes. Aucun `observed.json` n'a été produit,
aucun tour de B ni catalogue offert observé. Ni réutilisation ni recherche ni
filtre diff exécutés. Ce résultat ne démontre aucun défaut produit des vues.

Arrêt sans créer le parent ni rejouer. Prochaine correction minimale à
examiner : créer le dossier de préparation dans la fixture, sans changer
l'oracle. Le premier refus de compilation et son manifeste restent intacts ;
les nouvelles traces sont dans le sous-dossier privé `reprise/`, ELF copié
et haché compris. Aucun raccord commun manquant n'étant observé, rien n'est
attribué à Archi ; le point d'exposition MCP/natif reste une hypothèse source
à mesurer après préparation effective de A. Commande sous poste terminée,
aucun nouveau lancement.

## Seconde reprise autorisée : copie passée, manifeste fixture refusé

Source exacte `97a5bdb57bef555fcc518bfb6ebc2c93c786f83b` : seul ajout
`create_dir_all(templates.parent())` dans le dépôt jetable. Lecture préalable :
`builtin_templates::root` fournit une racine complète ; `code_tree::copy` fait
`cp -a source destination` et ne crée pas les parents. La destination absente
`fixture-source/templates` doit contenir `backends/code/backend.json`.
Ce montage est cohérent après création de son parent, sans copie imbriquée.

Compilation réussie puis une invocation : **0/1/0, 0,60 s**, rc101.
Premier refus à la ligne32, retour `attach_worktree` :
`invalid type: sequence, expected a map`. La copie et la préparation JSON ont
passé. La fixture impose `watches=[]`, tandis que le manifeste code livré
emploie un objet. Ce diagnostic vise le montage synthétique, pas une preuve
de défaut runtime ; aucune correction supplémentaire appliquée.

**Bloquant pour qualification** : avant ouverture de la vue de A. Aucun
`observed.json`, aucun catalogue offert à B, aucune réutilisation ou recherche,
aucun filtre diff observé. Pas de sollicitation Archi faute de raccord commun
manquant effectivement atteint. Arrêt sans rejeu. Bruts et copie ELF sous
`pr-view-sharing-20261205-15/reprise-parent/` sur PC ; deux premiers journaux
et leurs manifestes conservés séparément. Commande sous poste terminée.

## Reprise du manifeste complet : validation placée trop tôt

Source exacte `03c75792919ec334c389a7c7a47c12f757882201`. Correction
`watches={}` et ajout de `PreparedBackend::load(&source)` avant `add_files`.
Recoupement groupé des surcharges : `EmbeddingService` attend model String et
dimensions usize (fixture/8), `Modeles` accepte l'objet vide, `watches` est
`BTreeMap<String, WatchConfig>` donc objet vide, `SandboxConfig.network` est
booléen. La fixture conserve le reste du gabarit et ne lance pas de surveillance.
Le chargeur existant prépare et valide les descripteurs sans ouvrir de DB.

Compilation réussie ; **une invocation 0/1/0, 0,26 s, rc101**. Son premier
refus est précisément ce nouveau contrôle : la racine workspace relative du
gabarit source n'existe pas sous `fixture-source/templates/backends/code`.
**Bloquant harnais**, pas défaut produit démontré. Erreur de placement de la
validation : `code_tree::add_files_with_label` réécrit ensuite
`workspace.root` avec le dépôt canonique. Le source est un gabarit de départ,
pas encore le manifeste enregistré prêt à ouvrir. Le type watches a été
corrigé mais aucune réussite complète du chargeur n'est revendiquée.

Arrêt sans modification/rejeu. Première action utile : valider le manifeste
réel enregistré APRÈS `add_files`, AVANT `attach_worktree`, plutôt que créer
une racine artificielle pour faire passer le gabarit. L'oracle de catalogue
reste inchangé. Vue A, catalogue B, réutilisation et restriction diff non
atteints ; aucun manque commun observé à attribuer à Archi.

Traces privées PC et ELF copié : `pr-view-sharing-20261205-15/reprise-manifest/`.
Les trois journaux précédents sont conservés avec leurs anciens manifestes.
Commande terminée, aucun processus de témoin encore lancé ni nouveau run.
