# t0w3r v1 : le plan court du premier produit montrable

2 décembre 2026, session t0w3r-main. Demandé par c7 : ce que fait t0w3r v1, ce qui existe déjà dans rag3weaver, ce
qui manque, les lots avec leurs témoins, et les garde-fous. À lire avant : la vision
`extension/rag3weaver/visions/2026-11-30-les-couches-de-produits-et-les-formules.md` (t0w3r, le « redis à nous », les
secrets), la graine t0w3r de `extension/rag3weaver/visions/graines.csv`, la maquette
https://claude.ai/artifact/BqRmGojuV5igGmu8EFev7F (accueil, console), et l'étude des outils établis de t0w3r-2,
[`00-l-etude.md`](00-l-etude.md), d'où viennent les constats sur Kamal, CapRover, Railway et Scaleway cités ici.

**Révisé le même jour** par [`02-la-phase-0-nous-d-abord.md`](02-la-phase-0-nous-d-abord.md) : une phase 0 passe avant
T0, où t0w3r tient d'abord notre propre infrastructure (systemd `--user` à luciepc), puis la machine d'un client.

## Ce que fait t0w3r v1

Une seule histoire, jouée de bout en bout devant quelqu'un :

1. **Un dépôt avec un Dockerfile**, et une machine du client joignable par SSH avec Docker. Pas de compte cloud à
   brancher : c'est la cible la plus simple et la plus crédible (conclusion de `00-l-etude.md`, à la manière de
   Kamal, MIT).
2. **L'agent déclare l'environnement** : un fichier lisible (services, image, ports, route, variables par nom,
   secrets par référence, volumes), proposé par l'agent et montré avant d'être retenu.
3. **Le plan, joué à vide** : l'agent relève l'état réel de la machine (lecture seule), le compare à la déclaration,
   et rend un plan qui dit ce qui sera créé, changé, arrêté (image : digest ancien → neuf ; ports ; route ; variables
   par nom ; secrets par référence et version), **ce qui ne sera pas touché** (volumes, bases), et le point de retour
   gardé. Kamal ne montre rien de tel avant un `deploy` (`00-l-etude.md`) : c'est notre premier écart.
4. **Une carte d'accord** montre ce plan ; un « oui » humain l'applique. Rien d'autre ne l'applique.
5. **Le déploiement**, puis la santé : le service répond-il, et est-ce bien lui ?
6. **L'historique** de chaque changement (qui l'a demandé, quel agent, quel plan, quel accord, quel résultat), et **le
   retour en arrière** vers n'importe quelle version gardée : image, configuration et version des secrets ensemble,
   par un nouveau plan joué à vide et la même carte. Les données ne reviennent pas, et le plan le dit. Kamal ne
   revient que sur l'image, CapRover ne restaure pas les variables (`00-l-etude.md`) : c'est notre second écart.

La console de la maquette (environnements, « Ask the tower », plan, historique, « Roll back here ») est l'écran de
cette histoire. Hors v1 : les bases gérées, les aperçus par branche, plusieurs machines, compose, les fournisseurs
cloud, le « redis à nous », le coffre complet, le journal d'événements durable.

## Ce qui existe dans rag3weaver (relevé du 2 décembre, master `671c8319c8`)

Chemins relatifs à `extension/rag3weaver/`.

| Brique | État | Où | Ce que t0w3r en prend |
|---|---|---|---|
| Graphes déclarés, réactions, outils | existe | `src/backend.rs` (`BackendManifest`), `src/dataflow/runtime.rs`, `src/dataflow/reactor.rs` | t0w3r est un gabarit de backend et des graphes, pas un programme à part |
| Jeu à vide des graphes | existe | `src/dataflow/node_registry.rs` (`DryRun`), `src/dataflow/would_node.rs`, outil `run_graph` (`dry_run`) | chaque nœud t0w3r déclare sa nature ; le relevé est `Play`, l'application `Effect` |
| Porte des commandes, cartes d'accord, juge | existe (v1) | `src/commande.rs` (`Garde`, argv sans shell, bac à sable), `src/daemon_host/gate.rs`, `src/daemon_host/card.rs` | l'application passe par la garde et une carte ; un « oui » non humain n'accorde rien (témoin `human_yes_only.rs`) |
| Exécution distante par SSH | partiel | `src/model_source/activation.rs` (`ssh <hôte> systemd-run`, tunnel) | le modèle d'un appel SSH testé ; aucun nœud Docker n'existe |
| Sonde d'un service | existe | `src/serveur.rs` (`Sonde`, `Etat` : il répond et se nomme) | la santé après déploiement |
| Registre des dépenses | existe | `src/usage_ledger.rs`, coût par tâche (`src/daemon_host/journal.rs`) | « ce que ce changement a coûté à planifier » de la maquette |
| Masquage de secrets | partiel | `src/script/secrets.rs` (motifs déclarés), refus d'afficher un fichier secret (`src/commande.rs`) | la base ; manque le masquage d'une valeur connue par fenêtres |
| Trace | partiel | journal des runs (`src/daemon_host/journal_des_runs.rs`), boîte de la tâche, journal de l'hôte | la trace de chaque plan et de chaque application |
| Retour en arrière | partiel | `Node::undo` (écritures en base), migrations réversibles, instantanés de fichiers | rien pour une action externe : à faire |
| Rendez-vous déclarés | absent | vision `visions/2026-11-30-le-travail-en-flux-les-rendez-vous-declares.md`, en cours ailleurs | hors v1 (rapport de nuit, mises à jour planifiées) |
| Coffre, références `secret://`, injection | absent | marqué ○ dans la vision des couches | une v1 minimale ici (lot T6) |
| IDE : cartes, DAG, propositions | partiel | `ui/ide/src/views/TaskReview.tsx` (`ApprovalCards`), `views/Dag.tsx`, `views/Propositions.tsx` | la console s'y ajoute ; aucune vue de plan, d'environnement ni d'historique |

## Ce qui manque

- une **déclaration d'environnement** et son lecteur ;
- le **relevé de l'état réel** d'une machine par SSH, en lecture seule ;
- le **calcul du plan** (déclaré contre observé) et sa forme lisible ;
- l'**application** d'un plan par SSH et Docker, sous carte, et le refus d'un plan périmé ;
- les **versions gardées** (image épinglée, configuration, versions des secrets) et le **retour en arrière** ;
- des **secrets** utilisés sans être vus : références, injection au déploiement, masquage d'une valeur connue ;
- la **console** : environnements, plan, historique, retour ;
- un **banc** : une machine cible jetable pour les témoins.

## Les lots et leurs témoins

Chaque lot porte ses témoins, vus rouges avant le correctif puis verts ; les noms sont indicatifs, la suite où ils
vivent se décide au lot. Les e2e portent `#[ignore]` et leur garde de capacité (Docker et sshd présents).

| Lot | Ce qu'il livre | Témoins |
|---|---|---|
| **T0** le banc | une cible jetable : un conteneur avec sshd et Docker (ou une VM locale), une clé de test, monté et retiré par le témoin | `the_target_answers_ssh_and_docker_and_is_torn_down` |
| **T1** la déclaration | `templates/t0w3r/environment.json` : schéma (service, Dockerfile ou image, ports, route, variables, secrets par référence, volumes, hôte), lecteur qui dit ce qui manque | `an_environment_loads_and_names_what_it_lacks`, `a_secret_value_in_the_declaration_is_refused` |
| **T2** le relevé | nœud `ObserveHostNode` (`DryRun::Play`) : `docker inspect` / `docker ps` par SSH → état observé typé ; aucune écriture | `the_observation_of_an_empty_host_is_empty`, `the_observation_reads_image_digest_ports_and_env_names`, `the_observation_never_reads_a_secret_value` |
| **T3** le plan | `PlanEnvironmentNode` : fonction pure (déclaré, observé) → plan ; création, changement, arrêt, ce qui n'est pas touché, point de retour ; empreinte de l'état observé | `a_new_service_is_planned_as_created`, `an_image_change_shows_old_and_new_digest`, `the_plan_says_the_volumes_it_leaves`, `nothing_to_do_is_said` |
| **T3b** les règles du plan | des règles déclarées pour les agents, jugées sur le plan avant toute carte : refuser (supprimer un volume, ouvrir un port non déclaré) ou avertir (à la manière des politiques de Spacelift) | `a_plan_that_deletes_a_volume_is_refused_before_any_card`, `a_warning_rule_is_shown_on_the_card` |
| **T4** l'application | `ApplyPlanNode` (`Effect("deploy")`) : construit l'image, la pousse ou la charge, relance le service ; passe par `Garde`, classe `deploy` qui ouvre toujours une carte ; **la carte porte l'empreinte du plan joué à vide** et l'application refuse un plan dont l'empreinte ou celle de l'état observé ne correspond plus (le plan sauvé de Terraform, le `check-index` de Nomad, l'« undiverged » d'Atlantis : `00-l-etude.md`, « Ce que t0w3r reprend ») | `an_applied_plan_runs_the_new_image`, `a_refused_card_applies_nothing`, `a_stale_plan_is_refused_and_replanned`, `a_yes_that_is_not_human_applies_nothing` |
| **T5** l'historique et le retour | chaque application écrit une version (digest épinglé, jamais élagué tant qu'elle est gardée ; configuration ; versions des secrets) ; la santé par `Sonde` ; un retour est un plan vers une version gardée, joué à vide et accordé ; santé ratée → plan de retour vers la dernière version saine, proposé sur une carte (l'`auto_revert` de Nomad, sans accord, reste une règle à déclarer plus tard : question 4) | `each_apply_leaves_a_version`, `rollback_restores_image_config_and_secret_versions`, `a_failed_health_check_proposes_the_way_back`, `the_rollback_plan_says_data_does_not_come_back` |
| **T6** les secrets, minimum | références `secret://<projet>/<env>/<nom>` ; valeurs saisies par la personne hors conversation, gardées chiffrées sur la machine de l'hôte, versionnées ; injectées au déploiement par fichier d'env distant ; masquage par fenêtres de `k` caractères d'une valeur connue (règle de la vision) | `an_agent_sees_only_the_reference`, `a_fragment_of_a_known_secret_is_masked_and_said`, `a_secret_is_injected_without_passing_through_the_image` |
| **T7** la console | dans l'IDE : environnements et services, plan joué à vide (appel de `run_graph`), carte, historique avec « revenir ici » ; routes `/ide/t0w3r/*` | témoins de routes côté hôte, puis parcours essayé dans le navigateur |
| **T8** la démo | e2e de bout en bout sur le banc : Dockerfile → déclaration → plan → carte → déploiement → santé → historique → mauvaise version → retour | `e2e_t0w3r_demo` (`#[ignore]`) |

Ordre : T0 → T1 → T2 → T3 → T3b (le plan est montrable seul, sans rien appliquer) → T4 → T5 → T6 → T7 → T8. T3 est le
premier jalon à montrer : « voici ce que la tour ferait, et ce qu'elle ne touchera pas ».

## Les garde-fous

Toucher l'infrastructure d'un client demande une confiance élevée. En v1 :

- **rien ne s'applique sans plan lu et accord** : chaque application et chaque retour passe par une carte qui porte le
  plan entier ; seul un « oui » humain l'accorde (règle existante). Le mode auto ne couvre jamais la classe `deploy`
  en v1, même avec un juge servi ;
- **un plan périmé est refusé** : l'application revérifie l'empreinte de l'état observé ; si la machine a changé
  depuis le plan, elle s'arrête et rejoue le plan ;
- **les données ne sont jamais touchées** : aucun volume ni base supprimé ou recréé par t0w3r v1 ; une commande qui
  le ferait est refusée par la garde, et le plan dit ce qu'il laisse ;
- **les agents ne voient jamais une valeur de secret** : des références seulement, et chaque sortie rendue à l'agent
  est relue et masquée ;
- **hôtes accordés** : t0w3r ne parle qu'aux machines déclarées et accordées par la personne, comme les racines
  accordées ; un utilisateur dédié du groupe `docker` plutôt que `root` (Kamal est en `root` par défaut) ;
- **tout est tracé** : qui a demandé, quel agent, quel plan, quelle carte, quelle citation humaine, quel résultat,
  dans le journal des runs et la boîte de la tâche ;
- **le coût** de chaque plan (les appels de modèles) est au registre des dépenses, signé par tâche.

## Questions pour Lucie

1. **Le dépôt de t0w3r** : c7 le demande. Mon avis : les lots T1 à T6 sont des nœuds et un gabarit de rag3weaver ;
   ils vivent dans rag3weaver tant que rag3weaver n'est pas sorti du dépôt. Le dépôt de t0w3r porte la console, la
   page d'accueil et la démo.
2. **Kamal comme dépendance ou comme référence** : je propose la référence seulement (Ruby, en `root`, sans plan), avec
   notre propre appel SSH et Docker en Rust par la garde. Pour un déploiement sans coupure, `kamal-proxy` (MIT, un
   binaire Go) pourrait servir tel quel derrière la route : à décider au lot T4. Ne dépendant pas de Kamal, nous
   n'avons pas à vérifier ce que `kamal rollback` remet (`00-l-etude.md`, « Ce qui reste à vérifier ») : notre retour
   en arrière se prouve par ses propres témoins (T5).
3. **La machine de la démo** : un conteneur jetable suffit aux témoins ; pour montrer, une vraie petite VM (chez
   Scaleway ou à luciepc) rend la démo plus parlante.
4. **Le retour automatique sur échec de santé** : en v1, il est proposé sur une carte, comme tout le reste. Faut-il
   permettre, par une règle déclarée, de revenir sans accord à la dernière version saine (l'`auto_revert` de Nomad) ?
   C'est un retour vers un état déjà accordé ; je le propose pour après la démo, éteint par défaut.

## Accord avec t0w3r-2

t0w3r-2 tient l'étude (`00-l-etude.md`, branche `t0w3r/02-12-2026-etude`) ; ce plan la cite pour la cible, la forme
du plan et le retour en arrière. Si l'étude complète déplace une conclusion, ce plan se corrige dans une page suivante.
