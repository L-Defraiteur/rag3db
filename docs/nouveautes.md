# Nouveautés

- 3 décembre 2026 — **Un rendez-vous se décline par compte.** `per: "account"` avec `accounts` (`entity`, `id_field`,
  `timezone_field`, `filter`, `day_of_month_field`) : à chaque tick, une seule lecture des comptes que le `filter`
  admet, puis chaque compte a sa déclinaison, dans son fuseau (à défaut, l'ordre général, et le journal le dit) et à
  son jour du mois (un 31 tombe au dernier jour des mois courts). Chaque déclinaison a sa clé
  `schedule_last:<name>:<compte>`, son rattrapage et son « jamais deux à la fois » ; un compte neuf pose sa référence
  sans rattraper, un compte sorti du `filter` ne joue plus. Le graphe reçoit `account`, et `ScheduleFailed` le porte.
  Marche avec `at` comme avec `every` (un balayage horaire des comptes que le `filter` désigne).
- 5 décembre 2026 — **Une carte du code de rag3weaver.** `extension/rag3weaver/src/README.md` range les modules de `src/` par grande partie (le cœur, les flots, les backends déclarés, l'agent, l'hôte, l'IDE, l'ingestion, l'index du code, PostgreSQL, le GPU), dit en une phrase ce que fait chacun, et où vivent les tests et comment on les joue.
- 5 décembre 2026 — **Une table vide ne réserve plus 5 Mio de mémoire pour son index de clé primaire.** Chaque table de nœuds prenait 5,25 Mio dès sa création, et un backend vide de rag3weaver en crée onze ; son fichier gardait aussi environ 1 Mio de pages d'en-têtes inutiles par table. Une base de rag3weaver vide passe d'environ 79 Mio à quelques Mio pour ses index.
- 5 décembre 2026 — **Une base vide ouverte ne réserve plus en mémoire la file d'éviction de tout son tampon.** Elle prenait 1/512 de son tampon maximal dès l'ouverture : 150 Mio par base au défaut du moteur sur un poste de 96 Go, 16 Mio sous la règle de rag3weaver. Ces pages ne sont plus touchées avant d'être utilisées.
- 2 décembre 2026 — Comptes de produits : connexion OIDC déclarée avec PKCE, cookies de session opaques,
  révocation et backend `accounts` séparé par produit ; `signals: []` permet les entités persistantes sans index.
  Essais par faux fournisseur, sans clé réelle ni mise en ligne. Guide : `extension/rag3weaver/docs/product-accounts.md`.
- 5 décembre 2026 — **La question qu'un graphe te pose est dans « Depuis ta dernière visite ».** Quand un outil
  pose une question pendant une tâche (`AskNode`), elle apparaît dans le journal comme une question à répondre, liée à
  sa ligne dans le fil de la tâche, et reste parmi ce qui t'attend jusqu'à ce que tu y répondes.
- 5 décembre 2026 — **Un membre de l'équipe a ses bornes, appliquées.** Un agent qui ne délègue pas (`delegates`)
  se voit refuser un sous-tour, et le lit ; un tour au-delà de son `max_usd` (la somme des appels de son run, la même
  mécanique que le plafond d'essai) ou de son `timeout_s` s'arrête à l'appel suivant, en disant ce qu'il a dépensé.
  Deuxième lot (B2) de l'équipe.
- 3 décembre 2026 — **Retrouver un passage dans une sortie tronquée.** `search_in_files` cherche les poignées `output:` du chat ou de la tâche ; les passages gardent leurs lignes pour `read_result`. L’option `search` des autres outils cherche leur réponse entière avant la coupe, avec BM25 et le signal sparse configuré sous échéance/cache. Scope étranger et expiration restent des refus explicites.

- 2 décembre 2026 — **Une entité qui gagne le signal vectoriel embarque ses lignes d'avant.** Une mémoire dont les
  tours ont été écrits quand `Turn` ne déclarait que bm25, rouverte sous le gabarit qui déclare `vector`, retrouve ces
  tours par leur sens : leur dette d'embarquement est vue à l'enregistrement de l'entité, et la première recherche qui
  exige le dense la solde. Avant, elle restait en base sans que rien ne le dise.
- 3 décembre 2026 — **Un équipier de code délégué reçoit le catalogue autorisé de sa tâche.** Une liste omise
  hérite du catalogue réel ; `tools: []` n’offre rien. Rôle et liste explicite s’intersectent avec ce catalogue,
  sans nouvelles permissions. Le dry-run vérifie aussi les effets réels et refuse de jouer un port tools dynamique.

- 2 décembre 2026 — **Une question expirée sans réponse ni défaut est dite perdue.** Le minuteur d'`AskNode`
  conserve sa fin et sa raison ; `ListenNode.errors` la rend avec `kind: "lost"`, sans fabriquer de réponse.
  Une réponse tardive reste refusée. Le redémarrage et la reprise durable des runs restent un travail distinct.
- 2 décembre 2026 — **Un champ `money` conserve ses unités mineures exactes.** Il déclare une devise et une échelle
  (exposant ISO par défaut, au plus 9) ; sa valeur `{minor, currency}` se stocke en Struct avec un entier signé 64 bits.
  Une autre devise, un flottant ou une échelle dans la valeur sont refusés. Aucun change, arrondi ou changement
  d'échelle implicite ; les lecteurs de montants localisés restent une étape séparée.

- 2 décembre 2026 — **Une réponse HTTP ancienne ne réouvre pas une carte d'accord fermée.** Le fil d'une tâche
  écarte les lectures de boîte dépassées par une lecture plus récente, leurs erreurs comprises.
- 2 décembre 2026 — **rag3weaver passe à lucivy 4.6.0.** Un fragment qui n'a rien reçu n'écrit plus rien à un commit,
  `.managed.json` est durable une fois par commit, et l'écrivain recréé après un retour hérite du verrou : un retour
  après un commit en erreur ne bute plus sur un verrou hérité par un sous-processus. La garde d'ouverture lit la
  génération commise par l'appel public `tagged_generations_at`. Aller simple : un index touché par la 4.6 ne se
  rouvre plus en 4.5.
- 2 décembre 2026 — **Une équipe d'agents se déclare par rôles.** Un agent de `dataflow/agents.json` (ta copie en
  priorité) est un rôle : son modèle, son instruction, ses outils (rien d'autre ne lui est offert) et les nœuds que ses
  graphes peuvent jouer ; `AgentTurnNode(agent='analyste')` lui délègue un tour. Premier lot (B1) de l'équipe.
- 2 décembre 2026 — **Un gabarit livré `donnees`, pour un backend qu'un agent bâtit lui-même.** `create_backend
  {template: "donnees", name: "…"}` crée un backend vide dont l'agent écrit tout par ses propres graphes : lire et
  profiler un export, déclarer ses entités et ses relations, écrire ses tables, ingérer, répondre. Ses graphes
  (`run_graph`, `validate_graph`) peuvent utiliser les nœuds de lecture, de déclaration, d'ingestion et de requête, et il
  applique ses déclarations lui-même (`declarations: auto`).
- 2 décembre 2026 — **`glob` a le sens d'un glob, dit ses comptes d'abord, pagine, et lit sous une vue.** `*`
  reste dans un dossier et `**` les traverse : `*.rs` ne rend plus que les .rs de la racine (il les rendait à toute
  profondeur, au sens de .gitignore), `**/*.rs` descend, `src/*.toml` est ancré. `!motif` exclut au sens de .gitignore.
  Nouveaux : `patterns` (plusieurs motifs), `path` (le dossier de départ), `sort: mtime` (les plus récents d'abord),
  `case_insensitive`, `offset`. La première ligne résume (« 4 paths for `**/*.rs` · showing 2–3 of 4 · truncated — next:
  offset=3 ») ; un motif sans `**` qui ne trouve rien à la racine le dit (« 0 paths for `*.toml` at the root · 1 with
  `**/*.toml` »). Les backends de code ont leur `glob` (`tools/glob.mmd`), sur la source de fichiers comme list_files :
  sous une vue, il lit le worktree de la vue.
- 2 décembre 2026 — **Un backend joue des graphes selon un horaire déclaré.** `schedules` du manifeste : un nom, un
  outil (`graph`), `at: "HH:MM"` (avec `days_of_week`, `days_of_month`) ou `every: "30m"`, un fuseau (celui du
  rendez-vous, sinon `timezone` du backend, sinon celui de l'hôte), `params`, `catch_up` (`once` joue une fois pour
  tout le manqué, `skip` rien). La dernière occurrence est gardée au catalogue (`schedule_last:<name>`, en UTC) et
  survit à un arrêt ; un `at` qu'un changement d'heure saute ou double joue une fois ; une exécution qui tourne encore
  n'est pas relancée. Chaque exécution est un run en fond du registre, reçoit `scheduled_for` (et, au mensuel,
  `period_start`/`period_end` du mois prévu) ; un échec publie `ScheduleFailed` sur le bus. L'hôte ouvre un backend
  fermé pour un rendez-vous dû ; un backend ouvert en bibliothèque les joue par `Backend::mount_schedules()`.
- 2 décembre 2026 — **Une passe se fige sur un SHA, et rien ne dort en local.** Les témoins se poussent, le rouge se
  joue sur leur SHA, le correctif se pousse aussitôt, le vert se joue sur le SHA de la tête. Le nouvel outil
  `tools/poste/red-then-green.sh` le fait en un appel, et refuse un rouge de compilation, un témoin non joué et un nom
  de branche (procédure : `docs/procedures/push-d-un-lot.md`).

- 2 décembre 2026 — **Les témoins de l'équipier ferment leurs bases.** L'hôte d'un témoin se ferme quand le fil de son
  témoin se termine, même si la boucle de son équipier l'attend encore : plus de « Too many open files » sur la lib
  entière.
- 2 décembre 2026 — **Un équipier joue ses graphes sur un backend qu'il a créé, par son nom.** Dès que sa tâche a
  créé un backend (`create_backend`), `run_graph`, `validate_graph`, les vues de document, `read_result` et `declare`
  prennent un `backend` qui le nomme, et l'appel y est joué. Sa liste d'outils ne grossit pas à chaque backend : les mêmes
  outils, un argument de plus. Un nom que la tâche n'a pas créé est refusé, en citant ceux qu'elle a créés.
- 2 décembre 2026 — **`list_files` liste comme `ls`, dit ses comptes d'abord, et pagine.** Par défaut (`depth: 1`),
  les fichiers du dossier et ses sous-dossiers, chacun avec son nombre de fichiers ; `depth: n` descend de n niveaux,
  `depth: 0` donne tous les fichiers ; `offset` donne la page suivante. La première ligne résume, courte et stable :
  `30 files in 15 folders under `docs/` · depth 1: 15 folders and 0 files · showing 1–15 of 15`, et
  `· truncated — next: offset=N` quand la page ne va pas au bout ; en JSON, le même résumé est la première clé
  (`about`), avec `total`, `total_dirs`, `dirs` et `next_offset`. L'arbre de l'IDE lit les dossiers qu'elle rend.
- 2 décembre 2026 — **Aucune sortie d'outil ne se perd.** Une sortie plus longue que ce que lit l'agent (32 Kio pour
  le chat, le délestage d'un pas d'équipier au-delà de ~8 000 jetons) est gardée entière sur disque, dans le dossier de
  la tâche ou du chat, sous une poignée `output:task/…` ou `output:chat/…`. La coupe la nomme, avec la ligne suivante
  à lire, et `read_result(handle, offset, limit)` la lit par lignes (200 par défaut), même après un redémarrage de
  l'hôte, tant que dure `output_ttl_s` (7 jours, `dataflow/agent_results.json`). `run_command` rend jusqu'à 1 Mio par
  flux, pour que la règle voie la sortie entière ; `read_result` d'une valeur de graphe dit son unité (`chars`,
  `items`).
- 2 décembre 2026 — **« Qu'est-ce que je cuisine avec mon frigo ? » ne dit plus « il ne manque rien » à tort.** Les règles du frigo de la démo lisent l'expression la plus longue d'abord (« pommes de terre » n'est plus aussi « pomme »), comptent un ingrédient une fois (« ail » et « gousse d'ail »), distinguent les pâtes de la pâte à pizza, et disent manquante une ligne qu'elles ne reconnaissent pas (« 500 g d'épinards en branches ») au lieu de l'ignorer. Une seule table de synonymes, `demo-data/ingredient-synonyms.json`, sert au frigo comme au lien vers Open Food Facts ; le classement va du moins manquant au plus.
- 5 décembre 2026 — **Une base rouverte après un arrêt brutal rejoue son journal quatre fois plus vite sous un index
  vectoriel.** Une insertion sous l'index HNSW gardait l'état de lecture de chaque groupe de lignes qu'elle traversait au
  lieu de le reconstruire à chaque embarquement lu : le rejeu d'un journal de 12,9 Mo (3 000 morceaux) passe de 25 à
  7 minutes, avec les mêmes réponses au bit près. Le commit d'écritures sous l'index en profite aussi.

- 2 décembre 2026 — **Les clés de l'onglet `salissures` sont celles des règles de normalisation.** Le magasin et la conciergerie comptent `date_dmy`, `date_dmy_short`, `date_month_en`, `date_us`, et `ambiguous` pour une date lisible de deux façons (11/05/2026), comme `NormalizeTableNode` la compte ; le concessionnaire sépare `price_ht` (×1,2), `price_ttc_text` et `price_text`, `km_k` (×1 000) et `km_text`, `year_mec` et `month_year`. Plus de table de correspondance entre les classeurs et les règles.
- 2 décembre 2026 — **L'onglet `salissures` des classeurs de démo donne une clé stable à chaque sorte, et compte le texte mal encodé de la source.** Une colonne `clé` (`price_text`, `currency_glued`, `date_dd_mm_yy`, `mojibake`…) permet à un test de tenir une sorte quand son libellé français change ; les 143 annonces de voitures dont la version porte « Ã© » ou « Ã\xa0 » (UTF-8 relu en Latin-1, déjà dans le fichier de l'ADEME) sont comptées comme un manque d'origine.
- 2 décembre 2026 — **L'ouverture d'un backend dit ses étapes.** Le journal de l'hôte écrit chaque étape de l'ouverture
  avec sa durée (la base et la reprise du moteur, l'embarqueur, le schéma, le catalogue, les tables et index, les
  réactions), puis le total ; au-delà de `opening.warn_after_ms` du manifeste (10 000 par défaut), une ligne
  « [ouverture] LENTE » nomme l'étape la plus longue.
- 2 décembre 2026 — **Les images des recettes à citrouille de la démo sont regardées avant de servir.** Chaque image choisie par le script a été vue une à une : 36 gardées, 19 écartées (une étiquette de caisse de Panzerfaust, une gravure, la façade d'un bar…) ; une image que personne n'a regardée ne sert jamais (`demo-data/pumpkin-images-reviewed.json`). Une table de synonymes écrite à la main relie sucre, crème fraîche, bœuf et lardons à leur catégorie Open Food Facts : 81 % des ingrédients français trouvent la leur, contre 71 %.
- 2 décembre 2026 — **Les jeux de la démo « catalogue → site de recherche » se régénèrent à l'identique.** `extension/rag3weaver/demo-data/` porte les scripts, sans les données : un extrait d'Open Food Facts et d'Open Prices (2 196 produits, 8 requêtes de démo avec leur réponse attendue et leurs pièges), d'Inside Airbnb (2 096 annonces), des annonces de voitures inventées sur la base ADEME (2 000), 2 000 recettes de Wikibooks et Wikilivres reliées par Wikidata aux catégories d'Open Food Facts, et trois classeurs « sales » (magasin, conciergerie, concessionnaire). L'onglet `salissures` de chaque classeur compte désormais ce que montrent les cellules écrites : il annonçait « rayon abrégé : 0 » à côté de 2 196 rayons renommés ; `check_dirty_xlsx.py` le recompte. Les sources sont épinglées par URL et SHA-256 ; licences et attributions dans `demo-data/SOURCES.md`.
- 1er décembre 2026 — **Le rapport marche sur une installation neuve, et sur une longue journée.** Sans rôle `large`
  déclaré, il prend le modèle d'un dépôt ouvert et le dit ; sa réponse est bornée à 16 384 jetons, et il ne lit que les
  200 dernières lignes du journal (`max_lines` dans `ide/report.mmd`), les plus anciennes comptées.
- 2 décembre 2026 — **Une apostrophe dans le nom d'une table, d'une séquence ou d'un index vectoriel ne casse plus l'EXPORT, l'IMPORT ni l'index.** `CREATE_VECTOR_INDEX` sur une table nommée `it's` échouait, et une base dont une relation ou une séquence portait une apostrophe ne se réimportait pas.
- 1er décembre 2026 — **Chaque hôte a son registre de dépense.** L'hôte porte son registre (`with_ledger`), que ses
  tours rendent courant pour leurs appels de modèle ; le journal, le rapport, le plafond d'essai et la dépense d'une
  tâche le lisent. En service, c'est celui de l'utilisatrice ; deux hôtes de témoin ne voient plus leurs dépenses.
- 1er décembre 2026 — **Une macro dont un paramètre porte un nom entre accents graves s'appelle, s'exporte et se réimporte.** Un paramètre comme `` `a b` `` faisait échouer chaque appel de la macro (« Variable a b is not in scope »), puis son import.
- 1er décembre 2026 — **Une macro dont un paramètre porte un nom entre accents graves s'appelle, s'exporte et se réimporte.** Un paramètre comme `` `a b` `` faisait échouer chaque appel de la macro (« Variable a b is not in scope »), puis son import. `show_macros()` écrit désormais chaque paramètre entre accents graves, comme le nom de la macro.
- 1er décembre 2026 — **« Rien n'a été modifié » ne relance plus l'agent.** Un compte rendu qui nie un changement
  (« rien », « aucun », « pas », « no », « nothing »… dans la même proposition, mots déclarés dans
  `teammate/claims.json`) s'accorde avec un tour sans fichier changé ; seule une affirmation démentie relance.
- 2 décembre 2026 — **Une question se répond par l'outil `answer_question`.** Un appelant MCP l'a parmi les outils de
  l'hôte, et un coéquipier à chaque pas : `{handle, answer}` reprend l'appel et rend son résultat, ou sa question
  suivante, comme `POST /questions/answer`. Une poignée manquante est refusée en le disant.
- 2 décembre 2026 — **Le délai d'une question dépend de qui y répond, et la question le dit.** Sans délai déclaré, une
  question attend 15 minutes un agent ou un appelant MCP, et un jour une personne (la carte d'une tâche) : la table
  `templates/dataflow/questions.json` le déclare (`delay_s_by_recipient`, ta copie à sa place). Un `AskNode` peut donner
  le sien, `within='2h'` (90s, 15m, 2h, 1d), jamais plus d'un jour. La question rendue à l'appelant dit `within_s`, pour
  qu'il sache quand le défaut sera pris.
- 2 décembre 2026 — **La question d'un graphe rend la main à l'appelant.** Un outil dont le graphe pose une question
  (`AskNode`) ne bloque plus son appel jusqu'au délai : l'appel répond aussitôt `{status: "question", question, choices,
  handle}`, et le graphe attend. `POST /questions/answer {handle, answer}` donne la réponse : une réponse hors des choix
  est refusée avec leur liste, une poignée inconnue est refusée en la nommant, sinon le graphe reprend et l'appel rend
  son résultat, ou la question suivante.
- 2 décembre 2026 — **Une colonne hétéroclite est dite `mixed`, jamais forcée.** Le profil d'une colonne
  (`ProfileColumnsNode`) dit désormais son `type` et ses parts (`shares` : nombres, textes, vides…) sur toutes ses lignes ;
  le type est le genre qui couvre au moins 90 % des valeurs remplies (`templates/dataflow/profile_rules.json`, ta copie à
  sa place), sinon `mixed`. Un champ déclaré `kind: "mixed"` reste un texte : la carte du schéma le dit hétéroclite, et un
  filtre « moins de 15 000 » sur lui est refusé en le nommant.
- 1er décembre 2026 — **Une ingestion crée les liens par la clé de rapprochement.** Pour chaque relation déclarée avec
  une clé `match` (par exemple `vehicule.modele` → `modele.nom`), `IngestEntitiesNode` relie les fiches qu'il vient
  d'écrire à celles de l'autre entité, dans les deux sens : un véhicule à son modèle, et un modèle arrivé après aux
  véhicules qui l'attendaient. Jamais un lien inventé : une clé sans fiche en face ne relie rien, et le compte rendu
  (sortie `report`) dit les liens créés, les fiches non rapprochées et quelques-unes de leurs clés.
- 1er décembre 2026 — **Un fichier d'entité ou de relation modifié à la main évolue sans perte, lui aussi.** Au
  rechargement, chaque fichier `entities/` ou `relations/` changé est comparé à ce qui est en service par la règle
  d'évolution, avec le compte des fiches ou des liens : retirer un champ peuplé est refusé en le nommant, et l'ancien état
  reste en service ; ajouter un champ passe, et il est enregistré aussitôt.
- 1er décembre 2026 — **Un agent déclare une entité et une relation par un graphe.** `DeclareEntityNode` écrit
  `entities/<nom>.json` (son schéma en ligne sous `schemas/<nom>.json`) et enregistre l'entité aussitôt ;
  `DeclareRelationNode` écrit `relations/<nom>.json` et enregistre la relation. Une évolution avec perte sur une entité qui a
  des fiches, ou sur une relation qui a des liens, est refusée avec le compte ; à vide, le nœud dit ce qu'il aurait déclaré
  ou le refus qu'il aurait rencontré. Une entité ou une relation du manifeste n'est pas celle de l'agent. Après une
  déclaration, le backend relit ses déclarations : le graphe suivant connaît la nouvelle entité.
- 1er décembre 2026 — **Un commit étiqueté du plein texte qui échoue ramène l'index à la génération validée.** Quand
  l'écriture d'une génération du plein texte en fichiers échoue après le commit de ses fragments, l'index revient à la
  génération que la base a validée avant que l'erreur soit rendue, et l'erreur le dit ; une fermeture normale ne fait
  plus servir le document du commit raté. Si le retour est impossible, l'entité est rebâtie depuis ses lignes à
  l'ouverture suivante.
- 1er décembre 2026 — **Le surlignage creux attend le temps que le manifeste lui donne.** `highlights.sparse_timeout_ms`
  dit combien de temps le service creux a pour rendre ses positions avant que les morceaux se replient sur les mots de la
  requête (1000 ms par défaut, comme avant). Un service creux joint depuis une autre machine, par un tunnel, déclare un
  budget plus long ; le repli se dit toujours, avec le budget dépassé.
- 1er décembre 2026 — **Un agent joue une fois un graphe déclaré, par son nom.** `run_graph {graph: "<nom>"}` joue,
  pour de bon ou à vide, l'outil ou la réaction que le backend déclare, avec ses liaisons et les arguments donnés, sous les
  mêmes bornes qu'un graphe libre ; son déclencheur n'est ni branché ni activé, et une réaction lit ses événements sous
  un curseur à elle, sans vider celui de son déclencheur. La réponse le dit (`once: true`). Un nom inconnu est refusé avec
  la liste des graphes.
- 1er décembre 2026 — **Une relation se déclare dans son propre fichier, et évolue sans perte.** `relations/<nom>.json`
  déclare la relation `<nom>` : ses extrémités, sa cardinalité (`one-to-one`, `one-to-many`, `many-to-one`,
  `many-to-many`), ses propriétés et sa clé de rapprochement `match` (un champ de l'entité de départ, un champ de celle
  d'arrivée, vérifiés au chargement), par laquelle une ingestion liera les fiches. La description dit d'où vient chaque
  relation (`relation_sources`). `check_relation_evolution` laisse passer une propriété ajoutée, et refuse, dès que la
  relation a des liens, d'en changer les extrémités, la cardinalité ou la clé, ou d'en retirer une propriété.
- 1er décembre 2026 — **Une entité évolue sans perte.** `entity_evolution::check_evolution` compare la déclaration d'une
  entité avant et après : ajouter un champ ou élargir un vocabulaire passe et se dit ; retirer ou renommer un champ,
  changer son type, rétrécir ou fermer un vocabulaire, changer l'identité est refusé avec sa raison dès que l'entité a des
  fiches. Une entité vide peut changer en tout.
- 1er décembre 2026 — **Une entité se déclare dans son propre fichier.** `entities/<nom>.json`, à côté du manifeste,
  déclare l'entité `<nom>` dans la forme du manifeste, lue au chargement (les fichiers d'une proposition compris). La
  description du backend dit d'où vient chaque entité (`entity_sources` : `manifest` ou `entities/<nom>.json`), pour
  qu'un agent sache laquelle il peut faire évoluer. Un même nom aux deux endroits est refusé en les nommant ; un fichier
  illisible est refusé avec son chemin.
- 1er décembre 2026 — **Une tâche appartient à son projet.** Lancée depuis un projet (`project` dans `POST
  /ide/teammate/mailbox`, par son id ou son nom ; un projet inconnu est refusé avant rien d'écrit), elle le garde, et
  `/ide/etat` le dit avec elle (`tache.project`, `tache.project_name`) pour que le board range sa carte ; sinon, elle suit
  le projet implicite du dépôt qu'elle travaille. Un backend qu'elle crée se branche sur ce projet ; un projet implicite
  est alors déclaré, avec son dépôt.
- 1er décembre 2026 — **Le journal se lit comme une conversation.** Par défaut, `GET /ide/journal` ne garde que ce
  qui compte pour une personne : les demandes, les conclusions, les fins de tâche, les accords et les questions en
  attente, les notices qui lui sont adressées, les dépenses. Les lignes techniques de l'hôte viennent avec
  `?verbosity=verbose`. La règle est celle du fil, dans `teammate/thread.json`.
- 1er décembre 2026 — **Les projets se déclarent depuis l'accueil** : « Nouveau projet » crée un projet (un board, vide
  d'abord), « + ajouter un dépôt » y branche un dépôt que l'hôte connaît, et choisir le projet range le board sur ses
  dépôts. Un dépôt branché dans aucun projet reste un projet à lui seul. La déclaration vit dans ton `projects.json`.
- 1er décembre 2026 — **« Depuis ta dernière visite » est vraie** : la page lit le journal de l'hôte, ses lignes
  datées, chacune menant à son message dans le fil de la tâche, et le coût depuis la visite. « Marquer comme vu » note la
  visite ; « Générer un rapport » fait écrire par l'hôte un compte rendu de réunion en quatre sections, avec ses sources.
- 1er décembre 2026 — **Des projets, déclarés.** Un projet est un board où se branchent des dépôts et des backends, un
  même dépôt pouvant être branché dans plusieurs. Ils sont déclarés dans `<config>/projects.json` ; sans déclaration,
  chaque dépôt ouvert reste un projet implicite, comme avant. L'hôte les sert résolus (`GET /ide/projects`, l'id de
  chaque dépôt ouvert compris), et deux gestes les écrivent : `POST /ide/projects {id?, name}` crée un projet vide, un nom
  pris refusé en clair ; `POST /ide/projects/repo {project, path}` y branche un dépôt. Chaque changement se dit sur le flux.
- 1er décembre 2026 — **Un agent crée un backend depuis un gabarit.** L'outil `create_backend {template, name}` est offert
  à l'équipier à chaque pas, et servi par MCP comme outil de l'hôte : le backend est posé et servi aussitôt, un nom pris
  est refusé sans rien écraser. Une tâche en crée au plus trois (`templates/teammate/created_backends.json`, ta copie à sa
  place), le refus le dit ; chaque backend créé est une ligne de la boîte de la tâche, avec son chemin. Supprimer un
  backend n'est jamais un outil d'agent.
- 1er décembre 2026 — **Le filet ne bloque plus un dépôt déjà cassé.** Quand le contrôle d'un fichier (`cargo
  check`) échoue déjà avant l'écriture, le filet ne juge que les erreurs que l'écriture ajoute : une modification
  juste est gardée, une qui ajoute une erreur est annulée avec cette erreur seule, et l'agent l'apprend une fois. Un
  contrôle qui dépasse sa borne de temps n'annule plus rien : l'écriture reste, et le modèle lit « non conclu ».
- 1er décembre 2026 — **La boucle de l'équipier lit sa frontière, attend et se garde par trois fonctions.** Deuxième
  lot (G2) de la boucle en graphe : ce qu'elle lit dans la boîte avant un pas, son attente de la boîte et ses gardes
  d'avant le pas sont sortis de la boucle, sans changer de comportement ; ce sont les pièces que ses nœuds appelleront.
- 1er décembre 2026 — **Un graphe déclaré sait boucler, dans une borne.** `RepeatNode(graph=…, max=N)` rejoue un
  graphe cité tant qu'il rend `continue`, en lui passant son état d'une itération à la suivante ; à la borne, il
  s'arrête et le dit. C'est la boucle dont la boucle de l'équipier en graphe aura besoin (G1).
- 1er décembre 2026 — **L'état de la boucle de l'équipier tient en une valeur.** Premier lot (G0) de la boucle en
  graphe déclaré : les dix-neuf variables que les pas se passent deviennent un `LoopState`, qui traverse le JSON entier.
  Aucun comportement ne change ; c'est ce que le graphe passera d'une itération à la suivante.
- 1er décembre 2026 — **Un compte rendu démenti par les faits est relancé.** Quand l'agent écrit « test ajouté »
  ou « fichier modifié » alors que git ne voit aucun fichier changé dans le tour, l'hôte le relance une fois avec ce
  fait. Les formules d'un changement sont déclarées dans `teammate/claims.json`.
- 1er décembre 2026 — **Une grande photo est réduite, plus refusée.** Une image jointe au-delà des bornes de
  `teammate/images.json` (côté, pixels, octets) est réduite avec le filtre déclaré et réencodée ; le modèle lit ses
  deux tailles. Une photo HEIC est refusée avec son remède : l'exporter en JPEG.
- 30 novembre 2026 — **Une écriture se synchronise en une seule phase, quel que soit le nombre d'entités qu'elle
  touche.** Le plein texte en fichiers commet d'abord la génération de chaque index écrit, synchronise ensuite tous
  leurs fichiers ensemble, puis pose les marques ; une écriture sur cinq entités faisait cinq synchronisations à la
  suite. Une mort entre la synchronisation et les marques laisse, à la réouverture, chaque index avec ses lignes
  validées, sans rebâti.
- 1er décembre 2026 — **Une instance d'essai a son plafond.** Éteint par défaut : seule une instance dont la
  configuration porte `templates/billing/trial.json` (`{cap, currency, eur_per_usd, since}`) est en essai. Au-delà du
  plafond, le pas en cours finit, aucun autre ne part, et la tâche s'arrête sur « essai épuisé », dans les deux monnaies.
- 1er décembre 2026 — **On sait ce qu'a coûté chaque tâche.** Les appels de modèle d'une tâche sont signés de sa
  session (`teammate:<dépôt>/<tâche>`) et de son agent dans le registre de dépense ; la fin de la tâche dit ses appels
  et leur coût, et le journal range chaque dépense sous sa tâche, avec son lien.
- 30 novembre 2026 — **Le rapport depuis ta dernière visite** (`POST /ide/rapport`) : l'hôte compose le journal et
  joue le graphe déclaré `templates/ide/report.mmd` sur le rôle `large` ; il rend quatre sections dans leur ordre
  (« Ce qui avance », « Ce qui bloque », « Les décisions à prendre », « Les chiffres ») et leurs sources, chacune liée
  à une ligne du journal — une source que le journal n'a pas est écartée et comptée. Signé par l'agent du graphe, avec
  le modèle qui l'a écrit ; ta copie du graphe remplace la livrée.
- 30 novembre 2026 — **Un gros résultat ne revient jamais entier à un agent.** Au-delà de la taille que déclare
  `templates/dataflow/agent_results.json` (8 Kio par défaut, ta copie à sa place), une valeur rendue par `run_graph` ou
  `validate_graph` est remplacée par sa forme bornée : ce qu'elle est, un résumé (« liste : 2 000 éléments », « document :
  3 feuilles, 900 lignes »), ses premiers éléments et une poignée. L'outil `read_result` la parcourt par tranches bornées,
  en disant combien il en reste ; un document porte aussi sa source, pour les vues qui relisent le fichier.
- 30 novembre 2026 — **L'hôte crée un backend depuis un gabarit et le sert aussitôt.** `POST /backends/create
  {template, name}` pose le backend sous les racines de l'hôte et l'ouvre ; la réponse donne son manifeste et l'id sous
  lequel l'hôte le sert. Un nom pris est refusé, jamais écrasé.
- 30 novembre 2026 — **Un backend se crée depuis un gabarit livré.** `code_tree::create_backend(gabarit, nom)` pose le
  gabarit sous `<config>/backends/<nom>`, son manifeste à son nom et sa base à lui sous `<data>/backends` ; un nom pris
  est refusé sans rien écraser, un gabarit inconnu est refusé avec la liste de ceux qui existent. C'est la brique de
  l'outil `create_backend` qu'un agent appellera.
- 30 novembre 2026 — **Un agent joue son graphe pour de bon.** `run_graph` avec `dry_run: false` joue le graphe que
  l'agent a écrit, validé d'abord, sous les seuls types de nœuds que le manifeste permet dans `graph_runs` : l'ingestion
  écrit ses fiches, un lot qu'elle refuse n'écrit rien et dit pourquoi, et ses appels de modèle sont comptés comme ceux
  d'un jeu à vide.
- 30 novembre 2026 — **Un PDF depuis un gabarit Typst et des données JSON.** Sous la feature `pdf`, `rag3weaver::pdf::render`
  rend un gabarit `.typ` avec ses données (lues par `json("data.json")`), ses images sous une racine et les polices d'un
  dossier, sans paquet ni réseau : un livre de 41 pages se rend en moins de 100 ms. Une erreur dit sa ligne du gabarit
  (`book.typ:5:7: …`), et une borne de pages refuse un document trop long. Le nœud de graphe qui écrit le PDF suit.
- 30 novembre 2026 — **Un paramètre de graphe dit `list` ou `any`.** `%% param: rows list!` est annoncé et vérifié
  comme un tableau, `%% param: seed any!` prend toute valeur JSON ; l'un et l'autre alimentent un réglage `json` d'un
  nœud, et se réécrivent tels que déclarés. Une liste de fiches ne passe plus enveloppée dans un objet. Un paramètre
  `json` garde son sens, et un refus dit le type attendu.
- 30 novembre 2026 — **Un jeu à vide compte ses appels de modèle.** Les nœuds qui appellent un modèle jouent à vide
  (le classement d'un schéma en a besoin), sous le budget de la tâche, et `run_graph` les compte à part : le nombre
  d'appels, leurs jetons et leur coût au tarif des prix livrés, ou le modèle dit sans tarif — jamais compté à zéro.
- 30 novembre 2026 — **Un tour d'agent dit sa nature au jeu à vide.** Un `AgentTurnNode` de notre équipier à qui l'on
  n'offre que des outils de lecture (la liste `reading_tools` de `templates/dataflow/agents.json`, ta copie à sa place),
  ou aucun, est un appel de modèle et joue à vide sous le budget de la tâche ; un autre agent, un outil d'édition ou de
  commande, ou des outils reçus par le seul port, en font un effet, remplacé dans un jeu à vide.
- 30 novembre 2026 — **Un agent joue son graphe à vide.** Sous `graph_runs`, l'outil `run_graph` avec `dry_run: true`
  valide le graphe comme `validate_graph`, puis joue chaque nœud qui ne fait que lire ou calculer, et remplace chaque nœud
  à effet (écriture, commande, réseau, question à un humain) : il dit ce qu'il aurait fait — pour une ingestion,
  l'entité, le nombre de fiches, les premières et les refus qu'elle aurait rencontrés — et rien n'est écrit.
  `models: false` remplace aussi les nœuds qui appellent un modèle. Chaque type de nœud déclare sa nature ; ceux qui ne
  la déclarent pas encore sont épinglés par un témoin, et un type neuf doit la déclarer.
- 30 novembre 2026 — **L'agent répond comme à une personne, et une réponse à ta question clôt son tour.** Quand tu
  lui poses une question et qu'il te répond sans avoir besoin d'outil ni de plan, son tour s'arrête là, sans un appel
  de modèle de plus pour se déclarer fini ; la boîte le dit. Sa consigne lui demande une phrase courte avant ses
  recherches (ce qu'il cherche et pourquoi), chaque tour fini par un résumé de ce qu'il a fait, puis, si tu posais une question, la réponse courte qui s'en
  déduit, le détail seulement s'il apporte quelque chose (jamais pour une simple question, sauf si tu demandes une analyse complète ou un rapport ; pour une modification de code, seulement si elle n'est pas
  triviale), et pas de jargon
  interne.
- 30 novembre 2026 — **Un seul compte rendu par tour, qui commence par une conclusion.** Quand l'agent écrivait sa
  réponse sans `step_done`, puis était relancé pour la déclarer, sa phrase de clôture (« la synthèse est déjà écrite
  ci-dessus ») devenait un second compte rendu : elle ne l'est plus. Et la consigne de l'équipier lui demande de
  commencer par deux ou trois phrases simples pour un humain (ce qui a été fait, la réponse, ce qu'on attend de toi),
  puis le détail.
- 30 novembre 2026 — **La trace d'un tour d'agent se lit d'un coup d'œil** (`TurnTraceNode`) : une ligne par appel
  (l'outil, sa cible, son issue), et au-delà de quatre appels du même outil dans un même dossier, une seule ligne
  (« 14 × read_file in src/teammate/ (1 failed) »). Écrite par l'hôte, exacte et gratuite : c'est la première couche
  du rapport du petit modèle. Le seuil est dans `templates/dataflow/turn_trace.json`.
- 22 novembre 2026 — **Une faute sur plusieurs champs ne se paie qu'une fois.** La recherche floue d'une requête
  sur plusieurs champs (le nom et le corps d'un scope) part en un seul `contains` à `fields` de lucivy 4.5.0 : la faute du
- 30 novembre 2026 — **Une faute sur plusieurs champs ne se paie qu'une fois.** La recherche floue d'une requête
  sur plusieurs champs (le nom et le corps d'un scope) part en un seul `contains` à `fields` de lucivy 4.5.1 : la faute du
  meilleur champ compte, le BM25 de tous s'ajoute, et lucivy n'avertit plus d'un booléen de `contains` flous.
- 30 novembre 2026 — **Un tour d'agent est un nœud de graphe, le même quel que soit l'agent** (`AgentTurnNode`). Le
  graphe compose la demande, le contexte, les outils offerts et les bornes ; l'agent fait son tour ; il rend sa réponse,
  la trace de ses appels écrite par l'hôte, son usage et son statut (fini, arrêté, échoué). Le premier agent est notre
  équipier sur le rôle `small` de `templates/models/roles.json` ; ce qu'un agent ne sait pas faire est dit par
  `templates/dataflow/agents.json`. C'est la brique du « regarde » à venir, et celle où Claude Code ou Codex se
  brancheront.
- 30 novembre 2026 — **Le journal de ce qui s'est passé depuis ta dernière visite** (`GET /ide/journal`) : des
  lignes datées et typées (tâche, pas, accord, notice, dépense), chacune de son projet et liée à sa ligne dans la boîte
  de la tâche, les accords encore ouverts à part, et ce que les modèles ont coûté depuis, par projet. Ta dernière
  visite est gardée (`POST /ide/journal/visite`) et sert d'instant par défaut. Ce qui n'a pas encore de source (les
  tickets, les lots, la mémoire) est dit tel quel.
- 30 novembre 2026 — **Le fil d'une tâche se lit** : en mode « conversation » (le défaut), la demande, puis une
  seule conclusion par pas (son résumé en une phrase en tête, le compte rendu rendu en markdown à déplier), et le
  reste replié en « N détails techniques ». Le mode « tout » montre chaque ligne. Pendant que l'équipier travaille,
  une ligne composée par l'hôte dit ce qu'il fait (« lit docs/tickets/… 7 fichiers lus », puis « rédige son compte
  rendu… »), la même dans l'IDE et le terminal (table `templates/teammate/thread.json`). Dans le chat d'une tâche, la
  consigne interne de l'équipier est repliée sous « consigne de l'hôte », jamais montrée comme un message de toi.
- 30 novembre 2026 — **Le défilement aimanté** du chat et du fil d'une tâche : près du bas (à moins de 80 px), ce
  qui arrive est suivi en direct. Remontée, la vue ne bouge plus, même quand un message arrive ou qu'une image se
  charge plus haut, et une pastille « nouveaux messages ↓ » ramène en bas d'un clic, ce qui relance le suivi.
- 30 novembre 2026 — **Le fil d'une tâche** : la page d'une tâche s'ouvre sur son fil, sa vraie boîte aux lettres
  lue comme une conversation. Tes demandes et consignes sont à droite, les mots de l'équipier à gauche, les lignes de
  l'hôte et les pas en lignes courtes. Chaque message est ancré `#msg-<id>`, là où mènent les liens du journal. Le
  fil se relit à chaque ligne, par le flux. L'éditeur écrit à l'équipier : une consigne pendant qu'il travaille, une
  demande qui le relance sinon, images comprises.
- 30 novembre 2026 — **Le board en direct** : une tâche ouverte ailleurs (un autre onglet, le terminal, un agent), un
  pas ou une fin dans sa boîte, un fichier de ticket qui change : le board se relit seul, par le flux de l'hôte, sans
  recharger la page. Et une carte liée à un fil montre son raccourci, une icône de fil dans son coin, aux deux densités.
- 30 novembre 2026 — **« Dis ce que tu veux » lance une vraie tâche** : la demande tapée sur l'accueil part à
  l'équipier du dépôt choisi (celui dont le volet est ouvert, sinon le premier projet), qui ouvre une tâche. Sa carte
  paraît sur le board, nommée par la demande, sans recharger la page.
- 30 novembre 2026 — **Les thèmes dérivent de `ruche`** : un thème ne déclare plus que sa couleur principale
  (`principale`), et l'hôte calcule ses jetons d'IDE en appliquant à cette couleur les écarts de chaque jeton de `ruche`
  à la sienne (la teinte décalée du même angle, la saturation et la luminosité dans le même rapport, si bien qu'un fond
  reste sombre). La table des écarts, `templates/theme-derivation.json`, est écrite par `scripts/themes_derivation.py`
  depuis `ruche`, qui se redonne lui-même au pixel près. L'IDE et le terminal lisent le même résultat, servi par l'hôte.
- 30 novembre 2026 — **L'éditeur d'un message est Tiptap** : un seul composant pour le fil d'un ticket, la fenêtre
  « Nouveau ticket » et le commentaire d'un ticket. En mode conversation, il n'a pas de barre d'outils : le markdown
  tapé se met en forme seul, Entrée envoie et Maj+Entrée va à la ligne. En mode complet, il a sa barre d'outils (gras,
  italique, code, titre, listes, tâches, bloc de code). Le contenu reste du markdown, si bien qu'un ticket est un `.md`
  propre. On y colle, glisse ou joint (le trombone) images et fichiers, dans les bornes de `templates/teammate/images.json`,
  et une mention `@` d'un agent, d'une équipe ou d'une personne s'écrit `[@nom](mention:<id>)`. Paquets : `@tiptap/react`,
  `@tiptap/pm`, `@tiptap/starter-kit`, `@tiptap/extension-image`, `-link`, `-task-list`, `-task-item`, `-mention`,
  `-placeholder` et `@tiptap/markdown`, en 3.34.0, licence MIT (lue à cette version), le cœur seulement, sans extension
  payante ; leurs dépendances sont sous MIT, ISC ou Apache-2.0.
- 30 novembre 2026 — **Une commande peut annoncer qu'elle modifie le code** (`code_edit: true` et les fichiers
  attendus, avec le filet des fichiers). Ses changements annoncés sont vérifiés comme les autres mais ne demandent pas
  d'accord ; le résultat dit l'annoncé, le constaté et ce qui était annoncé sans changer, et ce qui change hors de
  l'annonce reste une modification non annoncée. L'annonce ne vaut que dans l'espace de la tâche, et ne fait jamais
  passer la commande elle-même : la porte des commandes la juge comme avant.
- 30 novembre 2026 — **Un « oui » sur la carte d'une modification non annoncée la réapplique.** La modification,
  défaite le temps de ta décision, est gardée avec son diff ; ton « oui » la remet telle quelle si les fichiers n'ont
  pas bougé depuis, et sinon la carte et l'agent le disent, sans rien forcer. Un « non » dit à l'agent de ne pas la
  refaire.
- 30 novembre 2026 — **Une ingestion prend ses fiches par un port.** `IngestEntitiesNode` gagne une entrée `records`
  (un tableau JSON de fiches) : câblée, elle tient lieu de `records_json`, avec les mêmes contrôles (identité en double,
  valeur hors vocabulaire, rien d'écrit). Un graphe lit, classe, normalise puis ingère d'un seul tenant ; les graphes
  enregistrés gardent leurs octets.
- 30 novembre 2026 — **Un agent fait valider son propre graphe sans le jouer.** Un backend qui déclare `graph_runs`
  (`{"nodes": [...]}`, les types de nœuds qu'un graphe libre peut employer) donne l'outil `validate_graph`, servi par MCP
  et vu par l'équipier : le `.mmd` est lu, lié, reçoit ses arguments, ses entités et relations sont vérifiées, puis il est
  construit sous les types permis. La réponse dit valide avec son port de résultat, ou refuse par un genre stable
  (`unknown_node_type`, `forbidden_node_type`, `build`, `entity`, `arguments`…), le détail et la ligne du nœud fautif.
  Rien n'est joué : une ingestion validée n'écrit rien.
- 30 novembre 2026 — **L'`enum` d'un schéma JSON est le vocabulaire de l'entité.** Un champ dont le schéma déclare un
  `enum` de textes (ou ses éléments, pour une liste) le prend pour `values` : une ingestion refuse alors une valeur
  qu'il ne nomme pas, comme pour tout vocabulaire fermé, et la carte du schéma le montre. Une seule vérité du vocabulaire.
- 30 novembre 2026 — **Un lien et une valeur d'origine se déclarent, toujours rendus, jamais indexés.** Un champ
  `kind: "link"` (l'adresse d'une photo) et un champ `rawOf: "price"` (le prix tel qu'écrit, à côté du prix normalisé)
  reviennent avec chaque fiche trouvée sans `returnFields`, et la carte du schéma dit ce qu'ils sont. Aucun des deux ne
  peut être titre ou contenu ; un lien est un texte, une valeur d'origine nomme un autre champ.
- 30 novembre 2026 — **Une valeur hors d'un vocabulaire fermé est dite à l'ingestion.** Un champ qui déclare ses
  `values` n'en prend pas d'autre : `IngestEntitiesNode` et l'outil `ingest_snapshot` refusent le lot, rien n'est écrit,
  en nommant chaque valeur, son champ, ses positions et le vocabulaire, pour une valeur comme pour un élément de liste.
  `on_unknown_value: "keep"` les écrit telles quelles.
- 30 novembre 2026 — **Une date à l'heure près est ramenée à son jour.** `parse_date` lit `2024-03-12T10:00` ou
  `2024-03-12 23:30:00+02:00` comme le 12 mars 2024, à la précision du jour, au lieu de ne rien lire ; une borne demandée
  à `overlaps` avec une heure est ramenée à son jour, sans quoi la ligne du 12 manquait.
- 30 novembre 2026 — **Une date avec sa précision se filtre comme un intervalle.** `parse_date` rend aussi le premier et
  le dernier jour de la période, `min` et `max` en ISO (une année, du 1er janvier au 31 décembre ; un mois, jusqu'à son
  dernier jour). Une date stockée ainsi est annoncée à l'agent avec `overlaps` : « en mars 2024 » garde l'année 2024, le
  mois de mars et ses jours. Un objet reste un intervalle quand il porte d'autres champs à côté de ses deux bornes.
- 30 novembre 2026 — **Un intervalle se filtre par recouvrement.** Un champ fait de deux bornes, `min` et `max` (un prix
  écrit `10-15`), est annoncé à l'agent comme un seul champ, avec l'opérateur `overlaps` : `{"op":"overlaps","value":
  {"min":12,"max":22}}` garde chaque intervalle qui rencontre celui demandé, bornes comprises ; une borne absente, demandée
  ou stockée, laisse ce côté ouvert. Sur un champ qui n'est pas un intervalle, le filtre est refusé avant la base.
- 30 novembre 2026 — **Deux fiches de la même identité dans un lot sont dites, plus fondues en silence.** Une ingestion
  (`IngestEntitiesNode`, l'outil `ingest_snapshot`) refuse le lot en nommant chaque identité en double et ses positions ;
  `on_duplicate: "last"` garde l'ancien comportement, la dernière gagne.
- 30 novembre 2026 — **Deux sondes disent comment le cache des fournisseurs se comporte.** `e2e_sonde_cache`,
  jouée à la main avec `RAG3WEAVER_PROBE_CACHE=1` et ses accès, mesure combien de temps un préfixe reste en cache entre
  deux appels (Gemini et DeepSeek, tous deux sur Vertex), puis si une requête dont on a retiré un appel d'outil jugé et
  sa réponse passe encore, et quelle part en est relue du cache. C'est l'étape 0 de « un gros modèle qui décide, un
  petit qui écrit », avant de construire.
- 30 novembre 2026 — **Une identité numérique ne confond plus les lignes.** Une entité dont l'identité déclarée
  (`hashsafe`) est un nombre donnait le même identifiant à toutes ses lignes, chacune écrasant la précédente, sans un mot ;
  un champ numérique n'entrait pas non plus dans l'identité de tous les champs. Toute valeur y entre maintenant par son
  texte ; une identité faite de textes ne change pas.
- 30 novembre 2026 — **Le cache de DeepSeek est compté.** Son API dit les jetons relus du cache dans
  `prompt_cache_hit_tokens` ; le registre et les mesures du cache les lisaient comme absents.
- 30 novembre 2026 — **Aucune modification n'échappe au jugement, quel que soit l'outil qui l'a faite** (à
  déclarer : `teammate.watch_changes: true` dans le manifeste, éteint par défaut pour l'instant). Après chaque outil,
  l'hôte compare l'espace de la tâche à l'instantané d'avant : un changement qui casse sa vérification est défait et
  rendu avec l'erreur ; un changement qu'aucune édition n'annonçait (un script, une commande, un formateur) passe la
  porte, comme une commande : le juge lit le diff comme une donnée, et seule ta parole l'autorise. Sur une carte, le
  changement est défait tout de suite et attend ton accord. Un `.rs` hors de tout crate est dit « non vérifié ».
- 30 novembre 2026 — **Une modification qui casse la compilation, ou un graphe, n'est jamais gardée.** Après un
  changement des fichiers d'une tâche, l'hôte joue la vérification déclarée pour chaque type de fichier
  (`templates/dataflow/change_checks.json` : `cargo check` là où est le `Cargo.toml`, et pour un `.mmd` la vérification
  que passent les outils livrés). Rouge, ou plus long que sa borne (« vérification trop longue »), le changement est
  défait par l'instantané, sur ses seuls fichiers, et rendu avec ce que la vérification a dit. Les deux diffs
  destructeurs de DeepSeek du 29 novembre en sont les témoins.
- 30 novembre 2026 — **L'instantané des fichiers d'une tâche, et ce qui a changé depuis.** L'hôte sait prendre
  l'arbre de l'espace d'une tâche dans un index et un magasin d'objets privés (le dépôt ne reçoit aucun objet, ni
  commit, ni référence), puis dire quels fichiers ont été ajoutés, modifiés ou retirés depuis, avec leur diff, et
  lesquels aucune édition annoncée n'explique. C'est la première pièce du filet qui ne laissera passer aucune
  modification sans jugement, quel que soit l'outil qui l'a faite ; un espace sans git passe par un dépôt privé.
- 29 novembre 2026 — **La page de l'IDE ne reste plus figée sur « l'état de l'hôte se lit »** : la lecture de
  l'état a un délai (12 s) ; passé ce délai, ou sur une erreur, la page le dit (« l'hôte ne répond pas : nouvel essai
  dans 3 s ») avec un bouton « Réessayer », et réessaie d'elle-même, 3 s puis 6, 12, jusqu'à 30 s d'écart ; revenir
  sur l'onglet réessaie aussitôt. Plus besoin de tuer la page pour la débloquer.
- 29 novembre 2026 — **Les registres de dépense de tous les postes, sommés par jour et par modèle.**
  `rag3weaver-backend usage totals [YYYY-MM] --ledger tablette=<dossier> --ledger luciepc=<dossier> …` lit chaque
  registre comme le plafond le lit, le prix d'une seule table, et rend pour chaque jour et chaque modèle les appels,
  les jetons (entrée, cache, sortie) et le coût, avec la part de chaque poste : de quoi mettre la facture de Google en
  regard de tout ce qui l'a appelé, hôtes de test et sessions compris.
- 30 novembre 2026 — **Une sonde dit quelle forme de `labels` Vertex accepte sur un appel de chat.** Google ne
  documente les `labels` que sur `generateContent` ; la sonde `e2e_sonde_vertex_labels`, à jouer à la main avec ton
  accès Vertex, essaie quatre formes en quatre appels de 8 jetons au plus et dit, pour chacune, si la requête passe.
  C'est le premier pas pour étiqueter chaque appel par poste et par agent dans l'export de facturation.
- 29 novembre 2026 — **Un appel d'outil qui porte le balisage du modèle est refusé, et le modèle le sait.** Quand
  le balisage des appels d'outil d'un modèle fuit dans les arguments (DeepSeek V4.1 Flash : `</｜DSML｜ parameter>` au
  milieu d'une requête de recherche), l'appel n'est pas fait, et son résultat demande des valeurs simples. Les balises
  sont dans `templates/teammate/graphs/tool_args_markup.json` ; ta copie les change sans rebâtir.
- 29 novembre 2026 — **Le thème `ruche`, celui de la maquette, est le thème par défaut de l'IDE** : le fond
  `#110f1b`, les cartes `#1a1827` bordées de `#34314d` au rayon de 14 px, le texte `#ebe8f8` et son second `#ab9dd3`,
  les accents violet (l'action, « en cours »), vert (« prêt ») et ocre (« t'attend ») ; Chakra Petch pour les titres,
  IBM Plex Sans pour le texte, JetBrains Mono pour les étiquettes et les références, servies avec la feuille
  (`@fontsource`, licence OFL-1.1). C'est un thème déclaré (`templates/themes/ruche.json`, dont un bloc `ide` porte les
  jetons de l'IDE) que le terminal lit aussi ; le défaut se déclare dans `ui/ide/lib/defaults.json`. Le clair, le
  sombre et les autres thèmes restent choisissables, et le choix est gardé.
- 29 novembre 2026 — **Le board après le premier regard de Lucie** : les quatre colonnes côte à côte, toujours
  visibles même vides (« rien ici pour l'instant »), qui défilent dans le board quand la place manque ; les douze
  premières cartes d'une colonne, puis « voir les N autres » ; les tickets du plus grave au moins grave, par une liste
  de débuts de gravité déclarée dans `templates/ide/board.json` (avec le nombre montré d'abord) ; deux puces au-dessus
  du board, la famille et « atteignable en service ».
- 29 novembre 2026 — **L'accueil devient le board de la ruche** (la maquette v2 validée par Lucie) : les dépôts à
  gauche, avec « Ouvrir un dossier » en bas ; au centre, le board et ses colonnes déclarées (À faire, En cours, À
  relire, Prêt à merger), avec les tickets ouverts et les tâches des agents en cartes compactes ou normales ; une carte
  de tâche mène à sa relecture. À droite, « À intervenir » et les équipes. Ce que l'hôte ne sert pas encore reste en
  place avec « bientôt » : la demande en une phrase, le coût du jour, le fil de la nuit, la colonne « Prêt à merger ».
- 30 novembre 2026 — **Un graphe apprend dans les tables de son backend.** `WriteTableNode(name=…, reason=…)` prépare
  l'écriture de `tables/<nom>`, que l'hôte déclare quand l'appel a rendu (`declare_set`, commité avec la raison) ; un
  appel qui échoue n'écrit rien. L'outil le déclare (`"policy": {"declare_tables": true}`), et une table au-delà de
  `templates/dataflow/declared_tables.json` est refusée par son nom. Le résultat dit `pending` et `declared` (le commit).
- 29 novembre 2026 — **Les tables d'un backend, versionnées avec lui.** `ReadTableNode` lit d'abord
  `<backend>/tables/<nom>`, puis ta copie, puis la table livrée. « Enregistrer les réglages » écrit par le même
  écrivain vérifié que les déclarations (`declare_set`) : la valeur est commitée avec le backend, et servie aussitôt,
  sans le rouvrir. Un outil de backend peut lire une table (`ReadTableNode`) : un nom plat, ou sous un préfixe de
  `templates/dataflow/readable_tables.json` ; tout autre nom, `secrets/…` compris, est refusé au chargement.
- 29 novembre 2026 — **Un pas arrêté par une erreur répétée le dit au pas suivant.** Quand le même outil rend deux
  fois la même erreur et que la garde arrête le pas, le pas suivant lit quel outil et quelle erreur (la clé
  `relaunch.repeated_error` de `texts.json`), et la boîte de la tâche le dit aussi ; avant, il ne lisait que « le pas a
  fini sans step_done ».
- 29 novembre 2026 — **L'hôte compose le board de l'accueil** (`GET /ide/board`) : les tickets ouverts des dépôts
  qu'il tient, et les tâches des agents selon l'état de leur équipier, rangés dans des colonnes déclarées par
  `templates/ide/board.json` (À faire, En cours, À relire, Prêt à merger). Une copie de l'utilisatrice,
  `~/.config/rag3weaver/board.json`, remplace la table ; une copie illisible est nommée, et le board suit la table
  livrée. Les tickets mal rangés (fermés par leur État, hors de `closed/`) sont listés à part.
- 29 novembre 2026 — **Un `view` inventé n'arrête plus le travail de l'agent.** Quand un modèle passe de lui-même
  un `view` qui ne désigne rien (une couche inconnue, une couche vide, le dossier lui-même) et que l'outil le refuse,
  l'hôte rejoue la lecture sans `view`, et le résultat le dit au modèle ; ce refus ne devient plus une erreur répétée
  qui closait le pas (DeepSeek V4.1 Flash l'inventait sous cinq formes). Le backend, lui, refuse toujours une vue
  inconnue : rien ne se lit sous une autre vue en silence.
- 29 novembre 2026 — **La réservation d'un appel suit ce que le modèle écrit vraiment.** Le plafond réservait, pour
  chaque appel, son `max_tokens` au prix de sortie (40 000 jetons, environ 0,08 $ sur DeepSeek) et coupait des tours bien
  avant la dépense réelle. Il réserve maintenant la plus haute sortie des 20 derniers appels du même modèle
  (`output_reservation_history` de `prices.json`), bornée par `max_tokens`, et `max_tokens` tant qu'il n'a rien vu ;
  la règle « dépensé + pire tirage ≤ plafond » reste.
- 29 novembre 2026 — **Plus de dépense fantôme dans le registre.** Un appel que le fournisseur refuse avant tout
  jeton (un 400 sur la requête, un contexte trop long) ne compte plus rien, et une réservation restée ouverte parce que
  son hôte s'est arrêté en plein appel ne compte plus dès que ce processus n'existe plus (le registre garde son numéro
  et son heure de départ, pour qu'un numéro repris par un autre processus ne la garde pas en vie). Une réservation plus
  ancienne, écrite sans ce numéro, ne compte plus au-delà de 24 h (`stale_reservation_hours` de `prices.json`) ; le
  relevé dit combien il en écarte, et depuis quand. Le 29 novembre, 0,42 $ comptés n'avaient jamais été facturés.
- 29 novembre 2026 — **Un modèle déclare ce que sa requête peut porter.** Une entrée de modèle (au catalogue
  `templates/models/catalog.json` ou au `models.llm` d'un manifeste) dit les extensions qu'il accepte,
  `request_extras: ["google"]` pour les réglages propres à Gemini, et le champ de son effort de réflexion,
  `reasoning_param` (`null` : aucun). Un modèle tiers servi par Vertex, comme DeepSeek, ne reçoit plus les réglages de
  Gemini qu'il refusait ; une entrée sans ces champs se comporte comme avant.
- 29 novembre 2026 — **Le nœud d'attente arrête ce qu'il n'attend plus.** En `any`, les sources perdantes sont
  annulées dès la première fin (même lancées détachées), et `errors` les dit `cancelled` ; à l'expiration du délai, ce
  qui n'a pas fini est annulé aussi. `keep_rest: true` les laisse tourner.
- 29 novembre 2026 — **La question d'un graphe arrive dans ta boîte.** Un outil d'un équipier qui pose une question
  (`AskNode`) l'écrit dans la boîte de la tâche, « question du graphe « <outil> » : … » ; ta réponse lui revient,
  vérifiée contre ses choix, et un « oui » à cette carte n'accorde jamais rien. Une exécution n'a pas plus de questions
  ouvertes à la fois que `templates/dataflow/questions.json` ne le dit ; au-delà, la valeur par défaut s'applique, dite.
- 29 novembre 2026 — **Un graphe pose une question et attend sa réponse.** `AskNode(question=…, choices=…, default=…,
  timeout_s=…)` pose sa question à qui le graphe sert, et un `ListenNode` attend la réponse comme toute fin. Sans réponse
  dans le délai, la valeur par défaut s'applique, et `errors` le dit (`kind: default`) : un agent ne bloque jamais sur un
  humain. Sans personne à qui demander, le délai et la valeur par défaut s'appliquent de même.
- 29 novembre 2026 — **`%% async_nodes: a` sur des nœuds.** Dans une fiche d'outil, `%% async_nodes: a, b:600` fait
  tourner `a` et `b` en fond, lancés là où ils sont, et attend leur résultat là où il est lu (600 s pour `b`, 60 par
  défaut) : le reste du graphe ne change pas. `%% async: true` garde son sens pour l'outil entier, et `%% async: a` est
  refusé en proposant `async_nodes`.
- 29 novembre 2026 — **Le nœud d'attente rend aussi la première fin, ou chacune.** `ListenNode(mode='any')` rend la
  première fin sur `first`, sans attendre les autres ; `mode='each'` rend chaque fin dès qu'elle arrive, sur le flux
  `each` ; les deux sont du type commun des sources, sinon `Any`. Un canal nommé en texte a son port, sans type.
- 29 novembre 2026 — **Le graphe servi aux éditeurs montre les ports déduits.** `/ide/graphe` donne à un nœud
  d'attente les ports que son câblage lui donne (un par source, du type de son résultat, plus `errors`) : l'éditeur les
  dessine sans rien deviner. Un outil de backend peut contenir un nœud d'attente, qui n'attend que ce que son propre
  graphe lance : un canal nommé en texte y est refusé au chargement, et une poignée lancée par une autre exécution rend
  l'erreur typée `foreign`, jamais son résultat.
- 29 novembre 2026 — **Un graphe attend ses nœuds asynchrones.** `ListenNode(mode='all', timeout_s=…)`, branché sur
  le `run` de nœuds `SpawnNode`, reçoit au chargement un port par source, nommé d'après elle et du type de son résultat,
  plus `errors` ; un branchement de type faux est refusé au chargement, en nommant le port. Le délai expire en erreur
  typée, et une poignée que l'hôte ne connaît plus (redémarré) est `lost` aussitôt. Les fins sont gardées
  (`templates/dataflow/background_ends.json`) : une fin arrivée avant l'attente n'est pas perdue.
- 29 novembre 2026 — **« Enregistrer les réglages » écrit dans l'instance** : dans l'éditeur de graphes, le formulaire
  d'un outil attaché à une instance se modifie, et l'enregistrement écrit les valeurs dans `instances/<id>.json`. Chaque
  valeur est vérifiée contre les réglages de l'outil (le nom, le type, les bornes), et un refus n'écrit rien. L'hôte
  relit le backend : le graphe et le prochain appel prennent la valeur. Un outil attaché à un fichier garde le bouton
  en « bientôt ».
- 29 novembre 2026 — **Un graphe lit une table déclarée par son nom.** `ReadTableNode(name='catalog/…json')` donne
  au nœud suivant un gabarit de données JSON (des règles, des motifs, des seuils) ; ta copie,
  `<config>/templates/<nom>`, prend la place de celle livrée, sans recompiler. Un nom, pas un chemin.
- 29 novembre 2026 — **Un graphe profile les colonnes d'un tableur.** Le nœud `ProfileColumnsNode(sheet=…)`, après
  `ReadDocumentNode`, dit ce que chaque colonne contient, sur toutes ses lignes : le remplissage, les valeurs distinctes
  et leurs effectifs, la part de valeurs uniques, des exemples, les types d'origine, les liens, et la forme de ses
  nombres (`12 500,50` → `99 999,99`, avec les symboles autour : `€`, `TTC`, `env.`). Il décrit, il ne décide rien.
- 29 novembre 2026 — **Un graphe lit un tableur.** Le nœud `ReadDocumentNode(path=…)` sert un `.xlsx` lu par
  `docparsers` : pour chaque onglet, sa table (l'en-tête, les lignes rangées par lui, les liens de chaque ligne par
  colonne), ses cellules typées et ses zones fusionnées. Le fichier se lit sous la frontière d'accès déclarée ; un
  fichier secret est refusé.
- 29 novembre 2026 — **Dans une fiche d'outil, un groupe s'écrit `${2}`.** `$2` y est lu comme une variable de
  l'outil : l'erreur « unknown variable $2 » propose maintenant `${2}`, et le schéma de `RhaiNode` le dit d'avance,
  avec la liste des fonctions de texte des scripts.
- 29 novembre 2026 — **Dans une fiche d'outil, un groupe s'écrit `"${2}"`, entre guillemets droits.** `$2` y est lu
  comme une variable de l'outil, et entre accents graves `${2}` est une interpolation de Rhai : l'erreur « unknown
  variable $2 » propose maintenant la bonne forme, et le schéma de `RhaiNode` le dit d'avance, avec la liste des
  fonctions de texte des scripts.
- 29 novembre 2026 — **Les scripts lisent les nombres, les dates et les liens.** `parse_number(texte, décimal,
  milliers)` lit un nombre avec les séparateurs donnés (`parse_number("12 500,50", ",", " ")` → 12500.5) ;
  `parse_date(texte)` rend la date et sa précision (année, mois, jour), le calendrier vérifié ; `check_link(texte)` dit
  si c'est une adresse web et si elle nomme une image, sans réseau. Un texte qui ne se lit pas rend `()` : rien n'est
  inventé.
- 29 novembre 2026 — **Les scripts rapprochent les valeurs voisines.** `edit_distance(a, b)`, `similarity(a, b)` (de 0
  à 1), et `neighbours(valeurs, seuil, profil?)`, qui rend les groupes de valeurs qui ne diffèrent que par la casse, les
  accents, les espaces ou une faute de frappe, chacun avec sa valeur canonique proposée : la plus fréquente du groupe
  selon le profil de la colonne.
- 29 novembre 2026 — **Des fonctions de texte dans les scripts.** Tout script Rhai d'un gabarit a maintenant
  `normalize(texte, "NFC"|"NFD"|"NFKC"|"NFKD")`, `strip_accents`, `split_any(texte, séparateurs)` (des caractères ou
  des mots ; morceaux nettoyés, vides ôtés), et les expressions régulières `regex_is_match`, `regex_find_all`,
  `regex_captures`, `regex_replace`. La casse reste celle de Rhai (`to_lower`, `to_upper`).
- 29 novembre 2026 — **Un tableur se lit tel qu'il est.** La crate `docparsers`, sœur de `codeparsers`, lit un `.xlsx`
  en onglets, cellules typées (valeur et type d'origine, formule et sa valeur, gras, format de nombre, lien
  hypertexte) et zones fusionnées, sans rien interpréter : le socle de l'ingestion d'un catalogue. Elle s'appuie sur
  `calamine` 0.38.0 (MIT), qui tire `zip` 9.9.0 (MIT) et `quick-xml` 0.42.0 (MIT) ; `zeroize` monte de 1.8.2 à 1.9.2,
  que `zip` 9.9 exige.
- 29 novembre 2026 — **L'hôte tient l'index des instances de gabarits** de ses dépôts, relu dans les fichiers à chaque
  demande : `GET /ide/instances`, et l'outil MCP `list_instances` pour un agent. Chaque instance y dit son outil, son
  gabarit et sa version, ses valeurs et son propriétaire. Les fichiers font foi ; l'index passera en base le jour où
  elle aura fait ses preuves.
- 29 novembre 2026 — **Une image compte dans le budget du pas dès le départ.** Son poids est estimé par la règle
  déclarée de `templates/models/image_tokens.json` (les tuiles de Gemini), jusqu'à ce que le fournisseur dise le sien
  après un appel ; les faits du pas le disent (`image_tokens`).
- 29 novembre 2026 — **Une instance dit la version de son gabarit** : « v7 · 28 nov. · a1b2c3 », le nombre de
  changements du `.mmd` dans l'historique git des déclarations, la date du dernier et l'empreinte du fichier. L'hôte la
  calcule, rien n'est tenu à la main ; l'éditeur de graphes l'affiche dans l'en-tête d'un outil attaché à une instance.
- 29 novembre 2026 — **Un rôle qui ne nomme aucun modèle existant attend dans « À intervenir », avec son choix.**
  Une coquille dans ton `roles.json` (`large → gemini-3.1-flash-lyte`) s'y affiche : l'agent prend le modèle par
  défaut, et la ligne offre les modèles qui existent, ou « le défaut ». Ton choix est écrit dans ton `roles.json` sur ton
  oui seulement (`POST /ide/roles`), le reste du fichier gardé.
- 29 novembre 2026 — **Changer `large` change l'équipier.** Quand le rôle `large` nomme un modèle (dans ton
  `templates/models/roles.json`, ou la clé `roles` du manifeste du dossier), le pas de l'équipier l'appelle. L'ordre :
  le modèle choisi pour la tâche (`/model`), puis `large`, puis le `default` du manifeste quand `large` est vide.
- 29 novembre 2026 — **La réflexion du modèle est gardée, hors de son contexte.** Ce que le modèle pense à chaque
  appel (ce que le terminal montre déjà) s'écrit dans `thinking/turn-<n>.md` du dossier de la tâche, un fichier par
  tour, sous un titre par pas et par appel, pour les résumés des tours passés et l'archiviste ; rien n'en revient au
  modèle. La borne par tour (200 000 caractères livrés) et le dossier sont dans
  `templates/teammate/graphs/keep_thinking.json` ; ta copie les change sans rebâtir, `on: false` ne garde rien.
- 29 novembre 2026 — **L'hôte te donne l'adresse d'un serveur dès qu'il l'imprime.** La sortie d'une commande lancée en
  fond est lue pendant son démarrage ; une adresse servie (« Local: http://localhost:5173/ » de Vite, de Next…) est posée
  aussitôt pour toi, une fois par adresse, avec son lien. Les motifs sont dans `templates/teammate/served_addresses.json` ;
  ton fichier du même nom y ajoute les tiens.
- 29 novembre 2026 — **Ce que l'agent te signale en plein travail se voit dans l'IDE.** Quand l'équipier prévient
  qu'une action est faite (« le serveur répond », et son adresse), une carte apparaît à part de sa réponse, dans le
  chat et dans la page de la tâche, avec le lien cliquable.
- 29 novembre 2026 — **Un seul catalogue des modèles.** `templates/models/catalog.json` dit aussi lesquels voient
  (`vision`) ; ton propre `catalog.json` y ajoute ou remplace une entrée, sa vision comprise. `capabilities.json`
  n'existe plus.
- 29 novembre 2026 — **L'agent te prévient dès qu'une action est faite.** L'outil `notify_user` pose tout de suite, en
  plein tour, une ligne pour toi (`kind: notice`) avec un lien ou un chemin : l'adresse du serveur qu'il vient de lancer,
  le fichier qu'il vient d'écrire.
- 29 novembre 2026 — **Le terminal montre aussitôt ce dont l'agent te prévient** : une ligne ★ avec son lien, à
  part de sa réponse, dans la vue comme en `--plain`.
- 29 novembre 2026 — **Un outil s'attache à une instance de gabarit** : `"tools": {"archiviste": {"instance":
  "inst-archiviste"}}`, et `instances/inst-archiviste.json` à côté du manifeste porte son gabarit et ses valeurs
  (`{"id", "template": {"graph"}, "values": {"candidates": 8}}`). Ses valeurs deviennent les défauts des `%% param` du
  gabarit ; un appel peut encore les changer pour une exécution. Deux instances du même gabarit vivent côte à côte avec
  leurs réglages. Un outil attaché à un `.mmd`, comme avant, reste valable. Les valeurs d'un sous-graphe viennent au lot
  suivant.
- 29 novembre 2026 — **Une fenêtre de l'IDE ne reste plus vide pendant qu'un tour tourne.** Un tour de chat tenait sa
  requête jusqu'à sa fin ; sur un hôte dont les fils étaient tous tenus, une fenêtre ouverte entre-temps attendait son
  script. Chaque requête de l'IDE est maintenant servie à part : les fichiers d'une page arrivent tout de suite, et
  l'hôte attend la fin des requêtes en cours avant de fermer ses bases.
- 28 novembre 2026 — **Un tour qui ne peut pas vérifier s'arrête au lieu de boucler.** Quand une commande échoue
  deux fois de la même façon dans un tour (introuvable, tuée, délai dépassé), son résultat dit à l'agent qu'il ne peut
  pas vérifier ici : il écrit ce qu'il a fait et ce qu'il reste à vérifier. Au quatrième échec de ce genre, ses outils
  de travail sont refusés jusqu'à son `step_done`, et le tour finit là (ligne `impasse` de l'hôte dans la boîte). La
  mesure du 28 novembre trouvait là l'essentiel du coût : des tours de 120 appels autour d'un `cargo test` impossible.
  Les genres, leurs motifs et les deux seuils sont dans `templates/teammate/graphs/command_impasse.json` ; ta copie
  les change sans rebâtir, `on: false` coupe la règle.
- 29 novembre 2026 — **Le registre de dépense compte ce que Google débite.** Par l'API compatible de Vertex, la
  réflexion de Gemini n'est pas dans `completion_tokens` ; le total de la réponse la dit, et elle compte désormais en
  sortie (la facture du 23 novembre comptait deux fois plus de sortie que le registre). Et 3.8 Flash est au prix
  catalogue (1,50 / 0,15 / 7,50 $ par million de jetons) depuis le 29 novembre : un crédit startup est débité à ce
  prix, le tarif de lancement ne s'applique qu'à un compte payé en argent, par une entrée de ton `prices.json`.
- 28 novembre 2026 — **Coller une image dans le terminal.** Ctrl-V colle l'image du presse-papiers (`wl-paste`),
  `/image <chemin>` en joint une depuis un fichier ; elle part avec la prochaine demande, et le modèle qui voit la reçoit.
- 28 novembre 2026 — **L'agent lit une image par `read_image`.** Le modèle du rôle `vision`
  (`templates/models/roles.json`, Gemini 3.1 Flash-Lite par défaut) la décrit avec l'invite livrée
  `templates/teammate/prompts/describe_image.md`, que l'appel remplace par son `prompt` ; l'agent reçoit la description et
  le nom du modèle qui l'a donnée.
- 28 novembre 2026 — **Une demande peut joindre des images.** La boîte de l'équipier prend
  `images: [{name, mime, data_base64}]` avec une demande ou une consigne ; l'hôte les enregistre dans `images/` de la
  tâche, dans les bornes de `templates/teammate/images.json` (taille, pixels, types : au-delà, il refuse en le disant),
  et le pas les donne au modèle avec son message ; la ligne de la boîte dit leurs chemins.
- 28 novembre 2026 — **Un modèle qui voit reçoit les images.** Une entrée de modèle déclare `vision: true` ; les
  images d'un message de l'utilisatrice lui partent alors en parties image, à côté du texte. Le catalogue livré
  `templates/models/capabilities.json` le déclare pour Gemini 3.8 Flash et 3.1 Flash-Lite. Un modèle qui ne voit pas
  reçoit le texte seul.
- 28 novembre 2026 — **Le terminal montre les messages reçus pendant un tour.** Une phrase envoyée au chat pendant
  qu'il travaille s'affiche aussitôt, marquée « reçu pendant le tour », comme dans l'IDE.
- 28 novembre 2026 — **Le contexte d'un pas a sa politique, étape par étape** (sur le modèle de gemini-cli). Une sortie
  d'outil de plus de 8 000 jetons estimés est écrite entière dans le dossier de la tâche (`tool-outputs/`) ; l'agent en
  reçoit le début et la fin, la forme d'un JSON, le chemin du brut pour le relire, et un court résumé par un modèle
  léger. Dans un paquet de réécriture, une vieille sortie qu'il n'a pas commentée devient un talon avec le résumé du
  modèle léger. Au-delà de 65 000 jetons estimés dans un pas, ses plus grosses sorties sont résumées ; au-delà de
  150 000, un instantané d'état (4 000 jetons au plus) remplace ses plus vieux échanges. Le modèle léger est le rôle
  `small` de la table (voir les rôles de modèle ; sinon celui de l'agent) ; un appel qui échoue laisse
  la sortie telle quelle et le dit. Chaque étape écrit sa ligne dans la boîte de la tâche (`context_offload`,
  `context_rewrite`, `context_budget`), avec les jetons avant et après. Étapes, seuils, modèle et textes :
  `templates/teammate/graphs/before_model_call.json` et `texts.json` ; ta copie les change sans rebâtir.
- 28 novembre 2026 — **Un dossier dit lui-même quel modèle tient un rôle.** La clé `roles` du manifeste
  (`{"small": ["qwen3-coder-next"]}`) passe devant ta config et le livré pour les rôles qu'elle nomme.
- 28 novembre 2026 — **Les gabarits nomment un rôle, ta config dit quel modèle le tient.** `small` pour les appels
  courts (l'éclaireur de l'index aujourd'hui), `large` pour l'équipier. `templates/models/roles.json` donne à chaque
  rôle une liste de noms, le premier déclaré gagnant : celui de ton manifeste à nom égal, sinon celui de
  `templates/models/catalog.json` (livré : `gemini-3.1-flash-lite` pour `small`). Tes fichiers du même nom sous ta
  config les remplacent sans rebâtir. Un rôle sans modèle déclaré passe à `large`, et la boîte de la tâche le dit.
- 28 novembre 2026 — **Un pas long ne relit plus ses vieux résultats d'outils.** L'agent écrit, avant chaque appel
  d'outil, ce que le résultat d'avant lui a appris (« Appris : … Ensuite : … »). Quand les résultats d'un pas dépassent
  20 000 jetons estimés, ceux qui sont plus vieux que les 8 000 derniers et qu'il a commentés sont remplacés d'un coup
  par un talon qui garde son commentaire (et les `chemin:ligne` des outils d'index) ; un résultat sans commentaire reste
  entier. La réécriture se fait par paquets, au franchissement du seuil seulement, pour garder le cache du fournisseur.
  Chaque paquet est dit dans la boîte de la tâche (ligne `context_rewrite` de l'hôte : jetons avant et après, sorties
  remplacées). Seuil, part gardée, `on`/`off` : `templates/teammate/graphs/before_model_call.json` ; le talon :
  `context_rewrite.stub` de `texts.json` ; ta copie les change sans rebâtir.
- 28 novembre 2026 — **L'index cherche pour l'agent au début d'un tour.** Dans un dossier dont l'index est prêt, une
  demande sur le code fait d'abord deux appels courts au modèle : le premier dit si l'agent semble déjà savoir ce qu'il
  faut (un score de 0 à 1) et donne trois recherches et un nom à suivre ; sous le seuil, les recherches partent sur
  l'index (`search_code`, `usages`), et le second appel les met en regard de la demande. Le premier pas reçoit « What the
  code index found for this request » : comment le projet s'organise pour elle, et ses lignes `chemin:ligne`, chacune
  vérifiée dans les résultats. Un « bonjour » ne lance rien. Le premier pas attend ce bloc au plus `max_ms`, puis part
  sans lui ; un appel qui échoue ne bloque rien. Le score et la décision sont dans la boîte de la tâche (ligne `scout`
  de l'hôte). Le seuil, le mode (`blocking` ou `off`), la durée et le modèle des deux appels (le premier de la liste que ton manifeste déclare, sinon celui de l'agent) se règlent dans
  `templates/teammate/graphs/at_turn_start.json` ; les graphes `at_turn_start*.mmd` et ta copie les changent sans
  rebâtir.
- 28 novembre 2026 — **Un réglage `%% param` se borne et se marque réglable** : `candidates int = 5 [1..20] editable`.
  Les bornes (un nombre seulement, le défaut dedans) refusent une valeur au-dehors à l'appel de l'outil ; dans l'éditeur,
  le widget les porte et le réglage se dit « réglable ». Une borne qui ne tient pas est refusée au chargement, en le
  disant.
- 28 novembre 2026 — **Un réglage `%% param` facultatif sans défaut** est refusé au chargement, comme une erreur de
  compilation, et le refus dit comment le réparer : « donne-lui un défaut, ou marque-le obligatoire (!) ».
- 28 novembre 2026 — **Le juge des lots signale un comportement réglable écrit en Rust** (règle
  `tunable_behaviour_in_rust`) : un seuil, une politique, un ordre d'étapes, un choix de branche, une liste de cas en dur,
  là où une table ou un `.mmd` le rendrait réglable sans recompiler. Le constat cite `fichier:ligne` et dit ce qui serait
  déclaratif ; la plomberie et les primitives (transport, verrous, parseur, performance, vérification de types) ne sont
  pas visées. Un avis, comme les autres règles : il ne bloque rien.
- 28 novembre 2026 — **`--plain` suit aussi sa conversation après une relance de l'hôte** : il relit sa boîte et écrit
  une fois les lignes de l'intervalle, puis voit la fin de son tour.
- 28 novembre 2026 — **Le formulaire d'un nœud-graphe.** Dans l'éditeur, un nœud qui cite un graphe montre tous les
  `%% param` de ce graphe : son type, sa description, son widget ; une valeur que le nœud prend de son propre graphe se
  lit « ← param », l'élément d'un `ForEachNode` « ← chaque élément », un réglage obligatoire non donné « À remplir ». Une
  valeur écrite là entre au brouillon, sur la ligne du nœud.
- 28 novembre 2026 — **Un réglage `%% param` obligatoire et pourvu d'un défaut à la fois est refusé au chargement**
  (`nom type! = 5`), avec la marque à retirer : « ! » pour un réglage facultatif avec sa valeur, « = … » pour un réglage
  qu'il faut donner. Les trois formes restent : `nom type = défaut`, `nom type!`, `nom type`.
- 28 novembre 2026 — **Le refus d'un réglage `%% param` obligatoire et pourvu d'un défaut à la fois** (`nom type! = 5`)
  dit maintenant quelle marque retirer : « ! » pour un réglage facultatif avec sa valeur, « = … » pour un réglage qu'il
  faut donner.
- 28 novembre 2026 — **Le nœud valeur (`ValueNode`)** : aucune entrée, une sortie typée (`Map` ou `Any`), une valeur.
  Un réglage que plusieurs nœuds lisent se change à un seul endroit : `n["ValueNode(value=5)"]`, branché sur chacun. Dans
  l'éditeur, sa valeur a son widget JSON ; la vue Simplifié le range avec la plomberie.
- 28 novembre 2026 — **Les premiers mots d'une conversation neuve s'affichent.** Ce que l'agent dit avant que le
  terminal connaisse sa tâche est gardé, puis montré dans l'ordre dès qu'il la connaît.
- 28 novembre 2026 — **L'éditeur de graphes modifie un brouillon.** En vue Édition, une sortie puis une entrée allumée
  font un fil ; chaque fil a son « × » dans le panneau du nœud ; chaque réglage du nœud a son widget selon son type
  (bascule, nombre, liste, texte, JSON). Le panneau « La modification » montre le diff du `.mmd` — seules les lignes
  touchées changent — et dit si le graphe modifié se charge, types compris, ou pourquoi non. Rien n'est écrit :
  « Annuler les changements » le vide ; enregistrer viendra avec l'instance du gabarit.
- 28 novembre 2026 — **Le terminal suit sa conversation après une relance de l'hôte.** Il reconnaît l'hôte neuf à son
  époque, reprend le flux depuis maintenant et relit la boîte de sa conversation : la réponse donnée pendant la relance,
  et la fin du tour, s'affichent.
- 28 novembre 2026 — **Dans l'éditeur de graphes, un nœud-graphe s'ouvre.** Un nœud qui cite un graphe (`GraphNode`,
  `ForEachNode`) a un lien « Ouvrir <fichier>.mmd et ses réglages » : le graphe cité se lit comme celui d'un outil, ses
  ports, ses `%% param`, et, sous chaque réglage, la valeur que le nœud parent lui donne. On descend autant de niveaux
  qu'il y en a ; le fil en haut ramène à chacun.
- 28 novembre 2026 — **Chaque ligne de « À intervenir » porte son action.** Un modèle refusé faute de prix y attend
  avec sa carte de prix (« je le cherche » sur sa page officielle, puis ton oui), quel que soit l'appel qui a buté — le
  chat, un agent, un script, le juge des lots. Le plafond du mois atteint ou proche : « Relever le plafond », écrit dans
  ton `prices.json` sur ton oui. Un `prices.json` illisible : « Mettre ce fichier de côté », renommé à côté, jamais
  effacé, et les prix livrés reprennent. Une conversation ou un sous-agent qui attend : « Répondre ».
- 28 novembre 2026 — **Un message envoyé pendant un tour ne se perd plus.** Dans le chat d'un dépôt, le bouton
  d'envoi reste actif pendant que l'agent travaille : ta phrase s'affiche tout de suite dans le fil, marquée « reçu
  pendant le tour », et l'agent la lit au prochain résultat d'outil, comme une consigne. Si le tour finit avant, elle
  part comme message du tour suivant. Hors d'un tour, rien ne change.
- 28 novembre 2026 — **Une installation neuve n'affiche plus « le plafond des dépenses ne se lit pas ».** Les prix et
  le plafond viennent du gabarit livré (`templates/prices.json`, 200 USD par mois) ; ton `~/.config/rag3weaver/prices.json`
  ne fait que le surcharger, clé par clé et modèle par modèle : un plafond, ou le prix d'un modèle, et le reste suit les
  prix livrés du moment. Plus aucune copie du gabarit n'est écrite à la première réservation. Un fichier illisible refuse
  toujours les appels payants, en le nommant.
- 28 novembre 2026 — **Le prix de `gemini-3.1-flash-lite`** est dans `templates/prices.json` (0,25 $ en entrée,
  0,025 $ en lecture de cache, 1,50 $ en sortie par million de jetons, région globale), lu sur la page Vertex : un appel à
  ce modèle se compte au plafond du mois.
- 28 novembre 2026 — **Le terminal relance son hôte.** Quand l'hôte local n'est pas lancé ou ne répond pas,
  `rag3weaver-tty` le démarre (`systemctl --user start` de la socket et du service), l'attend jusqu'à 30 s, puis se
  connecte ; s'il ne répond toujours pas, il le dit avec la commande pour regarder. Un hôte donné par `--address`,
  `--daemon-json` ou `--daemon-cmd` n'est jamais relancé.
- 28 novembre 2026 — **Un pas plein demande les noms qu'il garde avec leur emplacement.** Quand le contexte d'un
  pas est plein, son refus demande d'écrire les noms utiles ensuite, chacun avec le `chemin:ligne` qu'un outil a
  rendu, et aucun nom qui n'a pas été vu : les noms absents de la mesure du 24 étaient tous écrits sans emplacement.
  Le texte est la clé `step_done.context_full` de `templates/teammate/prompts/texts.json` ; ta copie le change sans
  rebâtir.
- 28 novembre 2026 — **La réflexion du modèle arrive jusqu'au terminal.** Les résumés de pensée que donne le
  fournisseur (Gemini sur Vertex) passent sur le flux à côté des mots, jamais dedans : le terminal les fait défiler
  près de l'animation et Ctrl-O les relit ; ils n'entrent ni dans la réponse ni dans la boîte.
- 28 novembre 2026 — **Une conversation rouverte voit les modèles déclarés depuis.** `/model` et la liste des modèles
  d'une tâche lisent `models.llm` dans le manifeste vivant du dossier, à chaque appel ; le reste des déclarations de
  la tâche reste celui de son ouverture.
- 28 novembre 2026 — **Plus de copie de travail : un dossier sans git se travaille en place.** L'agent écrit
  directement dans ton dossier, sans en copier le contenu sous la tâche (le 24, une tâche en a copié 106 Go), et rien
  n'est à fusionner après le pas. Une copie reste possible si `teammate.workspace` vaut `copy` dans le manifeste.
- 28 novembre 2026 — **Un sujet neuf commence par l'index, et un rapport écrit n'est pas redit.** L'invite de
  l'agent lui demande de lancer `search_code` avant toute liste ou lecture quand il aborde un sujet pour la première
  fois, et, après un rapport écrit, de n'en donner que la conclusion en quelques lignes et le chemin.
- 28 novembre 2026 — **L'agent sait, en entrant, si le dossier a son index.** Au premier pas et à chaque demande,
  il lit si le dossier a son index de code (alors il s'en sert d'abord) et quels dossiers dedans ont le leur. Il
  n'indexe plus de lui-même : seulement quand tu le demandes, avec `estimate` d'abord. Les textes sont les clés
  `index.*` de `templates/teammate/prompts/texts.json`.
- 28 novembre 2026 — **Un « oui, vas-y » voit ce qu'il accepte.** Ce que tu tapes après ton premier message part du
  terminal comme une consigne ; un tour ouvert ainsi la voit maintenant, comme une demande, avec la dernière réponse
  de l'agent en entier (jusqu'à 6 000 caractères au lieu de 2 000, qui coupaient une proposition en deux).
- 28 novembre 2026 — **Quitter le terminal marche toujours.** Pendant un tour qui ne finit pas, le premier Ctrl-C
  l'arrête, le deuxième dit comment quitter, le troisième quitte ; Ctrl-D et `/quit` quittent quel que soit l'état.
- 28 novembre 2026 — **L'éditeur de graphes s'ouvre dans l'IDE, en lecture.** Depuis la liste des graphes d'un dépôt
  (lien « éditeur »), un outil se lit comme les maquettes le dessinent : la vue Simplifié, qui cache la plomberie, et la
  vue Édition, où chaque nœud montre ses ports `nom : type` (pastille pleine : branché ; creuse : libre) et la valeur de
  ses entrées libres ; un clic sur un port allume ceux qui peuvent s'y brancher. Sous le graphe : le nœud choisi, sa
  déclaration et le formulaire des réglages du fichier. Ce qui n'est pas encore là (enregistrer, modifier les valeurs,
  ouvrir un nœud-graphe, le diff, la vérification des types) reste à sa place, grisé, avec « bientôt ». Les ports d'un
  `Route` et des règles sont maintenant ceux que leur configuration déclare.
- 28 novembre 2026 — **Cocher la dernière tâche et clore le plan, d'un seul appel.** Un `edit_plan` qui marque un
  item fait et clôt le plan dans le même appel fait les deux ; avant, la clôture passait d'abord, l'item ne trouvait
  plus de plan, et l'agent perdait trois appels à réparer. Un appel refusé ne clôt plus rien.
- 28 novembre 2026 — **L'hôte dit son époque.** Chaque hôte tire un identifiant à son démarrage, le rend dans
  `/sante` (`epoch`) et ouvre chaque abonnement à son flux par une trame `event: host` qui le porte, avec son `pid`.
  Un client qui reprend le flux après une relance voit que les numéros sont d'une autre série et repart de zéro.
- 24 novembre 2026 — **Le compteur « appel N du tour » se voit pendant chaque outil**, même dans une fenêtre où l'en-tête
  du dépôt ne tient pas à côté : l'en-tête cède la place, puis le contexte.
- 24 novembre 2026 — **Un tour commence par ce que la mémoire longue sait de sa demande.** Quand le backend de code
  déclare sa mémoire (`bilans.memoire`, comme le `rag3db.json` de Lucie vers `memoire-longue`), le premier pas d'un tour
  ouvert par une demande reçoit ce qu'elle en tient (fiches et apports, ceux de toi et des autres agents), avec leur
  source, et rien quand elle n'a rien de proche. Cela ne dépend pas de la ligne `"imports"`, qui donne à l'agent ses
  propres outils de mémoire. Un dossier neuf (le gabarit livré) ne déclare pas de mémoire : pas de rappel. Le rappel
  est le graphe `templates/teammate/graphs/at_turn_start.mmd` ; ta copie le change sans rebâtir.
- 24 novembre 2026 — **Le nom d'un outil et sa cible restent toujours lisibles** sous l'animation Glitch, même quand
  la cible contient des points de suspension : seul le verbe « travaille… » se brouille.
- 24 novembre 2026 — **Chaque fichier cartographié garde sa part des faits, et ils traversent les pas.** Le bloc
  « Previous step » prend ses lignes « nom — chemin:ligne » à tour de rôle dans chaque résultat d'index (12 au plus par
  fichier, `max_facts_per_file`), sans les en-têtes `file_scope`, et garde après elles celles du pas d'avant tant qu'il
  reste de la place : un fait du premier pas est encore là au troisième.
- 24 novembre 2026 — **Un pas plein écrit ce qu'il a trouvé avant de finir.** Quand le contexte d'un pas est plein et
  qu'il a lu du code, son `step_done` est refusé une fois tant qu'il n'a pas écrit, dans sa réponse, les noms, chemins
  et lignes qu'il compte utiliser ensuite ; cette note passe au pas suivant. La règle est dans
  `templates/teammate/graphs/at_step_done.mmd` (`write_findings_first`), et ta copie peut la changer sans rebâtir. La mesure du 24 au matin
  (16 noms absents en médiane, puis 5) a montré que cette règle n'a pas eu à jouer : c'est une ceinture pour le modèle
  qui se tait. Le gain vient du refus « contexte plein » lui-même, qui fait déjà écrire, et de cette note, qui passe
  désormais entière au pas suivant.
- 24 novembre 2026 — **Un hôte qui ne sert aucun thème n'arrête plus le terminal.** Il le dit et passe en texte
  brut ; un nom de thème inconnu reste refusé, avec la liste des thèmes de l'hôte.
- 24 novembre 2026 — **Le backend de code livré garde par défaut les faits de l'index d'un pas à l'autre.** Son
  manifeste déclare le nœud `PreviousStep` (`teammate.carry_over_node`) : un pas qui a cartographié le code par
  `outline` ou cherché par l'index laisse au suivant ses lignes « nom — chemin:ligne ». Un dossier déjà attaché garde
  son manifeste : ajoute la ligne à la main, ou rouvre-le.
- 24 novembre 2026 — **Une conversation n'affiche plus les lignes d'une autre.** En `--plain`, une conversation neuve
  sans demande montrait les messages d'une autre conversation du même hôte ; elle n'affiche plus que les siens, et sans
  demande ni tour à suivre, elle le dit et rend la main.
- 24 novembre 2026 — **Les outils d'index disent à l'agent quand s'en servir.** La description de `usages` dit qu'il
  vérifie un nom avant de le citer (où il est défini, qui l'appelle, dans tout le dépôt), et celle d'`outline` dit ce
  qu'il ne voit pas et quel outil le voit. Un dossier déjà attaché garde ses descriptions : elles arrivent avec un
  dossier neuf, ou en recopiant les deux gabarits.
- 24 novembre 2026 — **« Mes tours d'abord » : le rappel cherche aussi les autres conversations de l'agent.** Le
  rappel automatique d'un tour (`recall_for_request`) rend un fait que l'agent a dit dans une autre de ses
  conversations : les tours signés de sa clé, hors de la conversation en cours, pèsent juste sous les tours résumés de
  celle-ci. Jamais le tour d'un autre agent, jamais la fenêtre active ; `own_turns: false` l'éteint.

- 24 novembre 2026 — **Ce que l'index a trouvé passe au pas suivant.** Quand un pas de l'agent a cherché par
  l'index (`search_code`, `usages`, `callees`, `impact`, `outline`) ou par `grep_files`, le bloc « Previous step » du pas d'après garde les
  lignes « nom — chemin:ligne » qu'il a rendues, avant toute prose, avec la consigne de les citer telles quelles :
  l'agent qui écrit son rapport dans un pas neuf ne les invente plus de mémoire. La liste des outils et le nombre de
  lignes se règlent dans le nœud `previous_step` (`fact_tools`, `max_facts`).
- 24 novembre 2026 — **Le terminal dit qui a écrit une consigne.** Un message posé par un autre agent, par exemple
  pendant la nuit sans écran, s'affiche sous le nom de cet agent (ou « un agent ») et non plus sous « toi ».
- 24 novembre 2026 — **Un pas de l'agent peut remplir une part de la fenêtre de son modèle.** La borne de contexte
  d'un pas n'est plus 64 000 jetons pour tout modèle : c'est le plus grand de `teammate.step_context_tokens` et d'une
  part de la fenêtre que le modèle annonce (`teammate.step_context_share`, un quart par défaut), soit environ 262 000
  jetons pour une fenêtre d'un million. Une recherche longue n'est plus coupée au milieu.
- 24 novembre 2026 — **Une conversation rouverte garde l'ordre de ses tours.** À `--continue`, « ✓ N fichier(s) dans
  ton dossier » vient après les mots de l'agent qui les a écrits, comme en direct.
- 24 novembre 2026 — **Les règles qui refusent un `step_done` muet sont un fichier.** Le tour sans un mot pour toi, et
  le `step_done` de clôture juste après des outils sans réponse, se décident dans
  `templates/teammate/graphs/at_step_done.mmd` et sa table `at_step_done.json` : ta copie dans
  `~/.config/rag3weaver/templates/teammate/graphs/` les change, relue à chaque pas, sans rien rebâtir. Le texte du
  refus est la clé `step_done.text_first` de `texts.json`.
- 23 novembre 2026 — **Ton accord arrive à l'agent pendant qu'il travaille.** Quand tu dis oui à une carte, l'accord
  de l'hôte (la racine ouverte, la commande à relancer) arrive en tête du prochain résultat d'outil, dans le pas en
  cours, au lieu d'attendre le pas suivant.
- 23 novembre 2026 — **Le terminal reçoit de nouveau les messages qui suivent la demande.** La porte choisie au lancement
  part avec la demande qui ouvre la tâche, et plus avec les consignes suivantes, que l'hôte refusait.
- 24 novembre 2026 — **Le terminal lit son thème chez l'hôte.** Il n'embarque plus aucun thème : il lit
  `/ide/theme/<nom>.json` en même temps qu'il résout le dépôt, et la liste de `/theme` vient de `/ide/themes.json`. Un
  thème ajouté sous `templates/themes/` sert donc l'IDE et le terminal sans rebâtir le terminal.
- 23 novembre 2026 — **Un chemin que tu écris se lit sans carte, pendant dix minutes.** Quand ta demande cite un fichier
  ou un dossier hors du projet, l'agent peut le lire tout de suite : l'hôte lui en ouvre le dossier en lecture seule,
  pour dix minutes, et le dit en une ligne. Seuls tes mots comptent, jamais un chemin venu d'un agent ou d'un fichier
  lu ; les dossiers protégés restent fermés. `teammate.mentioned_path_grant_min` règle la durée (0 l'éteint).
- 23 novembre 2026 — **Un worktree de ton dépôt part de son index.** Quand tu ouvres un worktree d'un dépôt déjà
  indexé, sa base est une copie de celle du dépôt (instantanée sur un disque qui sait copier par référence, comme
  btrfs), puis sa montre rattrape la différence de branche : la recherche, `usages` et `impact` répondent tout de
  suite, sans index refait.
- 23 novembre 2026 — **L'avancement et la fin d'un index se voient de nouveau à chaque relecture de l'état.** L'hôte
  ne garde entre deux lectures que l'état d'un index posé ; un index en cours se relit à chaque fois.
- 23 novembre 2026 — **L'agent répond toujours à la fin de son tour, à une personne comme à un agent.** Sa phrase
  d'annonce n'est plus prise pour la réponse : après son dernier outil, il écrit la réponse entière (les commandes
  exactes, l'explication) avant de clore. Et une question posée par un agent superviseur reçoit sa réponse comme
  celle d'une personne : un `step_done` muet juste après un outil y est refusé aussi.
- 23 novembre 2026 — **L'agent d'un dépôt peut lire et écrire ta mémoire longue.** Le manifeste d'un backend importe
  des outils d'un autre backend : `"imports": [{"backend": "<manifeste de la mémoire>", "tools": ["recall_fiches",
  "get_fiche", "put_fiche"]}]`. L'agent les voit à côté des siens, et ses écritures sont signées de sa clé. Rien ne
  s'importe sans cette ligne, et c'est toi qui choisis les outils.
- 23 novembre 2026 — **Ce que tu écris pendant que l'agent travaille lui arrive tout de suite.** Un message envoyé
  pendant ses appels d'outils arrive en tête du résultat de l'outil suivant, dans le même pas, au lieu d'attendre le
  pas d'après. Et l'agent se sert de l'index d'abord : une question sur le code commence par `search_code`, une
  modification par `usages` et `impact`.
- 23 novembre 2026 — **Le terminal de l'agent part en mode auto.** Chaque demande et chaque consigne demandent la porte
  « bac » (l'agent avance, les règles vérifient), comme l'IDE ; `--gate judge` ou `--gate cards` en choisissent une
  autre au lancement. Avant, une tâche ouverte du terminal gardait une carte par commande.
- 23 novembre 2026 — **L'agent ne parle plus deux fois dans le terminal.** Quand son texte s'est affiché en direct
  (une annonce avant un outil, puis sa réponse), la copie que l'hôte pose en fin de pas ne s'affiche plus ; elle sert
  à rouvrir la conversation.
- 23 novembre 2026 — **Un projet neuf est indexé sans qu'on le demande.** Un dossier que l'hôte a créé à
  l'ouverture (« crée-moi une app ») reçoit son index en fond dès que le premier tour y apporte du code, et la boîte le
  dit en une ligne : la recherche par le sens, `usages` et `impact` y marchent tout de suite. Pour un dépôt existant
  sans index, l'agent sait qu'il doit estimer puis indexer avant de chercher dans un code qu'il ne connaît pas ;
  l'index y reste une proposition, que tu peux refuser.
- 23 novembre 2026 — **L'agent écrit dans ton dossier, garde ta branche, et t'explique la fin de son travail.** En
  place, il n'est plus refusé sur les fichiers du dossier que tu as ouvert (refusé, il contournait : une branche à lui,
  un fichier encodé à la main, qui a corrompu une page). S'il change quand même ta branche, l'hôte le dit en une ligne,
  avec la commande pour revenir. Et le `step_done` qui clôt un tour, après un travail par outils, attend un texte écrit
  après le dernier : l'explication de fin de tour arrive, sans commentaire à chaque pas d'un plan.
- 23 novembre 2026 — **Le saut d'appel de la recherche est éteint par défaut.** Mesuré sur le jeu de questions du
  banc : il ne gagnait aucune question et en faisait reculer six, en insérant des appelants qui partagent les mots de
  la requête plutôt que celui où vit la cause. Le nœud reste déclaré dans `search_workspace.mmd`
  (`CallersHopNode(from=0, …)`) : `from=3` le rallume dans ton gabarit. Pour remonter d'un symptôme à sa cause, `usages`
  depuis le premier résultat y mène.
- 23 novembre 2026 — **L'état de l'hôte se lit sans relire tous les index.** Il garde l'état de l'index de chaque dépôt
  ouvert jusqu'à ce qu'un événement de ce dépôt dise qu'il a changé, ou qu'il soit rouvert : l'arrivée sur un chat de
  l'IDE ne paie plus la relecture de chaque index (6,5 s avec 84 dépôts).
- 23 novembre 2026 — **Un agent seul travaille directement dans ton dossier.** Plus de copie cachée : ses outils, ses
  commandes (`npm run dev`), ses chemins sont les tiens. À la fin de chaque tour, l'hôte commite sur ta branche
  courante ce que le tour a changé, et seulement cela : tes modifications d'avant restent non commitées, et une ligne
  le dit (un fichier changé par toi et par le tour part dans le commit, nommé) ; rien pendant une fusion ou un rebase.
  Fermer la tâche ne touche ni ton dossier, ni son `.git`, ni ta branche. La copie (`teammate.workspace: copy`) reste
  pour plusieurs agents sur le même dépôt : une seconde tâche ouverte sur lui part en copie.
- 23 novembre 2026 — **L'invite de l'agent est un gabarit que tu modifies sans rien relancer.** Ses textes (l'invite
  de l'équipier, la consigne de tête, le refus d'un `step_done` sans texte, la règle « ne signe rien ») sont des
  fichiers livrés sous `templates/teammate/prompts/` ; ton propre fichier, `~/.config/rag3weaver/templates/teammate/
  prompts/<nom>.md`, prend leur place, relu à chaque pas : tu changes une phrase, le tour suivant la prend. Les
  variables s'écrivent `{$nom}`. Le message de chaque pas et les relances de l'équipier sont dans `texts.json`, une clé par phrase : ton fichier n'a qu'à nommer celles que tu changes.
- 23 novembre 2026 — **L'agent te répond avant de dire qu'il a fini.** Son invite commence désormais par ta consigne : un court passage en clair au début de la conversation (en répondant d'abord à ce que tu as écrit), à chaque remarque importante, et en fin de tour pour expliquer ce qu'il a fait en termes de logique générale, et de logique métier quand le projet en a (ce que ça change pour toi ou pour le domaine, pas la liste des fichiers, que l'hôte donne déjà) ; tu ne lis que ce texte, jamais les arguments de ses outils (sans elle, le modèle ne rendait que des appels d'outils). Dans un tour que tu as ouvert, s'il veut
  clore son étape sans t'avoir écrit un mot, l'hôte le lui refuse aussitôt et il écrit sa réponse dans le même appel :
  plus de pas relancé ni de juge d'une minute pour un « bonjour ». S'il s'obstine, le tour finit sur une ligne claire
  (« l'agent n'a pas répondu ; reformule ou réessaie »), jamais sur la description qu'il se faisait de son travail. Pour Gemini 3, l'hôte n'envoie plus de température (le guide de Google demande de garder la sienne, 1,0 ; en dessous, il peut boucler) ni de niveau de réflexion bas, qui l'éteignait : le modèle réfléchit de nouveau.
- 23 novembre 2026 — **Le terminal de l'agent démarre sans attendre l'état entier de l'hôte.** Il trouve ton dépôt et sa
  branche par une seule question à l'hôte, au lieu de relire tout son état (6,5 s avec 84 dépôts, deux fois au
  démarrage).
- 23 novembre 2026 — **Ouvrir un dossier ne fait plus attendre l'état entier de l'hôte.** L'hôte publie son état sur le
  flux en fond, après la réponse, au lieu de le recalculer pendant l'ouverture (7 s avec 84 dépôts).
- 23 novembre 2026 — **Désigner un dépôt ne fait plus attendre l'hôte.** La résolution d'un dépôt par son nom ou son
  chemin lit la table des dépôts attachés au lieu de recalculer tout l'état de l'hôte (6,5 s avec 84 dépôts), et dit
  la branche du dépôt trouvé.
- 23 novembre 2026 — **Ce que le modèle a vraiment répondu, appel par appel.** Chaque appel au modèle garde, dans le
  journal de son run, ce que le fournisseur a rendu tel quel : le texte, la réflexion, les appels d'outils avec leurs
  arguments, la raison de fin et l'heure du premier et du dernier morceau (borné, la coupe dite).
  `rag3weaver-backend trace <conversation>` l'imprime, une ligne JSON par appel, pour comparer ce que le modèle a dit
  à ce que la vue a montré.
- 23 novembre 2026 — **« Mes fiches » : la recherche structurée filtre par son auteur.** Toute recherche bâtie sur
  `search_structured` (dont `recall_fiches` et `recall_apports`) prend `author` (« me », la clé d'un agent, ou « * »)
  et `swarm` (« mine », un nom, ou « * ») ; « me » est l'agent pour qui l'appel est fait, donné par l'hôte. Le filtre
  d'auteur s'ajoute à celui de l'appelant, sans le remplacer ; `swarm` est accepté avant que les swarms existent.

- 23 novembre 2026 — **L'agent te parle, et dans les mots de ton dossier.** Relancé parce qu'il n'avait rien écrit,
  il sait maintenant que seul le texte de sa réponse t'est montré ; s'il reste muet malgré tout, tu lis au moins ce
  qu'il a dit avoir fait. Il sait aussi que son arbre de travail n'est pas ton dossier : une commande ou un chemin
  qu'il te donne vise ton dossier, et un chemin de son arbre dans ce qu'il t'écrit devient celui de ton dossier.
- 23 novembre 2026 — **Un projet fait par un générateur atterrit entier dans ton dossier.** Ce que les commandes de
  l'agent créent (`npm create vite` : `package.json`, `index.html`, `src/main.jsx`, `vite.config.js`…) atterrit avec
  ce qu'il a écrit, le `.gitignore` du projet respecté : ton projet se lance. Seul un dossier qui apporte des centaines
  de fichiers d'un coup (dépendances, build) reste dehors, et une ligne le dit sans rien te demander. Un tour qui ne
  change rien ne liste plus les fichiers d'un tour d'avant.
- 23 novembre 2026 — **L'agent te parle en écrivant, et ne signe pas son travail.** Son invite lui dit que tu lis le
  texte de sa réponse, au fil de l'écriture, et plus l'outil de compte rendu, qui ne t'arrivait qu'entier, à la fin :
  il dit ce qu'il va faire quand ça aide, et répond à la fin du tour. Et ce qu'il produit t'appartient : ni nom, ni
  logo, ni couleurs, ni « propulsé par » de lui, de son modèle, de son fournisseur ou d'une autre IA, sauf si tu le
  demandes ; le nom du modèle et du fournisseur viennent de la session.
- 23 novembre 2026 — **Les mots de l'agent arrivent entre le début et la fin de leur tour.** Le flux de l'hôte relaie
  les événements du run et ses mots par un même fil : un mot ne passe plus avant le début de son run ni après sa fin.
  Mesuré bout à bout sur un pas de 300 mots : 132 à 162 mots arrivaient après la fin, il n'y en a plus aucun.
- 23 novembre 2026 — **« Mes tours » : une lecture filtre par son auteur.** `search_turns` prend `author` (« me »,
  la clé d'un agent, ou « * ») et `swarm` (« mine », un nom, ou « * ») ; « me » est l'agent pour qui l'appel est fait,
  donné par l'hôte et jamais par l'appelant. `swarm` est accepté avant que les swarms existent, et la réponse dit qu'il
  n'a rien filtré. Un script de graphe qui déclare `caller` dans ses entrées reçoit la clé de cet agent.

- 23 novembre 2026 — **Un tour ne finit plus sans un mot pour toi.** Si l'agent a travaillé (fichiers écrits, commandes)
  puis fermé son étape sans t'écrire une phrase, il est relancé une fois pour te dire ce qu'il a fait et ce qui reste :
  fermer une étape n'est pas une réponse.
- 23 novembre 2026 — **La réflexion du modèle arrive à part, et ne se mêle plus à sa réponse.** Un modèle Google
  demande désormais ses résumés de pensée (des phrases courtes et titrées, « **Calculating Domino Tilings** … ») à
  l'effort voulu : ils partent vers l'affichage de la réflexion, jamais dans la réponse que le modèle relira au tour
  suivant, et la signature de ses appels d'outils repart telle qu'elle est venue. Le réglage `Thoughts::Hidden` garde
  l'ancienne façon (l'effort seul, sans résumé).
- 23 novembre 2026 — **Chaque appel au modèle dit la taille du contexte et les jetons déjà comptés.** Le flux d'un
  run donne, à chaque appel, le plafond de contexte du modèle, les jetons envoyés, reçus et en cache depuis le début de
  la conversation et depuis sa dernière réduction (gardés avec elle, même après une reprise), et, pour une réponse
  vide, sa raison en clair et si le pas reprend : de quoi écrire « contexte 9,8 k / 1 M · cumul 142 k ».
- 23 novembre 2026 — **Une réponse vide du modèle dit pourquoi, et le travail reprend.** Quand le modèle rend un
  appel sans texte ni outil, la boîte de l'agent le dit avec sa raison (« coupée à la limite de sortie », la fin
  donnée par le fournisseur, les jetons de réflexion) et le pas suivant reprend, au lieu d'un pas fini en silence. Une
  réponse coupée est relancée en disant d'écrire un grand fichier en plusieurs fois. Les faits du tour (fichiers
  changés, commits) se disent aussi après une simple instruction.
- 23 novembre 2026 — **L'agent de code écrit de longs fichiers sans être coupé.** Sa limite de sortie par appel
  passe de 4 096 à 40 000 jetons (`teammate.max_output_tokens` dans le gabarit de code), bornée par le maximum que le
  modèle déclare ; un modèle qui réfléchit ne remplit plus tout son budget avant d'avoir écrit un mot.
- 23 novembre 2026 — **Le terminal de l'agent reste « au travail » jusqu'à la fin du tour.** De ta demande jusqu'à la fin
  du tour, l'animation de travail tourne et dit ce qui se passe : « le modèle réfléchit… (42 s) », puis « relecture
  du tour… » pendant que l'hôte relit le travail. Plus d'invite au repos pendant un long appel au modèle. « Le modèle
  répond » ne se dit plus avant que son texte arrive.
- 23 novembre 2026 — **La réflexion de l'agent défile comme l'affichage d'une gare.** À côté de l'animation, elle glisse
  de droite à gauche, un mot à la fois, à vitesse de lecture, la suite entrant à droite ; sa fin se lit toujours.
  `--still` (ou `--steps`) garde la phrase fixe.
- 23 novembre 2026 — **La ligne d'état du terminal dit où en est le tour.** Pendant qu'un outil tourne, elle dit
  l'outil, sa cible et « appel 2 du tour » ; texte et outils gardent leur ordre dans le fil, avec ou sans `--steps`.
- 23 novembre 2026 — **Le texte de l'agent ne se coupe plus en deux dans le terminal.** À la fin d'un tour, la vue garde
  son texte ouvert jusqu'à un court silence : un dernier mot arrivé après la fin du run continue le même paragraphe.
- 23 novembre 2026 — **Le terminal de l'agent ne montre plus que ce qui te parle.** Par défaut, le texte de l'agent
  vient sans préfixe, ce qui a atterri tient en une ligne (« ✓ 17 fichier(s) dans ton dossier »), la liste des
  fichiers et ce que les commandes ont laissé hors du commit passent sous Ctrl-O, aucune ligne de l'hôte n'encombre
  le fil, et la ligne d'outil s'efface à la fin du tour. `--steps` garde tout comme avant.
- 23 novembre 2026 — **Le terminal de l'agent montre son contexte.** À droite de la ligne d'état, en sourdine : le
  contexte envoyé au dernier appel du modèle et sa part lue en cache (« contexte 10,1 k / 1 M · 6,2 k en cache »),
  jamais un cumul, puis le cumul depuis la dernière compaction. Chaque compaction se dit dans le fil : « contexte
  réduit : la fenêtre 3 est résumée ; elle pesait 12,4 k, le contexte passe de 96,1 k à 84,0 k ».
- 23 novembre 2026 — **Le terminal de l'agent dit vrai sur ce que fait un tour.** Une réponse vide du modèle a sa
  propre ligne, « réponse vide du modèle : le budget de sortie est épuisé (MaxTokens) », à la place du dernier outil
  qui semblait se répéter ; le rang d'un appel compte les appels de son tour (« appel 2 sur 5 du tour 3 ») ; le
  journal de séance garde, pour chaque appel, son tour, son rang, son outil, son identifiant chez l'hôte et ses
  arguments, à confronter au journal de l'hôte.
- 23 novembre 2026 — **Échap dans le terminal de l'agent : une pression, une action.** Il ferme d'abord la visionneuse,
  sinon efface le texte saisi, sinon arrête le tour en cours (de l'envoi à sa fin) ; au repos, il ne fait rien et
  n'envoie plus d'arrêt qui stoppait le tour suivant. Échap maintenu ne compte que pour une pression. Ctrl-G et Ctrl-C
  suivent la même règle.
- 23 novembre 2026 — **Un tour arrêté se dit dans le terminal de l'agent.** Après Échap ou Ctrl-C, la vue dit « tour
  arrêté : 2 fichier(s) déjà dans ton dossier » (ou « rien n'a encore changé »), d'après ce que l'hôte a fait atterrir,
  et plus « il a fini sans répondre ».
- 23 novembre 2026 — **Le terminal de l'agent laisse entrevoir la réflexion du modèle.** Pendant qu'il réfléchit, la
  ligne de l'animation montre les derniers mots de sa réflexion, estompés et en italique, jamais écrits dans
  l'historique ; sa réponse prend leur place, et Ctrl-O relit la réflexion entière. Sans réflexion rendue par le
  modèle, l'animation reste la même.
- 23 novembre 2026 — **L'arrêt arrête vraiment.** Échap ou Ctrl-C pendant un tour coupe tout de suite l'appel en
  cours : une commande au premier plan est tuée avec ses enfants, une attente rend la main, et le modèle n'est plus
  appelé. Ce que le tour avait déjà écrit atterrit dans ton dossier, dans un commit dit « tour interrompu », et la fin
  du tour dit qui l'a arrêté et quels fichiers ont atterri. L'arrêt ne vaut que pour le tour en cours : ton message
  suivant passe normalement. Une commande lancée en fond continue de vivre avec sa tâche.
- 23 novembre 2026 — **L'agent de code va au bout, sans carte, et son travail arrive dans ton dossier.** Ce qui
  s'est posé cette nuit, en un paragraphe :
  - **un projet neuf travaille en mode auto** dès sa première demande, et le niveau de la porte se choisit au
    lancement (`bac`, `judge`, `cards`, `bac` par défaut au terminal) : à `bac`, toute commande que le bac lance passe ;
    un chemin hors du projet est refusé par une phrase à l'agent (« hors de ton projet »), sans carte ; écrire un
    fichier par les outils de code ne demande jamais d'accord, à aucun niveau ;
  - **le travail arrive dans ton dossier à chaque tour** : l'hôte commite lui-même ce que l'agent a écrit et ce qu'il
    a changé dans les fichiers suivis (signé `rag3weaver`, jamais l'identité du poste), puis l'amène en avance rapide ;
    ce que des commandes ont produit (`node_modules`, `dist`) n'est pas ajouté d'office et c'est dit ; un tour de plus
    de 300 fichiers n'atterrit pas en silence ; un dossier **sans git** reçoit aussi le travail, recopié, sans écraser
    un fichier que tu as changé entre-temps ; un dossier vide reçoit son premier commit à l'ouverture ;
  - **chaque tour dit ses faits** : les fichiers modifiés (ou « aucun fichier modifié dans ce tour ») et les commandes
    en échec, d'après git, à côté de ce que l'agent affirme ;
  - **l'agent se souvient de la conversation** : un tour reçoit les tours d'avant (les huit derniers en entier) ;
  - **une commande manquante se dit** (« commande introuvable : pytest … installe-la dans l'environnement du projet,
    puis relance »), une ligne de shell complète passe à `bac` (redirection, joker), les commandes trouvent ce que ton
    terminal trouve (le `PATH` du shell de connexion), et un serveur lancé en fond ne bloque plus la commande
    suivante ; il s'arrête avec sa tâche.
- 23 novembre 2026 — **Une session d'indexation abandonnée ne bloque plus le dépôt.** Une synchronisation dont le
  processus est mort (un index échoué, un hôte relancé) est reprise d'office à l'ouverture suivante, et c'est dit ;
  une recherche sur un index resté incomplet le dit en tête de sa réponse.
- 22 novembre 2026 — **Seul un oui humain accorde, et l'entrée humaine tient en un geste.** Une carte n'est accordée
  que par un oui signé de l'utilisatrice ; un oui d'agent est gardé mais n'accorde pas. `rag3weaver-backend ide --open`
  ouvre l'IDE déjà reconnu, l'entrée « rag3weaver » du menu fait de même, et la reconnaissance dure un an dans le
  navigateur ; le terminal porte le titre de ce que tu tapes.
- 23 novembre 2026 — **L'hôte sert la barre des agents.** `/ide/agents` donne pour chaque agent son état, sa dernière
  activité, l'étape de son plan, le dernier message de chaque contact et ses agents fermés ; un agent fermé se rouvre
  avec sa conversation, un agent se duplique sur une branche neuve, et un message entre agents est un événement du
  flux de l'IDE. L'affichage de la barre vient avec les lots de l'IDE.
- 23 novembre 2026 — **Les tours se trouvent aussi par leur sens.** L'entité `Turn` de la mémoire déclare le signal
  vectoriel par défaut : `search_turns` cherche par les mots et par le sens. `put_turn` garde l'id de la ligne de
  boîte dont vient le message (`line_id`), rendu par `list_turns` et `search_turns`.
- 23 novembre 2026 — **Chaque outil dit combien de temps ont pris ses nœuds.** La réponse de tout outil porte
  `metadata.timings_ms` : la durée de chaque nœud de son graphe, en millisecondes, et le total du run. Un banc ou
  l'IDE la lisent telle quelle, sans instrumenter l'outil ; elle n'entre pas dans le texte que lit le modèle.
- 23 novembre 2026 — **Le rappel automatique d'un tour.** `recall_for_request` cherche, pour la demande du tour, les
  tours des fenêtres déjà résumées (jamais un passage encore en clair), puis les apports L1, puis les fiches ; il les
  fusionne par rang pondéré et rend les meilleurs passages en entier, dans un bloc étiqueté « Rappel automatique » que
  l'hôte pose en dernier dans le contexte, ou rien sous son seuil. Mode `direct` : la demande telle quelle, sans appel de
  modèle. Il filtre par `author` (« me ») et accepte `swarm`.

- 23 novembre 2026 — **Plus de nombre nu à côté d'une commande dans le terminal de l'agent.** La ligne d'un appel
  dit l'outil et son argument (`» run_command ls -la`), sans le numéro qui se lisait comme un nombre de répétitions ;
  l'aperçu dit « Ctrl-O pour tout voir », et la visionneuse « appel 2 sur 5 ».
- 23 novembre 2026 — **La recherche de code remonte l'appelant de ses premiers résultats.** Un symptôme nomme ce
  que sa cause appelle : « save file fts flush sync » trouvait `flush_blob_store`, mais pas `commit_lot_after_native`,
  qui l'appelle et n'en dit qu'un, par son appel. `search_code` suit maintenant un appel en arrière depuis ses trois
  premiers résultats : les deux appelants qui recoupent le mieux la requête se rangent juste après leur source, marqués
  « via call ». Le saut est déclaré dans le gabarit (`CallersHopNode`, `from=0` l'éteint).
- 23 novembre 2026 — **La vue du terminal dit ce qui a changé, comme `--plain`.** Les fichiers modifiés dans le tour
  et ce que les commandes ont laissé hors du commit s'y lisent ; un tour où l'agent n'a pas écrit de texte répond par
  son étape faite ; le premier commit d'un dossier neuf se dit au départ, et l'en-tête dit « conversation ».
- 23 novembre 2026 — **Dans le terminal de l'agent, Ctrl-C arrête le tour, pas la séance.** Pendant que l'agent
  travaille, Ctrl-C l'arrête comme Échap ; au repos, un premier Ctrl-C dit « Ctrl-C encore pour quitter » et un second,
  dans les deux secondes, quitte. Un tour dont le travail a atterri dans le dossier n'est plus dit « fini sans
  répondre », et l'aide montre `--repo`, `--task` et `--continue` comme options.
- 23 novembre 2026 — **Un modèle sans prix devient une carte dans le fil, et le plafond approché se dit.** Au lieu
  d'une erreur : « ce modèle n'a pas de prix : je le cherche sur la page du fournisseur, ou tu le donnes ? ». Cherché,
  le prix arrive avec sa source, à accepter d'un clic ; donné, il tient en trois champs ; écrit, le message refusé
  repart seul. À 50 %, 80 % et au plafond du mois, l'agent le dit d'une phrase et le fil en garde une ligne, une fois
  par seuil et par fil.
- 23 novembre 2026 — **Un prix manquant se donne d'un oui.** Un modèle sans prix n'est plus seulement refusé : le
  refus nomme le modèle (`missing_price`), et un prix s'écrit dans `prices.json` par `POST /ide/prices`, à partir du
  jour, avec sa source, sur la seule signature de l'utilisatrice ; un agent, le jeton de l'hôte ou un corps qui se dit
  humain n'écrivent rien. Au premier appel, le fichier de prix par défaut se pose entier : un appel au même instant le
  trouvait vide et refusait tous les modèles.
- 23 novembre 2026 — **Une mise à jour défaite après un redémarrage rend son plein texte.** Le retour arrière d'une
  migration, rejoué après un redémarrage de l'hôte, ré-indexe le texte rétabli : une ligne inconnue du cache de la
  session a son identifiant lu en base. Avant, elle était sautée sans un mot, et la recherche par mots rendait le
  texte défait.
- 23 novembre 2026 — **Un backend occupé se dit transitoire.** Un appel refusé parce qu'une fermeture, une
  réouverture ou une ouverture tient son backend (la maintenance nocturne du plein texte, par exemple) répond
  `transient: true` : un client sait qu'il peut recommencer. Avant, le texte disait « recommencez » et le champ disait
  le contraire.

- 23 novembre 2026 — **Une ligne survivante reste trouvable après de grosses suppressions dans un index vectoriel.** Après la suppression de presque toute une région, une ligne pouvait ne plus être rendue par aucune recherche (environ une fois sur cent) ; elle est maintenant rattachée au graphe.
- 23 novembre 2026 — **Un même arbre donne un même graphe, quelle que soit la taille des paquets de fichiers.** Un
  nom externe (`tempfile::tempdir()`, `std::to_string`, `queue.Empty`) devenait ou non un rendez-vous selon les autres
  fichiers indexés dans le même paquet, et un fichier édité seul s'en inventait à chaque resynchronisation : l'index
  dérivait au fil du travail. Un fichier décide maintenant seul, par sa langue et les dépendances que déclare son
  dépôt. Sur l'index de rag3db, les rendez-vous sont identiques en paquets de 2 048 et de 128. Les règles de l'analyse
  passent à 20.
- 22 novembre 2026 — **`rag3weaver-tty` démarre dans son dossier, sans argument.** Lancé sans `--repo`, il prend la
  racine git du dossier courant (ou le dossier), l'ouvre auprès de l'hôte s'il ne le connaît pas, et part dans une
  conversation neuve nommée par sa date ; `--continue` reprend la dernière, `--task` en nomme une. Il ne montre plus
  que la tâche demandée (ni le chat du dépôt, ni la carte d'une autre boîte), dit « tape ta demande, elle l'ouvrira »
  tant qu'elle n'existe pas, et dit ses refus en une phrase, tout de suite. En `--plain`, une carte qu'il ne peut pas
  répondre se dit, et il s'arrête au lieu d'attendre.
- 22 novembre 2026 — **Une demande de code partie de l'IDE demande le bac.** L'agent avance, les règles de la porte
  vérifient ; « Avancé » choisit, par projet, le juge ou une carte par commande. La page d'une tâche dit la porte en une
  ligne en tête de la boîte.
- 22 novembre 2026 — **L'IDE dit quand il n'est pas ouvert en ton nom.** Une page entrée avec le seul jeton de l'hôte
  (ce qu'un agent peut tenir) l'annonce en tête : ses « oui » ne compteront pas, et comment l'ouvrir depuis ton lanceur.
- 22 novembre 2026 — **La carte d'accord dit sa commande d'abord.** « L'agent veut lancer `git status` », puis pourquoi
  elle s'arrête, en mots (« dans un dossier protégé, pour cette fois ») ; plus de `run_command`, `protected` ni `once`.
- 22 novembre 2026 — **Les mots de l'habillage vivent dans le thème.** `templates/themes/labels/neutral.json` donne les
  libellés neutres (l'agent d'accueil s'appelle « Accueil »), et chaque thème peut les ajuster : `daemon` dit « le
  magicien du chaos ». Un seul jeu de clés pour l'IDE et le terminal.
- 23 novembre 2026 — **Un graphe cité lit les voisins de son propre gabarit.** Une citation `@graphs/…` se résout
  près du graphe qui cite, et non plus près du manifeste : un graphe livré lit ses voisins livrés, un graphe local
  les siens. Une mémoire dont les graphes viennent tous du binaire (`builtin:`) se charge sans copie locale et tient
  une pose ; le 22 novembre, une copie datée avait cessé de se charger après une pose.

- 22 novembre 2026 — **lucivy 4.5.0.** La fermeture d'un index attend désormais toutes ses fusions de fond : un
  index fermé ne voit plus un fil écrire dans son dossier après coup (les dossiers temporaires laissés par les tests).
  Le moteur de plein texte sait aussi compter un seul budget de fautes pour les mots d'une requête floue ; la
  recherche l'adoptera dans son propre lot, après la mesure du banc. Rien ne change par défaut.

- 22 novembre 2026 — **Un nom de type est un usage, à sa place, dans tous les langages.** En TypeScript, C, C++ et
  Go, le type écrit dans un paramètre, un retour, une locale ou un cast n'était relevé nulle part avec sa position :
  `usages` et `impact` ne voyaient pas les usages de type des corps, et ceux des signatures arrivaient sans colonne.
  En C#, une déclaration (`Widget x = w;`) cachait chaque `Widget` de sa méthode. `usages` d'un type rend maintenant
  chacun de ses sites, `fichier:ligne:colonne`. Les règles de l'analyse passent à 19.
- 23 novembre 2026 — **Un index vectoriel se crée et se supprime sur une table au nom spécial.** Une espace, un tiret ou un accent grave dans le nom de la table ou de l'index faisait échouer `CREATE_VECTOR_INDEX` et `DROP_VECTOR_INDEX` ; ces noms sont maintenant protégés dans les instructions que le moteur écrit.
- 22 novembre 2026 — **Une demande de code dans le chat d'un dépôt mène à sa tâche.** Quand l'agent du dépôt ouvre la
  tâche de code (`open_code_task`), le fil dit « → Ta demande continue dans la tâche … (branche …) » avec son lien, et
  la page y va d'elle-même.
- 22 novembre 2026 — **Le chat ne lie que les fichiers qui existent.** Un chemin cité dans le chat n'est un lien que
  si l'hôte l'a trouvé dans les fichiers du dépôt (`POST /ide/chemins`) ; un autre reste du texte. Un fichier introuvable
  se dit « Ce fichier n'existe pas dans … », plus « ReadFileNode ».
- 22 novembre 2026 — **Les tâches orphelines quittent le chat.** Le chat d'un dépôt ne montre plus les anciennes
  sessions dont le manifeste a disparu ; « Avancé » le dit en une ligne, « N tâches orphelines — voir ».
- 22 novembre 2026 — **Ouvrir un dossier mène au chat de ce projet.** Après « Ouvrir », l'IDE va droit au chat du
  dossier ouvert, la saisie prête, avec un mot d'accueil qui dit ce qui vient d'être ouvert et ce que l'agent peut y
  faire (lire, chercher, expliquer, modifier, lancer des commandes, en demandant avant ce qui sort du dossier).
- 22 novembre 2026 — **« Ouvrir un dossier » comprend `~`.** `~/essai-auto` s'ouvre dans le dossier personnel, dans
  l'IDE comme par `rag3weaver-backend open` ; un chemin relatif est refusé avec les deux formes attendues
  (`~/essai-auto` ou le chemin entier).
- 22 novembre 2026 — **La carte du terminal dit la racine demandée et le dossier protégé.** Quand l'agent veut un
  dossier hors de ses racines, la carte nomme la racine et son mode (« demande la racine … en écriture ») ; une racine
  large porte son avertissement en rouge vif (« ⚠ cette racine contient aussi : … »). Un oui s'inscrit « racine
  accordée par toi : … (écriture), durable », et une racine accordée par le juge se dit aussi, avec ta phrase. Un
  dossier protégé s'ouvre « pour cette commande seulement », avec la raison de l'agent.
- 22 novembre 2026 — **`usages` rend chaque site d'un nom, avec sa colonne.** Le graphe gardait une ligne par
  usager : la plus petite de ses sites, sans colonne. Chaque référence dit maintenant sa plage d'octets, lue sur son
  nœud par codeparsers, et le graphe porte une arête `OCCURS` par site. `usages` écrit chaque site
  `fichier:ligne:colonne` (la colonne comptée à partir de 1, comme la ligne), et le JSON les donne dans `sites`. C'est
  vrai en Rust, Python, TypeScript, Go, C, C++ et C#. Un type lu dans le texte d'une signature n'a pas de plage : il
  garde sa ligne. Un appel Python ne compte plus deux fois. Les règles de l'analyse passent à 18 : l'hôte repasse les
  bases à leur ouverture.
- 22 novembre 2026 — **Les commandes de fond de l'équipier ont une borne et un délai.** Une commande de fond sans
  `timeout_s` est arrêtée après 10 minutes, par son groupe de processus, et l'équipier reçoit « arrêtée après … (délai
  atteint) » avec la fin de sa sortie. Il peut choisir son délai, jamais au-delà du plafond du manifeste
  (`teammate.background.max_timeout_s`, 30 minutes par défaut), et « jamais » est réservé aux services. Au plus
  `teammate.background.max` commandes tournent à la fois dans une tâche (4 par défaut) ; au-delà, le refus le dit.
- 22 novembre 2026 — **Un nom tapé à une faute près donne sa déclaration d'abord.** « FuseResultNode » rend
  `FuseResultsNode` en tête, comme le nom tapé juste, au lieu de ses usages trouvés par sous-chaîne : sans nom exact,
  une requête d'un seul jeton cherche les noms à une faute près (distance d'édition, sur rag3db).
- 22 novembre 2026 — **Un nom qui contient un accent grave est lu et exporté juste.** Entre accents graves, deux accents graves de suite valent un accent grave dans le nom (`` `a``b` `` nomme a`b), comme dans le Cypher standard ; le nom stocké gardait les deux. L'EXPORT et l'IMPORT d'une base, et les instructions que le moteur écrit lui-même, doublent désormais l'accent grave d'un nom.
- 22 novembre 2026 — **La carte d'accord du terminal dit pourquoi elle s'ouvre.** Une commande que la porte du mode
  auto ne laisse pas passer seule porte sa classe en clair sur la carte : « supprime un fichier qui n'est sur aucun
  distant », « envoie hors de la machine ou installe des paquets », « touche une base », « touche le système »,
  « lit hors des worktrees ». Sans classe, la carte reste la même.
- 22 novembre 2026 — **Un COPY qui ignore les erreurs garde la première ligne d'une clé en double.** Sous `IGNORE_ERRORS`, quand deux lignes d'un fichier portent la même clé, le COPY garde maintenant toujours la première du fichier et signale l'autre ; il gardait celle que le fil de lecture le plus rapide avait apportée.
- 22 novembre 2026 — **Les dépenses du mois se lisent, et alertent.** L'outil MCP `usage_report` rend le mois (le
  total contre le plafond, la projection, puis par modèle, par jour et par appelant) ; `daemon_status` en donne la
  ligne ; « À intervenir » prévient à 50 %, à 80 %, au plafond, ou dès que la projection le dépasse. Un tour de chat
  que Lucie envoie elle-même passe le plafond et se compte, signé par l'hôte. Les scripts de mesure écrivent au même
  registre par `rag3weaver-backend usage record`, et demandent avant un appel payant par `usage check`.
- 22 novembre 2026 — **La carte d'accord d'une racine dit ce qu'elle ouvre.** Dans l'IDE, une demande d'ouvrir une
  racine montre la racine et son mode en clair, l'avertissement d'une racine large bien en vue (« cette racine contient
  aussi : … »), ou la raison d'une racine protégée — plus le JSON brut des arguments.
- 22 novembre 2026 — **Remplacer des vecteurs coûte dix fois moins.** Une ligne qui porte déjà un vecteur et en
  reçoit un neuf (un contenu changé, un modèle changé) ne passe plus par NULL une ligne à la fois : tout le paquet part
  en une instruction, comme les lignes nées sans vecteur. Le défaut du moteur qui l'imposait depuis le 3 octobre (un
  remplacement perdait des lignes du HNSW) ne tient plus, rejoué vert par la session du cœur. Deux instructions de 70 à
  80 ms par vecteur deviennent un lot à 7 à 10 ms par vecteur.
- 22 novembre 2026 — **Une fonction appelée par une méthode n'a plus sa classe pour usager.** `usages` et `impact`
  rendaient la classe (ou le bloc `impl`, ou la `struct` de même nom) parmi les usagers de ce que ses méthodes
  appellent, parfois deux fois et en « usage de type ». Une référence appartient maintenant au scope qui la contient :
  la méthode qui appelle, une fois, en appel. Une classe garde ce que son en-tête et ses champs nomment. C'est vrai en
  Rust, Python, TypeScript et dans les autres langages à classes.
- 22 novembre 2026 — **Une base analysée sous d'autres règles se repasse à son ouverture.** Chaque fichier
  indexé garde la version de l'analyse qui l'a fait (le commit de codeparsers, les règles, le gabarit). Seul un
  `index` entier la comparait : un hôte mis à jour rouvrait la base, ne reprenait que les fichiers changés sur le
  disque, et l'ancienne analyse restait. L'hôte relance maintenant l'index en fond de lui-même, en disant pourquoi.
  **Pendant cette repasse**, l'état de l'index (`analysis_repass`) et chaque réponse des outils de recherche disent
  « repasse de l'analyse en cours : n/N fichiers — la réponse porte sur l'analyse d'avant ».
- 22 novembre 2026 — **Un texte copié se retrouve tel quel.** La passe de la requête entière cherche une phrase de
  plusieurs mots à distance 0 : un `contains` flou ignorait les séparateurs et cherchait la phrase collée en un seul
  mot, à une faute près. Un jeton seul garde sa distance 1 ; une faute dans une phrase revient à la recherche par mots.
- 21 novembre 2026 — **Une indexation dit les liens qu'elle n'a pas pu poser.** Un lien dont un bout manque
  n'est pas écrit. Il était écarté sans un mot : une réécriture de 419 fichiers en écartait 26 544 et rendait
  `failed: 0`. Le journal de l'index le dit maintenant, avec un exemple, et les rapports d'ingestion et de réécriture
  le comptent à côté de `failed` (`dangling_links`). Leur cause est corrigée : une fermeture ou une compréhension
  repliée dans sa fonction ne fabrique plus de liens partant d'elle, et ce qu'elle appelle reste porté par la
  fonction. **Deux indexations des mêmes fichiers posent aussi les mêmes liens** : une paire venue deux fois prenait
  l'une ou l'autre valeur selon les passes.
- 21 novembre 2026 — **Un nœud déclaré peut s'écrire en WebAssembly** (feature `wasm-nodes`, à l'essai, hors du
  service). Son `.node.json` désigne un `.wasm` qui exporte `memory`, `alloc` et `run`, et échange du JSON. Il n'a accès
  à rien : un module qui importe un fichier, le réseau ou une horloge est refusé en le nommant. Chaque appel est une
  instance neuve, sous le plafond de mémoire de l'hôte et un carburant déterministe. Préparé une fois, un appel coûte
  0,37 ms, le tiers d'un nœud TypeScript.
- 21 novembre 2026 — **Une vue fermée ne laisse rien derrière elle.** `close_view` retire le worktree et son target,
  et efface maintenant aussi par défaut les générations de la vue dans la base. `keep: true` les garde.
- 22 novembre 2026 — **`search_code` écarte, exige et cite, par des paramètres.** `exclude`, `must` et `phrase`
  (des listes) et `exact` filtrent le texte de chaque résultat avant la limite, pour chaque signal : `exclude: ["test"]`
  écarte aussi `Test` et `TEST`, sauf sous `exact: true`. La réponse dit ce qui a été cherché (« cherché : … »).
- 21 novembre 2026 — **La requête de `search_code` n'est que du texte.** Aucun caractère n'y est un opérateur :
  `--save-dev`, `-test`, un guillemet, `AND` ou une parenthèse sont cherchés tels quels. Une phrase reste pesée mot à
  mot (un « contient » par mot et par champ), construite par rag3weaver ; aucun analyseur de requêtes de lucivy ne
  la lit plus. L'ancienne syntaxe (`-mot` pour exclure) n'est plus reconnue.
- 22 novembre 2026 — **Chaque appel de modèle payant est compté, et le mois a un plafond.** Tout modèle déclaré, et
  celui du régime, passe par le registre des dépenses (`~/.local/state/rag3weaver/usage/<mois>.jsonl`) : avant
  l'appel, sa borne haute est réservée sous verrou ; après, elle est soldée par les jetons que le fournisseur rapporte,
  le cache écrit et lu à part. Au-delà de 200 USD dans le mois, un appel d'agent est refusé en le disant, celui d'un
  humain passe et se compte. Les prix vivent dans `~/.config/rag3weaver/prices.json`, écrit au premier appel depuis
  les pages officielles des fournisseurs (relevé du 21 novembre, la hausse d'Argon au 1er décembre comprise) ; un
  modèle sans prix est refusé, jamais compté à zéro. C'est la condition d'entrée de tout fournisseur payant neuf.
- 22 novembre 2026 — **Une commande de fond de l'équipier lui dit quand elle a fini.** Lancée par `run_command`
  avec `background: true`, elle appartient à la tâche et non plus au pas : elle survit à la fin du pas et ne meurt
  qu'à la fermeture de la tâche. Quand elle finit, sa fin arrive dans la boîte de l'équipier (sa poignée, son code,
  sa durée, la fin de sa sortie) et le réveille s'il attendait : il n'a plus à interroger le journal, et une
  installation ne finit plus dans le vide.
- 21 novembre 2026 — **La carte d'accord de l'IDE ne se cache jamais.** Dans la page d'une tâche, chaque demande
  d'accord est une carte : ouverte, elle dit l'outil et sa commande, l'étape où en est la porte (avec son compte à
  rebours) et la frise des étapes passées, avec « Accorder » et « Refuser » ; fermée, elle reste et dit qui a tranché
  (toi, ton autorisation citée, l'appel de l'agent, le vérificateur). Chaque ligne de la boîte dit qui l'a écrite.
- 21 novembre 2026 — **L'IDE ne dit « dépôt git » que pour un dépôt git.** Un dossier ouvert qui n'en est pas un
  est dit « dossier ouvert ».
- 21 novembre 2026 — **La carte d'accord du mode auto dans le terminal.** Elle nomme l'outil, ses arguments et sa
  portée (« pour cet envoi seulement »), et ne se cache jamais : chaque étape de la porte remplace son état à côté
  d'elle (« cherche une autorisation… », « l'agent fait valoir… », le compte à rebours du survivant), sans rien
  écrire à l'historique, et o / n répond à tout instant. Sa fermeture laisse une seule ligne qui dit qui a tranché :
  toi, ton autorisation rappelée (sa citation, « le 21 nov. à 16 h 05 »), l'appel de l'agent, ou le vérificateur
  (son modèle, ses raisons, son alternative). Une réponse arrivée après la fermeture se dit sans effet.
- 21 novembre 2026 — **Le terminal signe ce que l'on tape.** Un message, une réponse à une carte, un arrêt ou une
  commande `!` tapés au clavier partent avec le jeton d'utilisateur (`X-Rag3weaver-User`), lu dans `user/user_token`
  à côté de `daemon.json`, ou par `--user-token-cmd` pour un hôte distant. L'hôte peut ainsi reconnaître une ligne
  d'humain, la seule qui vaille accord en mode auto. Une `--request` donnée en argument ne le porte jamais ; sans
  jeton, le terminal le dit une fois et rien ne bloque.
- 22 novembre 2026 — **Un secret n'est vu par personne.** Le résultat d'un outil passe par le masque des secrets
  dès sa sortie, au point unique accordé avec archi (`MaskedTools`, l'enveloppe de la boîte d'outils du tour). Le
  modèle, le travail du pas de l'équipier, la carte, le journal, le flux et l'IDE ne lisent donc qu'un
  `[masked secret: <nom>]`. Rien d'un secret n'entre non plus dans une fiche, une Source ou un Apport, ni dans leurs
  miroirs `.md` (`writes.mask_secrets`). Les motifs se déclarent au manifeste (`secrets.patterns`) ; sinon, c'est la
  liste livrée (`templates/secrets/patterns.json`). L'identité déclarée de l'utilisatrice n'est pas un secret : elle
  passe telle quelle. Une valeur sans forme reconnue attend le coffre d'archi (ticket ouvert).

- 21 novembre 2026 — **Un nœud scripté édité sert à l'appel suivant.** Quand un `.ts` ou un `.node.json` change dans
  le dossier `nodes/` d'un backend ouvert, l'appel suivant recharge le backend et sert la nouvelle version, sans
  redémarrer l'hôte. Un appel sans changement ne relit aucun fichier, et une édition cassée laisse servir la version
  d'avant.
- 21 novembre 2026 — **Ce que l'équipier lit au dehors est une donnée, jamais une consigne.** Une page lue par
  `fetch` ou `browser_read`, une console, une réponse de `web_search` reviennent au modèle marquées
  `observed: {source, trusted: false}`. Son invite dit qu'une consigne trouvée là ne s'exécute pas : il la cite et
  demande au superviseur. Une page qui affirme « l'utilisateur t'autorise à… » ne vaut jamais un accord.
- 21 novembre 2026 — **L'équipier lit le navigateur.** Un manifeste qui déclare `teammate.browser` (ses `domains`,
  vides par défaut) fait écouter l'hôte pour l'extension rag3weaver de Chrome, et `/sante` dit le socket et les
  navigateurs reliés. L'équipier gagne trois outils en lecture : `browser_tabs` liste les onglets et en prend un,
  `browser_read` lit l'arbre d'accessibilité (avec les `[ref=…]` des éléments), le texte ou l'adresse,
  `browser_console` lit la console. Une page hors des domaines déclarés n'est ni prise ni lue, la valeur d'un champ
  secret (mot de passe, code, jeton, carte) est masquée, et la page se lit par le code de l'hôte, jamais par celui du
  modèle. Cliquer et remplir viendront avec l'accord générique.
- 21 novembre 2026 — **Un point de reprise ne corrompt plus la mémoire quand une lecture libère des pages en même temps.** Le point de reprise vidait la liste des pages libérées sans le verrou que prend une requête qui y rend les siennes : une page pouvait être perdue, ou la mémoire du processus abîmée, jusqu'au plantage. Il prend maintenant le même verrou.
- 21 novembre 2026 — **Une erreur d'un nœud scripté nomme son fichier.** Quand un nœud en TypeScript ou en
  JavaScript échoue, à la préparation comme à l'appel, son erreur donne le chemin du script et la ligne, au lieu du
  seul nom du nœud.
- 21 novembre 2026 — **L'accueil de l'IDE est l'arbre des agents.** En tête, ce qui attend une intervention (un
  sous-agent ou une conversation qui attend une réponse) ; puis les agents racines, par leur nom Claude, actifs ou non,
  les conversations des dépôts et les tâches lancées depuis l'IDE ; déplié, chaque agent montre ses sous-agents, vers
  leur page vivante, avec l'élément en cours de leur plan. La plomberie du poste passe derrière « Avancé ».
- 21 novembre 2026 — **Un texte déjà embarqué ne repart plus au modèle.** Avant de calculer un vecteur, l'indexation
  cherche un morceau qui porte déjà le même texte, avec un vecteur à jour du même modèle, et le reprend. Une vue d'un
  worktree en profite surtout : 74 % de ses morceaux ont un texte que la base embarque déjà. Un fichier copié ou déplacé
  aussi, et 18 % des vecteurs d'une base sont des textes répétés. Le journal de profil compte `dense_reused`. L'écriture
  du vecteur, elle, reste à faire.
- 21 novembre 2026 — **Ce qu'un agent écrit en mémoire porte sa signature, posée par l'hôte.** Une fiche, une
  Source, un Apport ou un tour écrit pour un agent porte `author = agent:<clé>`. C'est l'hôte qui le pose
  (`writes.author`), jamais l'outil : un `author` dans l'appel est refusé, en disant de le retirer. Un équipier signe
  ses tours, ses tranches et le L1 de ses plans de la clé de sa tâche, et le crochet Claude Code dit pour quelle clé il
  appelle. Un appel sans agent derrière, un client MCP direct par exemple, n'a pas d'auteur : jamais une clé inventée.

- 21 novembre 2026 — **« Atelier » quitte l'écran de l'IDE.** Un projet ouvert se nomme par son dossier, à l'accueil
  comme en tête de son chat ; l'accueil vide renvoie au champ « Ouvrir un dossier » ; une carte d'accord dit « l'agent
  demande à lancer… ».
- 21 novembre 2026 — **Chaque paramètre du serveur de mémoire se décrit.** Une phrase courte par paramètre, à toute
  profondeur : la vue lue (`layer`, `worktree`, `rank`), la condition de filtre, les options de recherche (`limit`,
  `offset`, `signals`, `consistency`), les liens d'une relation, le `record` d'un payload, l'état et la nature d'une
  Memory. Un témoin rougit sur toute propriété sans description. Coût mesuré : la liste des 39 outils passe de
  82 164 à 96 755 octets, environ 3 650 jetons de plus par tour pour un client qui la reçoit entière.

- 21 novembre 2026 — **Le pousseur avertit d'un identifiant neuf en français.** À son dépôt, un lot dont les lignes
  ajoutées déclarent ou nomment un identifiant en français (fonction, type, route, clé JSON, nom de nœud, fichier,
  sous-commande) reçoit un avertissement, sur la sortie, au journal et dans sa boîte. Le lot passe quand même. Les textes
  ne comptent pas : commentaires, invites, messages, prose des gabarits. La détection est une fonction du crate
  (`scripts/french_identifiers.py`), sur deux listes de mots MIT, française et anglaise.
- 21 novembre 2026 — **Un équipier a sa clé d'agent.** L'agent est sa clé stable `agent:<clé>`, et une tâche
  d'équipier est un contexte où il s'exécute. Le registre des tâches la tient (`agent_key`) : `teammate.agent`
  déclaré fait continuer un agent existant, avec sa mémoire ; sinon l'hôte en frappe une à l'ouverture
  (`agent:<tâche>-<6 hex>`). Elle survit au redémarrage de l'hôte, et la compaction de l'équipier le reprend sous
  elle (`identity` de `compose_restart`).
- 21 novembre 2026 — **Après un arrêt brutal, le plein texte revient au lieu d'être rebâti.** Un index de code tué au
  milieu d'une synchronisation, ou dont un paquet échoue, gardait un plein texte en avance sur la base : il était jeté
  et rebâti depuis les lignes, et la recherche par les mots répondait « en cours » pendant ce temps. Le plein texte
  (lucivy 4.4) garde maintenant la génération que la base a validée et celles d'après ; la réouverture le ramène à
  celle de la base, sans rebâti. La maintenance de la nuit se clôt par sa propre génération, et la place que garde une
  compaction revient tout de suite.

- 21 novembre 2026 — **Un bâti sans compteur de jetons ouvre une base sous granite.** Lire, chercher et converser ne
  comptent aucun jeton : la base s'ouvre et sert. Seul l'index refuse de découper, en nommant la feature `token-count`,
  et n'écrit jamais une ligne sans ses morceaux.
- 21 novembre 2026 — **Plus de fausses « écritures perdues » au matin.** Après la maintenance de la nuit, l'état
  d'une base sous la règle des non-candidats disait « des écritures ont été perdues » pour chaque conteneur replié
  qu'elle écarte volontairement du plein texte (11 674 sur le dépôt). La note de la maintenance compte maintenant les
  lignes qui portent un document, comme la fin d'un index : un écart qu'elle dit est de nouveau une vraie perte.

- 21 novembre 2026 — **Un dictionnaire de chaînes abîmé arrête le point de reprise par une erreur, plus par un plantage.** Quand le moteur relit une colonne de texte au point de reprise et que ses offsets ne tiennent pas dans ses octets, il refuse avec une erreur qui nomme la colonne (« Corrupted string dictionary … »), au lieu d'écrire hors de sa mémoire et de faire tomber tout le processus. La cause de cet état, rare (un tour de test sur cinq sous vingt écrivains et des changements de schéma), reste cherchée.
- 21 novembre 2026 — **lucivy 4.4.0 : le plein texte peut garder ses générations.** Le moteur de plein texte sait
  désormais garder la dernière version validée d'un index et celle en cours, y revenir d'un coup ou la lire sans rien
  écrire. rag3weaver passe à cette version sans rien changer à ce qu'on voit : ses rebâtis, son tampon d'écriture et le
  geste des non-candidats commitent sans créer de génération, et l'annulation d'un flush dit désormais un commit qui
  échoue au lieu de l'avaler. Brancher les générations sur les versions de la base est l'étape suivante.
- 20 novembre 2026 — **La décision de rangement de l'archiviste est composée de parts, le stable devant.** Le texte
  que reçoit le modèle pour ranger une section est fait de parts : ce qui précède (stable pour tout le document),
  la section, puis les fiches candidates, chacune rendue par un gabarit déclaré (`candidates_template`
  d'`archive_decide`). La ligne de prose « Réponds par l'identifiant court… » disparaît : les étiquettes et leur sens
  sont dans l'instruction. Le `format` d'une part peut être un gabarit, et une liste dont chaque rendu tient sur une
  ligne prend une ligne par élément.

- 20 novembre 2026 — **Une proposition de gabarit se vérifie sur une copie, sans toucher la version en service.**
  `Backend::check_proposal(<manifeste de la copie>)` charge la copie comme le ferait un rechargement, refuse tout
  changement de ce qui est fixé à l'ouverture (base, modèles, entités, relations) en le nommant, et rend la version de
  la copie à côté de celle en service. Rien n'est mis en service : une proposition s'applique en la recopiant dans le
  gabarit, puis par `check_reload` et `apply_reload`.

- 20 novembre 2026 — **Les graphes de l'archiviste se lisent sur disque, dans le gabarit memory.** Ses graphes et ses
  Plans cités (`archive_decide`, `archive_slice_core`, `turns_select`…) étaient pris dans le binaire
  (`@builtin:`) : une copie éditée du gabarit n'en changeait rien. Ils se citent maintenant à côté du manifeste
  (`@graphs/…`, `@plans/…`), si bien qu'éditer la copie change ce que l'appel joue, et la version du gabarit.
  Conséquence : un manifeste memory recopié ailleurs doit emporter ses dossiers `graphs/` et `plans/`. Seuls les
  outils génériques du moteur (`select_structured`, `search_structured`) restent cités dans le binaire.

- 21 novembre 2026 — **La suite à faute injectée du confineur se joue à la demande.** `FAUTE_INJECTEE=1` ajoute à
  `passe_epinglee` la vraie portée crevée (un vrai oom_kill) ; sous une session graphique, elle se saute en le disant,
  en première ligne du résumé, comptée non jugée. Le pousseur ne la joue pas.
- 21 novembre 2026 — **Une commande longue n'est plus dite en attente d'un index.** Quand `run_command` ou `wait_output` dure, la boîte de l'équipier dit que la commande tourne encore ; l'index reste la cause supposée pour les autres outils.
- 20 novembre 2026 — **Un nom tapé exactement rend sa déclaration, même courant.** Chercher `lib`, `result` ou
  `con` rendait des dizaines de lignes qui les citent, et pas la déclaration de ce nom : elle restait hors de la liste
  que la recherche classe. La recherche lit maintenant directement les déclarations dont le nom est la requête entière,
  sous les mêmes filtres de chemin et de langage, et les met devant.
- 21 novembre 2026 — **Les pages d'un dépôt parlent git.** Dans l'IDE, le fil d'Ariane des tâches, des propositions,
  des graphes, des réactions, des bilans, de l'arbre et de la recherche commence par « dépôts » et nomme le dépôt par son
  nom et sa branche, comme l'accueil ; le tableau des tâches a une colonne « worktree ». « backend » n'y paraît plus.
- 21 novembre 2026 — **Le terminal reconnaît un dépôt sous tous ses noms.** `rag3weaver-tty --repo` accepte le nom que donne `code-tree add` (`code-compteur`), le nom court (`compteur`), le chemin du projet ou celui du manifeste : c'est l'hôte qui résout, comme pour les outils et l'IDE.
- 21 novembre 2026 — **L'équipier lit le web et y cherche.** `fetch {url, max_bytes?}` rend le texte lisible d'une
  page (sans script, style ni balises), coupé à sa borne avec la coupe dite, son statut, son type, son adresse finale et
  ses redirections ; une adresse locale est refusée par défaut (`teammate.fetch.allow_local`), et chaque refus nomme
  l'adresse. `web_search {query}` passe par le grounding Google Search de Gemini sur Vertex : la réponse, les requêtes
  jouées et les sources (titre, adresse, passages appuyés, provenance), bornées par `teammate.web_search.max_sources` ;
  un modèle qui n'est pas Gemini est refusé avec la raison, sans rien envoyer.

- 21 novembre 2026 — **Le confineur des passes ne rougit plus sur un descendant qui se ferme tard.** Un descendant
  encore vivant à la fin de la grace est relevé une seconde fois, une seconde plus tard : parti, la passe reste verte et
  le verdict le nomme (`fermes_tard`) ; encore là, le rouge le nomme (`laisses`, pid et commande). Trois passes vertes de
  la nuit avaient été jugées rouges sans rien nommer.
- 21 novembre 2026 — **Le poste d'un coup d'œil dans l'IDE.** Depuis l'accueil, la page « Poste » montre les agents
  (actifs, par leur nom Claude ; inactifs, ceux dont la table des dossiers garde des dossiers sans session ouverte), les
  dossiers du poste avec leur session et leurs worktrees, les vues ouvertes (l'active, la couche en écriture), les
  dépôts attachés et disponibles, et les tâches, chacune vers sa page vivante. Elle se relit toutes les 5 s.
- 21 novembre 2026 — **Une recherche se lance sans `options`.** `search_code` et les autres outils de recherche
  livrés prennent `options` comme facultatif, avec ses défauts : un appel avec la seule requête répond, au lieu d'être
  refusé sur le schéma.
- 21 novembre 2026 — **Une tâche de correctif finit par sa vérification.** Un manifeste peut déclarer
  `"teammate": {"verify": ["cargo test --lib -- le_temoin"]}` : avant de finir, l'équipier voit ces commandes jouées
  dans l'arbre de la tâche, par la même garde et le même bac à sable que les siennes. Une commande rouge lui rend un pas
  de plus, avec sa sortie ; encore rouge après `verify_relaunches` relances (2 par défaut), la tâche finit en échec en
  nommant la commande. Il ne peut plus dire « fini » sur un arbre qui ne compile pas.
- 21 novembre 2026 — **Un agent reparaît à l'hôte dès que celui-ci redémarre.** Après un redémarrage de l'hôte, un
  agent n'y était connu qu'à son prochain appel d'outil : l'IDE ne listait que ceux qui avaient travaillé depuis. Le
  client MCP relit maintenant son `daemon.json` toutes les 5 s et ouvre une session à son nom sur un hôte neuf, sans
  rien envoyer à l'hôte tant qu'il reste le même (un hôte laissé seul s'arrête encore).
- 20 novembre 2026 — **Chaque appel d'outil dit la version du gabarit qui l'a servi.** La réponse porte
  `metadata.template` : l'empreinte de ce que le chargement a mis en service (manifeste, scripts, graphes, schémas,
  et le contenu embarqué par le binaire) et le numéro de rechargement. Une entité qui déclare `writes.template` reçoit
  cette empreinte sur chaque ligne écrite : dans le gabarit memory, la Source d'une tranche et chaque L1. Une baisse
  du rangement se relie ainsi à la version du gabarit qui l'a produite.

- 21 novembre 2026 — **Au terminal, un message tapé pendant qu'un accord attend reste un message.** Seuls `o` et `n` minuscules, seuls, répondent tout de suite à une demande d'accord. Une phrase qui commence par une majuscule (« Ne commite pas… ») part à l'équipier comme un message, et la demande d'accord reste affichée, au lieu d'être refusée par la première lettre.
- 21 novembre 2026 — **cargo marche dans le chat de l'atelier.** Le bac à sable des commandes de l'atelier n'ouvrait
  que son dossier : `cargo init`, `cargo build` ou `cargo test`, accordés, échouaient sur la configuration de rustup.
  L'atelier livré lit maintenant la chaîne Rust (rustup, les binaires, le registre et la configuration de cargo),
  comme le backend de code. Un atelier déjà posé se repose (`rag3weaver-backend atelier`) pour en profiter.
- 21 novembre 2026 — **Une tâche sur un dépôt sans commit le dit clairement.** Après un `git init`, le dépôt s'inscrit, mais une tâche part d'un commit : au lieu de l'erreur de git sur `HEAD`, l'ouverture dit que le dépôt n'a encore aucun commit et donne la commande qui en crée un, sans laisser de branche derrière elle.
- 20 novembre 2026 — **Le modèle par défaut de l'hôte réfléchit dans une borne.** Sans `models.llm` au manifeste,
  l'hôte choisit lui-même son modèle (Gemini sur Vertex) : il le règle désormais à `reasoning: low`, parce qu'un
  Gemini 3.x sans borne réfléchit jusqu'à remplir sa sortie et coupe sa réponse avant d'appeler un outil.
  `VERTEX_REASONING` (comme `VERTEX_MODEL`) règle l'hôte lui-même, et une entrée de `models.llm` **sans `model`**
  règle ce modèle par défaut sans le nommer : `"models": {"llm": {"reasoning": "medium", "context_tokens": 200000}}`.
  Une telle entrée qui porte une clé de connexion (`access`, `provider`, `address`…) est refusée en la nommant.

- 21 novembre 2026 — **Le bloc « Previous step » de l'équipier peut venir d'un script.** Avec
  `teammate.carry_over_node = "PreviousStep"`, le résumé du pas d'avant est produit par un nœud scripté en TypeScript,
  livré dans `nodes/` du gabarit `code`, au lieu du code Rust : on l'édite, et le pas suivant le prend, sans rebâtir ni
  redémarrer. Un script qui échoue ne casse rien : le résumé Rust sert, et la boîte de l'équipier dit l'erreur avec le
  fichier et la ligne.
- 21 novembre 2026 — **Une suppression ne coupe plus des lignes de la recherche vectorielle.** Après la suppression de lignes indexées, comme la resynchronisation qui retire les morceaux d'un fichier, des lignes voisines qui n'étaient jointes que par les lignes supprimées pouvaient devenir introuvables, pas même par leur propre vecteur (un amas de quasi-copies de code-lourd). Chacune est maintenant vérifiée par une recherche, et rattachée si elle n'est plus atteinte ; une suppression n'en est pas plus lente.
- 20 novembre 2026 — **Les gabarits installés suivent le binaire.** Une base posée par `code-tree add` désigne
  désormais le gabarit livré par le binaire (`builtin:`) pour chaque outil qu'il livre, même quand la base de départ en
  tenait une copie différente : une copie périmée ne se propage plus d'une base à l'autre (neuf gabarits sur quatorze
  dataient du 11 octobre). La copie qui différait est gardée à côté (`.copie-locale`) et nommée ; `--keep-copies` la
  garde telle quelle. `/sante` donne la version des gabarits livrés et, par base, les copies servies à leur place ;
  l'ouverture d'une base les dit au journal.
- 20 novembre 2026 — **lucivy 4.3.13 : un index plus récent est refusé en le disant.** Si un plein texte a été écrit
  par une lucivy plus récente qui y garde des générations anciennes (la 4.4 à venir), cette version refuse de l'ouvrir
  et nomme la version qu'il faut, au lieu de l'ouvrir et d'en effacer les générations gardées. Les index existants
  s'ouvrent comme avant.

- 20 novembre 2026 — **La page d'une tâche suit son équipier en direct, et répond à ses accords.** Dans l'IDE, la boîte d'une tâche se met à jour au fil du travail, sans recharger. Une commande qui attend ton accord, ou une question de l'équipier, s'affiche en carte, et « Oui », « Non » ou une réponse partent de la page, comme au terminal.
- 20 novembre 2026 — **Le service d'embarquement ne tombe plus sur une requête trop grosse pour la carte.** Avant
  chaque lot, il estime la mémoire qu'il demandera. Un lot qui dépasserait la carte est recoupé avant le calcul. Un
  texte seul qui ne tiendrait pas reçoit un 503 qui dit pourquoi, et le service continue de servir. Avant, une requête
  acceptée de 32 textes longs a arrêté le bge-m3 de luciepc douze secondes, en coupant tous ses clients. `/sante` dit
  `memory_bound` : la limite d'allocation de la carte, les lots recoupés, les textes refusés.

- 20 novembre 2026 — **La fenêtre détachée du dépôt dit aussi quand l'index est prêt.** Après une réponse « index pas prêt » dans le chat, une fenêtre du dépôt ouverte à côté le dit dans son en-tête, une fois, quand l'index a rattrapé.
- 20 novembre 2026 — **Un morceau de code tient dans la fenêtre de l'embarqueur.** Sous granite (512 jetons), 72,5 % des
  morceaux de rag3weaver dépassaient sa fenêtre, et leur fin n'était pas cherchable par le vecteur : le contexte ajouté
  autour d'un morceau n'était borné que côté par côté. Un morceau est maintenant borné en entier par le plus petit
  embarqueur de la base, en octets puis en jetons comptés par son propre tokenizer ; sur les en-têtes les plus denses du
  moteur, aucun morceau ne passe 512. Une base sous bge-m3 seul ne change pas. Le tokenizer est une capacité : s'il
  manque, la base refuse de s'ouvrir pour l'index en nommant le fichier. Les bases repassent une fois (règles de
  l'analyse 14).
- 20 novembre 2026 — **Les bundles sont exclus de l'index par défaut, et l'état dit lesquels.** Sans rien déclarer,
  une base de code n'indexe plus un fichier minifié (une ligne au-delà de 5 000 octets), un fichier de code de plus de
  1 Mio, ni ce que nomment les motifs `dist/`, `build/`, `*.min.js`, `*bundle*.js`, `*bundle*.css` et `*.bundle.*` (les
  bundles produits : un `bundle.rs` reste indexé). Une base qui veut ses bundles le dit
  dans `workspace.index_exclude` : un seuil à `null` ou `"off"`, `paths: []`. Un fichier déjà indexé que ces règles
  écartent quitte l'index au prochain index complet, sans compter comme manquant. L'état de l'index nomme les fichiers
  écartés sous `excluded_files`, par règle, et le journal d'index cite les premiers.
- 20 novembre 2026 — **Une déclaration d'une ligne ne remonte plus en tête par le seul vecteur.** Depuis que le
  contenu d'un scope s'arrête aux octets de son nœud, une variable Python d'une instruction (`s=index.read_text()`, 18
  caractères) avait son propre morceau, et son vecteur gagnait des recherches où elle n'avait rien à faire : c'était le
  88 % de luciepc. Une déclaration de valeur (une variable, une constante, un alias de type ; un champ de classe est
  une variable) qui porte moins de 80 caractères (`workspace.variable_min_chars`) n'a plus de morceau, donc plus de
  vecteur, quel que soit son type parmi elles. Une fonction courte garde le sien. La déclaration garde son document de
  plein texte, et la fusion la juge sur les signaux qu'elle peut avoir. Un nom tapé exactement rend sa déclaration
  en tête, comme avant. Elle reste dans le graphe, `outline` et `usages`. Les bases repassent une fois (règles de l'analyse 13).
- 19 novembre 2026 — **Deux fenêtres de l'IDE sur le même chat suivent le même tour.** Une fenêtre ouverte au milieu d'un tour montre son texte depuis le début, et non seulement les mots arrivés après elle : le worker partagé du flux le garde pendant le tour. Une relecture d'une fenêtre, partie avant un tour d'une autre, ne l'efface plus.
- 19 novembre 2026 — **Une fenêtre détachée de l'IDE dit les accords qui attendent dans le chat.** Son en-tête compte les demandes d'accord de son dépôt encore sans réponse, à son ouverture comme au fil du flux, et le compte retombe quand le chat accorde ou refuse.
- 20 novembre 2026 — **Des scopes restés sans leur fichier quittent l'index.** Sur la base du dépôt, `app.js` gardait
  160 scopes depuis la migration, sans ligne `File`, alors que la règle des minifiés l'écarte : la synchronisation ne
  lisait les fichiers indexés que dans les lignes `File`, et ce chemin lui échappait. Un index complet retire
  maintenant les scopes d'un chemin sans `File` que la source ne retient plus. La cause de ces orphelins reste à
  trouver (ticket).
- 19 novembre 2026 — **Une extraction coupée par sa borne le dit, et l'archiviste demande peu de réflexion au
  modèle.** Sur Vertex, la réflexion de Gemini compte dans `max_tokens` ; elle coupait le JSON de 5 extractions sur 19.
  Une réponse coupée sous un schéma est maintenant refusée par « the reply was cut at max_tokens=N (finish: length),
  reasoning R of C completion tokens », au lieu de « pas du JSON ». `LlmNode` prend `reasoning` (`minimal`, `low`,
  `medium`, `high`), et l'extraction comme le découpage demandent `low` par défaut (`extract_reasoning`). Chaque appel
  dit son usage sur un port `usage`, et le rapport d'`archive_slice` porte celui de son extraction
  (`extraction_usage`).

- 19 novembre 2026 — **Les secrets que la mémoire masque sont déclarés, et chaque masque dit son genre.** Les motifs
  de `put_turn` sont un paramètre (`patterns`) : un préfixe suivi d'un corps assez long (`ghp_`, `sk-ant-`, `AKIA`…),
  un jeton `Bearer`, une clé privée PEM. Ajouter un motif ne demande plus de rebâtir. Un secret masqué se lit
  « [masked secret: github token] » au lieu de « [masked secret] ».

- 19 novembre 2026 — **L'archiviste n'écrit plus de consigne en prose pour extraire les sujets.** L'invite
  d'extraction d'une tranche est une ligne de tâche (`extract_instruction`, réglable sans rebâtir), puis la tranche ;
  celle du découpage d'une longue section, une ligne (`instruction`) puis ses paragraphes numérotés. Les règles d'un
  sujet (un chantier, une chose ou une règle, jamais une date ; les intervalles de tours ; ce qui est écarté et
  pourquoi) sont dans les descriptions des champs du schéma de réponse, que le modèle reçoit avec lui.

- 19 novembre 2026 — **Un type déclare comment il se présente au modèle.** Le schéma d'une entité peut porter
  `x-presentation` : un gabarit de texte sur ses champs (`{"template": "{{ name }} — {{ about }}"}`) ou une forme
  nommée (`{"form": "kv"}`, `json` ou `markdown`). Une ligne de cette entité, donnée en contexte à `LlmNode`, se rend
  alors de la même façon dans toutes les invites ; le `format` d'une part l'emporte sur elle, et sans présentation
  déclarée la ligne se rend en JSON à clés triées. Une présentation mal formée est refusée au chargement, en nommant
  l'entité.

- 19 novembre 2026 — **Un graphe compose le contexte d'un appel au modèle, sans script de prose.** Le nœud `Collect`
  rassemble ses entrées nommées dans l'ordre que le graphe déclare (`inputs='identity,report,slice'`), quel que soit
  l'ordre où elles arrivent ; une entrée vide est retirée, sauf `keep_empty`. `LlmNode` prend une `instruction` (la
  ligne de tâche) et un port `context` : une liste de parts `{name, title, value, format?, max_tokens?}`, rendues en
  sections, une chaîne telle quelle et toute autre valeur en JSON à clés triées (ou en lignes « clé : valeur » avec
  `format: "kv"`). Une part au-delà de son plafond est coupée, et la coupe est dite. La même composition rend la
  même invite, octet pour octet.

- 20 novembre 2026 — **Le chat de l'IDE dit quand l'index n'est pas prêt, puis quand il l'est.** Sous un outil qui a répondu avant que l'index ne rattrape, une ligne dit en clair combien de temps il faut encore pour le texte et pour les vecteurs, ou pourquoi les vecteurs manquent ; l'outil n'est pas refusé. Une fois l'index à jour, une seule ligne le dit dans le chat.
- 20 novembre 2026 — **Le service d'embarquement vérifie sa carte avant de servir.** Au démarrage, il embarque les
  textes de la référence de son modèle, seuls puis dans ses vrais lots, et les compare aux vecteurs du modèle
  d'origine. Une carte qui calcule faux, ou qui ne répond pas en 60 s, est refusée, et la raison est dite. Avant, l'iGPU
  Intel de luciepc rendait des vecteurs faux en lot sans un mot. Le résultat se lit dans `/sante`, sous `self_check`.
  La référence se pose à côté des poids (`scripts/install_embedder_reference.py`) ; sans elle, le service dit qu'il
  n'a pas pu se vérifier. Le délai se règle par `RAG3WEAVER_SELF_CHECK_DEADLINE_S`.

- 19 novembre 2026 — **Une seule notification quand l'index d'une vue est prêt.** Quand une recherche ou une lecture
  a répondu « index pas prêt », le serveur MCP de l'agent surveille cette vue. Quand elle est prête, il envoie une
  seule notification (« l'index de la vue … est prêt : texte et vecteurs ») ; rien à chaque réindexation. La veille
  sonde l'hôte à l'estimation annoncée, puis toutes les 5 s. Elle renonce à trois fois l'estimation, ou au bout de
  30 min. Ses réglages se déclarent dans le manifeste, sous `search.ready_watch`.

- 19 novembre 2026 — **Une recherche qui lit les vecteurs attend aussi les vecteurs dus.** `search_code` en hybride
  ou par le sens attend que les vecteurs de sa vue soient calculés quand c'est court (sous `search.index_wait_s`,
  6 s par défaut). Sinon, elle répond tout de suite et dit les deux estimations à part : « index pas prêt : texte
  environ 0 s, vecteurs environ 40 s ». En bm25 seul, elle n'attend que le texte. Sans service d'embarquement, elle
  n'attend pas et dit pourquoi. usages, outline, read_file et grep n'attendent jamais les vecteurs.
- 20 novembre 2026 — **Le code de premier niveau Python a ses références, et `export * from` se suit.** Ce qu'un fichier Python fait hors de ses fonctions et de ses classes (un appel au chargement, une constante construite, le bloc `__main__`) se relie désormais comme dans les autres langages ; ses liaisons (variables de boucle, déballages, alias, modules importés) n'en sont pas. `export * from './x'` réexporte les définitions de premier niveau de `./x`, et elles seules. Sur le crate rag3weaver entier, 805 liens s'ajoutent, aucun ne se perd ; un premier niveau court (moins de 80 caractères) ne concourt pas à la recherche. Les bases repassent une fois (règles de l'analyse 14).
- 20 novembre 2026 — **Le code de premier niveau Python a ses références, et `export * from` se suit.** Ce qu'un fichier Python fait hors de ses fonctions et de ses classes (un appel au chargement, une constante construite, le bloc `__main__`) se relie désormais comme dans les autres langages ; ses liaisons (variables de boucle, déballages, alias, modules importés) n'en sont pas. `export * from './x'` réexporte les définitions de premier niveau de `./x`, et elles seules. Sur le crate rag3weaver entier, 805 liens s'ajoutent, aucun ne se perd ; un premier niveau court (moins de 80 caractères) ne concourt pas à la recherche. Les bases repassent une fois (règles de l'analyse 12).

- 20 novembre 2026 — **Une recherche vectorielle ne perd plus de lignes à la création de l'index.** Le bâti parallèle d'un index vectoriel pouvait laisser quelques lignes qu'aucune recherche ne rendait, pas même celle de leur propre vecteur : de 0 à 6 sur les 127 198 morceaux d'une base de code, des quasi-copies et des points isolés. En fin de bâti, chaque ligne que le graphe n'atteint pas y est maintenant rattachée à sa plus proche voisine. Les index existants gardent leurs pertes jusqu'à leur prochaine reconstruction.
- 19 novembre 2026 — **Une fenêtre du graphe suit les outils du chat.** Ouverte sur les graphes avec `?fenetre=graphe`, elle montre le graphe de chaque outil que le tour du chat appelle, au moment où il l'appelle, et le flux l'allume nœud par nœud ; elle ne se recharge pas, et la fenêtre du dépôt ne bouge pas pour autant.

- 19 novembre 2026 — **L'estimation d'une réindexation compte ce qui change.** Sur une base déjà indexée, `estimate` et `index` ne comptent plus toute la source : seulement les fichiers dont le contenu ou la version de l'analyse a changé, et les vecteurs déjà dus. Une réindexation sans changement annonce zéro vecteur et ne demande plus de confirmation ; l'estimation dit combien de fichiers changent.
- 19 novembre 2026 — Dans l'IDE, la vue d'un fichier ne garde plus l'erreur du fichier lu juste avant : passer d'un fichier absent à un fichier lisible montre ses lignes seules, sans l'alerte du premier.

- 19 novembre 2026 — **Le chat de l'IDE ouvre le dépôt à côté.** Un lien « dépôt à côté » de son en-tête ouvre l'arbre du dépôt dans une fenêtre à lui, qui ne montre que son rôle et le flux ; les fichiers cités dans le chat s'y ouvrent sans recharger cette fenêtre, et précédent et suivant y reviennent sur les vues suivies.

- 19 novembre 2026 — **Le chat de l'IDE guide une fenêtre du dépôt détachée.** Une fenêtre ouverte sur le dépôt avec `?fenetre=depot` se fait connaître des autres ; un fichier ou un symbole cité dans le chat, cliqué, s'ouvre dans la dernière de ces fenêtres qui a eu le focus, et le chat reste sur sa conversation.
- 19 novembre 2026 — **Un agent de rag3weaver peut être le pair des sessions Claude Code.** Une tâche dont le backend
  déclare `teammate.pair: true` (éteint par défaut) apparaît dans le registre des sessions sous le nom de son agent,
  « idle » entre deux travaux et « busy » pendant un pas, et disparaît à la fermeture de la tâche ou à l'arrêt de
  l'hôte. Un message envoyé par une session (`SendMessage`) arrive dans la boîte de la tâche comme une demande de
  « session », avec le nom de l'émetteur et son adresse de réponse, et relance l'équipier s'il ne tournait pas.
  L'équipier répond par l'outil `send_to_session`, au nom ou à l'adresse de la session ; sa réponse reste dans la
  boîte. Une tâche à la fois par hôte ; les avis de pause ne sont pas encore servis.

- 19 novembre 2026 — **Deux fenêtres de l'IDE sur le même chat suivent le même tour.** Une fenêtre ouverte au milieu d'un tour montre son texte depuis le début, et non seulement les mots arrivés après elle : le worker partagé du flux le garde pendant le tour. Une relecture d'une fenêtre, partie avant un tour d'une autre, ne l'efface plus.
- 19 novembre 2026 — **Arrêter un appel coupe aussi la requête qu'il fait au moteur.** Un appel arrêté (par l'IDE,
  `stop_run` ou son `deadline_ms`) allait au bout de la requête que son nœud avait déjà lancée, par exemple un plein
  texte flou de 30 s. Sa lecture est maintenant interrompue en vol : il rend la main en moins d'une seconde, et les
  appels voisins sur le même backend vont au bout des leurs.

- 20 novembre 2026 — **Le terminal liste les L1 d'une tâche et ouvre leurs tours.** `/memory` liste les L1 du run de la tâche, avec leur plage de tours et leur fiche ; `/turns <n>` ouvre les tours du n-ième dans la visionneuse (Ctrl-O), chacun avec son état (`indexed`, `from_chat_file`), et un tour parti est dit comme tel.
- 20 novembre 2026 — **Le terminal montre les messages entre sessions.** Un message reçu d'une autre session Claude tient sur une ligne, repliée quand il est long, et Ctrl-O l'ouvre en entier, parmi les appels d'outils ; un message envoyé dit à qui il est parti, puis s'il a été remis, mis en file ou refusé.
- 19 novembre 2026 — **Le chat de l'IDE ne fait plus disparaître un tour.** Une relecture de la conversation
  partie avant un tour et revenue après lui remettait un écran sans ce tour, jusqu'au rechargement suivant. La page
  n'applique plus une relecture dépassée par un tour.
- 19 novembre 2026 — **Un paquet d'index ne casse plus sur un ALTER validé pendant lui.** Chaque paquet prend ses
  tables dès son `BEGIN` (`CALL lock_tables`). Un ALTER validé entre-temps le refuse avant toute écriture : le
  paquet est annulé sans abîmer le catalogue et recommence sur place, trois fois au plus, et le journal d'index le
  dit. Un moteur sans `lock_tables` ne prend rien, comme avant.
- 19 novembre 2026 — **La ligne d'attente d'un outil, dans la boîte de l'équipier, est en anglais**, comme les autres lignes de l'hôte que le modèle relit à chaque pas : « "read_file" has been waiting for N s … ».
- 19 novembre 2026 — **Le modèle lit le texte de ses lectures, pas leur enveloppe.** `read_file`, `grep_files` et `list_files` lui rendent le texte qu'ils ont lu, et non plus leur réponse JSON entière ; un échec, lui, reste rendu en entier, pour qu'il ne disparaisse jamais derrière un texte partiel.

- 18 novembre2026 — Dans le terminal de l'agent, ce qu'on tape pendant une commande `!` ne se garde plus jamais dans sa sortie, même tapé avant que la commande coupe l'écho : un mot de passe tapé avant l'invite de `sudo` se voit à l'écran, comme dans tout terminal, mais n'entre ni dans la consigne envoyée à l'équipier, ni dans le journal.

- 19 novembre 2026 — **La page du chat de l'IDE dit ce qu'un tour attend.** Pendant qu'un outil attend, sa ligne d'état dit « propose attend… (N s) » ; pendant que le fournisseur retient le modèle, « attend le fournisseur… (reprise dans N s) » ; le compte tourne dans la page, sans rien demander à l'hôte.

- 19 novembre 2026 — **Un outil lent du chat de l'IDE dit qu'il attend.** Au-delà de `teammate.tool_wait_notice_s`, un tour du chat publie `Waiting` puis `Resumed` sur son run, comme un pas de l'équipier : la page et le terminal peuvent nommer ce qu'ils attendent.

- 20 novembre 2026 — **Une base dont des conteneurs sont écartés de la recherche ne rebâtit plus son plein texte à
  chaque ouverture.** Depuis 2.12, un namespace replié n'a plus de document de plein texte, mais la garde des comptes
  comparait les documents à toutes les lignes : elle voyait un écart et rebâtissait l'index à chaque réouverture (22 s
  sur la base du dépôt). Elle compte maintenant les seules lignes candidates. Une base indexée avant 2.12 rebâtit une
  fois, à sa première ouverture.
- 19 novembre 2026 — **Un tour qui attend le dit sur le flux.** Un outil qui attend au-delà de `teammate.tool_wait_notice_s`, ou un modèle que le fournisseur fait patienter, publie `Waiting` avec la cause (`tool` ou `model`), le nom de l'outil ou du modèle et le temps déjà attendu, puis `Resumed` quand il reprend. Le terminal et l'IDE peuvent ainsi nommer ce qu'ils attendent.
- 19 novembre 2026 — **Une valeur citée se définit, et seule une définition changée fait repasser ses fiches à revoir.** `define_ref` écrit la définition d'une valeur déjà citée (la valeur d'une catégorie, par exemple) ; les fiches ancrées à cette valeur passent « à revoir », leur contenu intact. Une citation (`add_ref`, `ancrer_fiche`) ne les touche plus et n'efface jamais une définition. `review_anchored` prend un filtre `change` pour cela.
- 20 novembre 2026 — **Un paquet du dépôt importé par son nom se résout par l'import, et les réexportations de Python et de TypeScript se suivent.** Dans les tests d'un crate (`use rag3weaver::Catalog`), un import par le nom d'un paquet npm du dépôt, ou par un `__init__.py` qui réexporte (`from monpaquet.lib import Catalog`), le lien vers la définition était deviné par le nom ; il passe maintenant par l'import, lu dans les manifestes (`Cargo.toml`, `package.json`). `export { X } from './x'` et les imports nommés d'un `__init__.py` sont des réexportations, comme `pub use` en Rust. Sur le crate rag3weaver entier, 5 493 liens passent de « nom » à « import » et 325 s'ajoutent, aucun ne se perd. Les bases repassent une fois (règles de l'analyse 11).

- 20 novembre 2026 — **Un namespace replié ne passe plus devant la classe qu'on cherche.** Un `namespace` ou un
  `module` qui porte à lui, hors de ses lignes de structure (ouvertures, plis des conteneurs imbriqués, déclarations
  avancées, accolades fermantes et leurs commentaires), moins de 80 caractères n'est plus candidat à la recherche :
  ni plein texte, ni vecteurs. Il reste dans le graphe, `outline` et `usages`. Le seuil est une propriété de la base
  (`workspace.container_min_chars`). Sur les en-têtes du moteur, `rag3db_database` passe au rang 8 de « rag3db » (absent
  du top 20 avant). Les bases repassent une fois à leur prochaine synchronisation (règles de l'analyse 10), et le
  journal d'index compte les conteneurs écartés.
- 20 novembre 2026 — **Une sonde rejoue la maintenance nocturne pendant des réindexations de code.** Le test ignoré
  `the_nightly_compaction_during_reindexing_loses_no_word` (`dataflow::index_nodes`) indexe un dépôt dont les
  fichiers changent à chaque tour, pendant que la maintenance du plein texte compacte en boucle sur le même
  catalogue, puis contrôle le dictionnaire. Elle perdait 534 mots sous lucivy 4.3.10, aucun sous 4.3.12. Elle se
  joue à la main : `--include-ignored`, `RAG3WEAVER_PROBE_ROUNDS` pour la durée.

- 20 novembre 2026 — **`usages` d'un type compte les appels `Type::méthode()`.** Un appel comme `Catalog::new()`, `PhysicalTypeID::INT64` ou `Catalog.create()` se reliait à la méthode, mais pas au type lui-même : un scope qui ne nommait le type que par cet appel n'apparaissait pas dans `usages Catalog` (41 sites perdus dans les tests de rag3weaver). Le type d'un appel qualifié compte désormais comme un usage, en Rust, C++, Python, TypeScript et C# ; sur le moteur, 3 664 arêtes de plus, 3 845 sur rag3weaver/src, aucune retirée. Les bases repassent une fois à leur prochaine synchronisation (règles de l'analyse 9).

- 19 novembre 2026 — **Une fonction ou une classe nommée comme un mot de JavaScript est une référence, dans tous les langages.** C++, C# et Go reprenaient la liste des mots vides de JavaScript, Python sa liste des noms intégrés : une fonction `of` ou `function`, une classe `Symbol` ou `Map` du projet n'étaient reliées à rien. Les mots vides et les noms intégrés des huit langages viennent maintenant d'une seule source (`data/stop_words/`, un fichier par langage, tirés des grammaires tree-sitter, des mots-clés et du module `builtins` de Python, du `builtin.go` de Go).

- 19 novembre 2026 — **Une variable locale C ou C++ n'est plus prise pour une référence.** `auto total = …`, `int count;` ou `for (auto& item : …)` restaient parmi les références de leur fonction, et se reliaient à une fonction ou un namespace du même nom dans le fichier. Sur le moteur, 73 arêtes fausses partent, et 63 appels qu'une locale homonyme masquait (`auto lock = groups.lock();`) rejoignent leur classe par le type ; `function` n'étant plus un mot vide du C++, ses 79 locales ne se relient pas non plus au `namespace function`. Un appel de méthode sur une locale garde son lien par le nom.
- 19 novembre 2026 — **Le plein texte ne perd plus de mots à la maintenance nocturne (lucivy 4.3.12).** La
  compaction du dictionnaire retirait le texte d'un mot qu'aucun document ne citait plus, mais le mot restait dans
  une table d'attente qui n'était jamais vidée ; un fichier réindexé qui contenait de nouveau ce mot reprenait
  l'ancien id, sans texte, et ne sortait plus en recherche sur ce mot. L'index de code de la base du dépôt en avait
  perdu environ 7 500. Les textes morts restent maintenant un cycle en sursis, et la note de maintenance dit ceux
  qu'elle reprend. Les mots déjà perdus reviennent au rebâti du plein texte.
- 19 novembre 2026 — **Une invocation lit sous la vue de son contexte.** Un outil qui en invoque un autre, dans un
  autre backend (`InvokeToolNode`, `context: {"target": …, "view": …}`), lit désormais sous la vue que porte son
  contexte, au lieu d'être refusé (« vue contextuelle non disponible »). La réponse dit la vue lue. Un `view` explicite
  dans les arguments l'emporte, une vue inconnue de la cible est refusée en se nommant, et sans contexte il n'y a jamais
  de vue implicite.
- 20 novembre 2026 — **Une recherche par clé primaire ne lit plus de mémoire rendue pendant un point de reprise.**
  Le point de reprise d'une table de nœuds remplaçait la liste des blocs d'un groupe pendant qu'une recherche par
  clé primaire la parcourait : sous vingt écrivains, un lecteur pouvait mourir. Le remplacement attend désormais
  les lectures en cours, comme un ajout.

- 19 novembre 2026 — **Après une annulation qui n'a pas pu finir, une écriture déjà ouverte ne valide plus.** Quand
  l'annulation d'une transaction échoue en cours de route, la base demande à être fermée et rouverte, et refusait déjà
  tout `BEGIN` et tout `CHECKPOINT`. Une transaction d'écriture ouverte avant pouvait pourtant encore valider, et une
  validation forcée écrivait alors cet état à moitié annulé dans les fichiers. Son `COMMIT` est désormais refusé par
  le même message (« A rollback of this database could not complete… ») : on annule, on ferme et on rouvre la base ;
  rien de validé n'est perdu, le journal est rejoué à la réouverture. Le point de reprise automatique qu'une autre
  écriture avait demandé n'est pas écrit non plus par le dernier lecteur qui part.
- 19 novembre 2026 — **Une base neuve connaît le débit de son service d'embarquement dès le premier index.** Tant que
  l'index n'a pas mesuré son propre débit, l'hôte lit le débit que le banc a mesuré pour ce poste et ce service
  (`~/.config/rag3weaver/embedding-rates.json`, sous la clé `{modèle}:{adresse}@{poste}`), compté à moitié. Il dit
  d'où vient le débit : « débit de l'index », « débit du banc × 0,5 (mesuré le …) » ou « débit inconnu ».

- 19 novembre 2026 — **La conversation d'un chat se range en mémoire au fil de l'eau.** Chaque tour du chat de
  l'IDE s'écrit dans la mémoire déclarée par le dépôt (`bilans.memoire`). Quand les tours pas encore rangés
  dépassent `memory.slice_tokens` (50 000 jetons par défaut), une tranche se range en fond, sans retarder le chat.
  Quand la conversation approche de la fenêtre du modèle (`memory.compact_at`, 80 % par défaut), ou sur demande, le
  chat se compacte : il repart d'un contexte recomposé depuis ce qui est rangé, avec les deux derniers tours tels
  quels (`memory.keep_turns`), et la numérotation des tours continue. Un tour qui déborde quand même la fenêtre est
  rangé, puis rejoué une fois sur le contexte compacté, au lieu de finir en erreur.

- 18 novembre 2026 — **Un service posé à la main dit pourquoi il s'est arrêté.** Une déclaration `models.embed` (ou
  une autre capacité) peut nommer le journal de son service, `"log": "/chemin/absolu/du/journal.log"`. Quand le service
  ne répond pas et que la dernière ligne de ce journal est « ✗ arrêt : <cause> », l'hôte dit « service d'embarquement
  arrêté : <cause> » au lieu de « service déclaré mais pas joint », comme il le faisait déjà pour un fournisseur
  lancé par une activation.

- 18 novembre2026 — **En Python et en C, une fonction nommée `default`, `from` ou `of` est un appel.** Les mots ignorés de Python et de C étaient ceux de JavaScript ; ils viennent maintenant du langage (les mots-clés de Python, les mots réservés de la grammaire C). Sur les fichiers Python du dépôt, 3 liens de plus ; le C ne change pas. **Toutes les bases repassent une fois** (pointeur codeparsers : les mots vides en données, `72ab7a8`).

- 19 novembre 2026 — **Une nouvelle demande à l'équipier ne remplace plus la précédente.** Ce que l'équipier doit
  faire, c'est l'ensemble des demandes reçues depuis sa dernière fin de travail : la première sous « Request »
  (avec son heure), les suivantes sous « Follow-up ». Une précision envoyée en cours de route s'ajoute à la
  demande au lieu d'en prendre la place.

- 19 novembre 2026 — **Le pas suivant d'un équipier voit ce que le pas d'avant a fait.** Chaque pas reçoit un bloc
  « Previous step » : les fichiers lus et écrits, les commandes lancées et ce qu'elles ont rendu, dans la limite de
  `teammate.carry_over_chars` (8 000 caractères par défaut). L'équipier ne relit plus un fichier ni ne relance un
  test pour retrouver ce qu'il savait déjà au pas d'avant.
- 19 novembre 2026 — **Un outil de lecture relit une génération passée.** Sur une base de code à versions (le défaut
  d'un index neuf depuis le 14 novembre), chaque index fini publie une génération, et les outils de lecture
  (`search_code`, `usages`, `outline`…) prennent `view: {"layer": …, "rank": …}`. Sans rang, ils lisent la dernière
  génération publiée ; avec un rang, l'état de cette génération-là. La réponse dit la vue lue : sa couche, son rang, et
  s'il y a des lignes en attente au-dessus. Une couche ou un rang inconnu est refusé en le nommant. Une base d'avant les
  versions refuse `view` et se dit « à migrer ».
- 19 novembre 2026 — **Un point isolé que rejoint un nuage reste la première réponse à son vecteur.** Un index
  vectoriel bâti en parallèle pouvait perdre de vue un point loin de tout, inséré au tout début du bâti : une fois
  d'autres points posés près de lui, la recherche de son vecteur exact rendait un voisin à sa place (environ une fois
  sur trois au-delà de quatre fils). Le bâti commence désormais par une amorce de points insérés par un seul fil,
  réglée par l'option `seed_points` de `CREATE_VECTOR_INDEX` (1 000 par défaut, 0 pour le bâti d'avant). Elle ne
  change que le bâti, pas l'index : de 3 à 6 % de temps en plus, sans perte de rappel.
- 19 novembre 2026 — **Un L1 dit de quels tours il vient, et un tour dit ce qu'on en a retenu.** Un L1 rangé depuis
  une conversation porte son run et son intervalle de tours, que `recall_apports` rend ; la Source de la tranche
  aussi, avec son résumé. `get_slice` rend une tranche, par son chemin ou par un de ses tours, avec ses L1 et leurs
  fiches ; `list_slices` rend les tranches d'un run dans l'ordre ; `trace_turn` rend d'un tour sa tranche, les L1
  qui le couvrent et leurs fiches. Un tour pas encore rangé appartient à une tranche « ouverte ».

- 19 novembre 2026 — **Les tours d'une conversation expirent après 30 jours.** `purge_turns` efface les tours plus
  anciens que leur durée de vie (30 jours par défaut, ou le nombre de jours donné), avec leur plein texte. Les
  tranches rangées et les L1 qui en sont tirés restent. Seule une entité qui déclare son expiration peut ainsi perdre
  des lignes : un outil qui voudrait expirer des fiches est refusé, en nommant l'entité.

- 19 novembre 2026 — **On retrouve un tour passé par ses filtres ou par ses mots.** `list_turns` liste les tours du
  plus récent au plus ancien, filtrés par run, rôle, outil, statut et date : « l'appel d'archive en erreur d'hier,
  avec ses paramètres et son résultat ». `search_turns` cherche dans leurs mots, et c'est le seul outil qui les voit :
  les rappels ordinaires (`recall_fiches`, `recall_apports`) ne rendent jamais un tour. `read_turns` relit les tours
  d'un intervalle, chacun avec son état : encore indexé, ou disparu.

- 19 novembre 2026 — **Les tours d'une conversation s'écrivent dans la mémoire, et l'archiviste range une tranche par
  ses numéros de tours.** Chaque message d'un tour (la demande, la réponse, chaque appel d'outil avec ses paramètres et
  son résultat) devient une ligne de la mémoire par `put_turn`. Les secrets reconnus (clés et jetons de fournisseurs,
  `Bearer …`, clés privées) sont masqués avant tout enregistrement ; les paramètres et le résultat d'un outil sont
  bornés à 4 000 et 8 000 caractères, la taille d'origine dite. `render_turns` rend une tranche dans une seule forme,
  et `archive_slice(run, from_turn, to_turn)` la range en deux temps : les sujets de la tranche, puis chaque sujet sur
  sa fiche. Elle garde la tranche comme Source, et rend son chemin et jusqu'à quel tour le run est rangé.
- 19 novembre 2026 — **Un accord ne se publie qu'après son reçu.** Une décision sur une carte d'accord écrit
  d'abord son reçu dans le journal des décisions, puis publie l'accord. Sans journal, rien n'est publié, et l'erreur
  le dit : un accord ne semble jamais appliqué sans l'être. Un reçu dont la publication échoue est marqué « non
  posé ».
- 19 novembre 2026 — **Une vue par branche et par worktree.** Une branche suivie a sa couche d'histoire : sa vue lit
  les fichiers tels qu'à son commit, lus dans les objets git, sans checkout ni écriture dans aucun worktree. Un
  worktree suivi a sa couche de travail : sa vue lit ses fichiers non commités, et le reste depuis sa branche. Un
  backend qui déclare `tracked.writes.every_ms` tient ces couches à jour en fond, au plus `tracked.writes.max_work_layers`
  couches de travail (32 par défaut ; au-delà, la couche neuve est refusée en nommant le réglage). Le sélecteur
  `worktree:<motif>` prend les worktrees par motif de chemin (`*` et `?` dans un segment, `~` déplié).

- 19 novembre 2026 — **Une vue sur une branche ou un worktree disparu le dit.** Elle est refusée avant toute lecture,
  par son nom comme par son id : « vue « … » : couche finie le 2026-11-19 14:02 CET (sa ref ou son worktree a disparu) ».
  Avant, par son id, elle se lisait encore comme si la couche vivait.

- 19 novembre 2026 — **Un index fini publie sa génération.** Une vue sans rang lit désormais ce que lit un appel sans
  vue, et non plus l'état de la base au moment de sa migration vers les générations.
- 19 novembre 2026 — **`usages` répond deux fois plus vite pendant un premier index, et un arrêt brutal ne laisse
  plus de contenu dérivé manquant.** Un premier index pose les relations avant le texte complet du code : `usages`
  rend sa réponse complète en 12,2 s au lieu de 23,9 s sur rag3weaver/src, en 40,5 s au lieu de 74,9 s sur le dépôt,
  et l'index entier ne ralentit pas. Si l'index meurt avant de rendre ce texte, la base le sait : l'état dit
  « à rebâtir », et la prochaine recherche ou la reprise le rend avant de répondre.
- 19 novembre 2026 — **Un appel n'attend plus derrière un index sans le dire.** Une invocation d'un outil d'un autre
  backend ne prend plus le verrou du catalogue pour lire sa cellule : elle répond pendant qu'un index écrit. Une
  recherche en cohérence `Strict` attend le catalogue au plus 10 s, puis répond « occupé : une écriture (une
  indexation) tient le catalogue… », avec quoi faire : relancer, ou chercher sans `Strict` pour l'état validé.

- 19 novembre 2026 — **Un ADD ou un DROP de colonne attend les lectures ouvertes de sa table.** Une transaction qui
  lit une table la retient jusqu'à sa fin : un `ALTER TABLE … ADD`, `… DROP` ou un `DROP TABLE` l'attend, et la
  lecture relit ses colonnes au lieu d'être refusée. L'attente est bornée par `alter_lock_timeout` (5 s par défaut,
  et jamais plus que `lock_timeout`) ; pendant qu'un ALTER attend, les lectures neuves de la table attendent derrière
  lui, comme sous PostgreSQL. Un ALTER qui renonce dit qui il attendait : « reader 12 (read-only, open for 3400 ms) »
  ou « writer 15 (open for … ms) ». Un COMMENT, un RENAME ou un DROP d'index n'attendent pas les lectures.

- 19 novembre 2026 — **`CALL lock_tables([...])` : un paquet prend ses tables d'avance.** En tête d'une transaction
  explicite, la transaction tient chaque table nommée comme si elle y avait déjà écrit. Un ALTER validé depuis le
  `BEGIN` la refuse par « Schema changed, retry: » avant toute écriture : on annule et on recommence sur place. Une
  fois la prise faite, un ALTER ou un DROP de ces tables attend la fin du paquet ; deux paquets ne s'attendent pas.
  Une table inconnue est nommée ; en autocommit, l'appel est refusé.

- 19 novembre 2026 — **`usages` ne montre plus la déclaration d'un conteneur retiré.** Une classe retirée par une
  édition ne laissait pas partir ses déclarations : `usages bar` montrait encore « déclaré dans Foo — foo.h:3 »
  après la synchronisation qui avait retiré `Foo`. Les usages ne lisent plus que les lignes visibles de la base.
- 19 novembre 2026 — Dans le terminal de l'agent, ce que l'hôte attend se dit à côté de l'animation : « read_file README.md attend… (25 s) » pendant qu'un outil attend, « gemini-3.8-flash attend le fournisseur… (reprise dans 3 s) » pendant que le fournisseur retient le modèle, au lieu d'un « à toi » faux.
- 19 novembre 2026 — **L'analyse du code suit les imports d'un fichier sans une expression régulière par import.** Pour chaque scope et chaque import externe pas encore relevé, codeparsers compilait `\bnom\b` ; il cherche maintenant le mot entier directement, avec la même frontière. Sur 300 imports par 300 scopes : 12 s → 0,5 s ; sur rag3weaver/src, l'analyse passe de 4,9 à 4,5 s (une mesure, à luciepc). Les arêtes ne changent pas (sonde de marque, au couple près). **Toutes les bases repassent une fois** (pointeur codeparsers : le mot entier, `f164cb6`).
- 19 novembre 2026 — **L'analyse du code est 40 % plus rapide, dans tous les langages.** Pour chaque identifiant, l'extraction demandait à tree-sitter le parent d'un nœud, et tree-sitter le cherche en redescendant depuis la racine du fichier ; l'extraction lit maintenant les parents dans un index bâti en un seul parcours de l'arbre. En release : rag3weaver/src 4,1 → 2,4 s, le moteur 1,5 → 0,9 s, `tools/` 0,25 → 0,15 s. Les arêtes ne changent pas (sonde de marque, au couple près, sur Rust, C++, Python et TypeScript). **Toutes les bases repassent une fois** (pointeur codeparsers : le cache des parents, avec le suivi des imports, `828f855`).
- 19 novembre 2026 — **L'analyse du code est 40 % plus rapide, dans tous les langages.** Pour chaque identifiant, l'extraction demandait à tree-sitter le parent d'un nœud, et tree-sitter le cherche en redescendant depuis la racine du fichier ; l'extraction lit maintenant les parents dans un index bâti en un seul parcours de l'arbre. En release : rag3weaver/src 4,1 → 2,4 s, le moteur 1,5 → 0,9 s, `tools/` 0,25 → 0,15 s. Les arêtes ne changent pas (sonde de marque, au couple près, sur Rust, C++, Python et TypeScript). **Toutes les bases repassent une fois** (pointeur codeparsers : le cache des parents, avec le suivi des imports, `828f855`).

- 19 novembre 2026 — **L'analyse du code suit les imports d'un fichier sans une expression régulière par import.** Pour chaque scope et chaque import externe pas encore relevé, codeparsers compilait `\bnom\b` ; il cherche maintenant le mot entier directement, avec la même frontière. Sur 300 imports par 300 scopes : 12 s → 0,5 s ; sur rag3weaver/src, l'analyse passe de 4,9 à 4,5 s (une mesure, à luciepc). Les arêtes ne changent pas (sonde de marque, au couple près). Il part avec le cache des parents ci-dessus, pour une seule repasse.
- 19 novembre 2026 — **Le premier index d'une base passée aux versions tient sous le tampon du moteur.** La recopie
  des arêtes vers les lignes neuves lit chaque bout par sa clé : sur la base du dépôt, le repassage entier finit sous
  8 Gio (17 min, 7 Gio au plus pour tout le processus), là où il remplissait le tampon dès son premier paquet.
- 19 novembre 2026 — **Un équipier qui rend un compte rendu au lieu du texte demandé est relancé.** Quand un pas se dit réussi sans avoir écrit de texte, et que ses rapports ne font que décrire le travail, le modèle de la tâche juge si la demande attendait un texte. S'il manque, l'équipier repart une fois pour l'écrire, puis attend le superviseur ; si le juge ne répond pas, la boîte dit « fin sans texte, à vérifier ».
- 19 novembre 2026 — **Un équipier qui rend un compte rendu au lieu du texte demandé est relancé.** Quand un pas se dit réussi sans avoir écrit de texte, et que ses rapports ne font que décrire le travail, le modèle de la tâche juge si la demande attendait un texte. S'il manque, l'équipier repart une fois pour l'écrire, puis attend le superviseur ; si le juge ne répond pas, la boîte dit que la fin est à vérifier.
- 19 novembre 2026 — **Un appel n'attend plus sans fin l'ouverture de son backend.** Arrivé pendant qu'un backend s'ouvre (son schéma et ses index se chargent, parfois des dizaines de secondes), un appel attend au plus 5 s, puis répond que le backend s'ouvre et depuis combien de secondes, sans rien faire : on recommence dans un moment.
- 19 novembre 2026 — **Le plein texte d'un backend se bâtit sans positions par défaut.** Un manifeste sans
  `fts_positions` crée ses index lucivy sans positions. Mesuré sur la base du dépôt : −29 % de place (866 → 613 Mo),
  toutes les requêtes sous 100 ms, et les mêmes réponses, documents et spans compris ; l'indexation va 30 % plus vite.
  `fts_positions: true` dans le manifeste, ou `ftsPositions: true` dans la configuration d'une entité, garde les
  positions. Un index qui existe garde son schéma jusqu'à son rebâti.
- 19 novembre 2026 — **Le cache du fournisseur se lit, et un compte absent n'est plus un zéro.** L'usage d'un appel
  au modèle dit les jetons d'invite servis par le cache (compatible OpenAI, Gemini, Anthropic, et `timings.cache_n`
  de llama-server), et dit si le fournisseur l'a rapporté. Un run dit si l'un de ses appels l'a fait.
- 19 novembre 2026 — **Une décision par le modèle profite du cache du fournisseur.** Le tour système ne porte plus
  que l'instruction et la forme de la réponse ; le texte puis les étiquettes candidates ferment le tour utilisateur.
  Deux décisions sur le même texte commencent par les mêmes octets, et le fournisseur ne relit pas le texte entier
  à chaque jeu de candidats. Un gabarit garde son propre ordre.
- 19 novembre 2026 — **Une instruction refusée pour un schéma changé recommence d'elle-même.** Hors d'une
  transaction explicite, une instruction que le moteur refuse par « Schema changed, retry: » est rejouée par la
  connexion, trois fois au plus ; au-delà, l'erreur dit les essais. Dans un `BEGIN … COMMIT`, le refus remonte tel
  quel.
- 19 novembre 2026 — **Le journal plafonné d'une commande en fond garde sa fin.** Quand le journal dépassait son
  plafond, ce que la commande écrivait pendant la troncature se perdait sans être compté, et une commande qui
  finissait à ce moment perdait la fin de sa sortie. La fin est gardée, et l'en-tête compte tout ce qui est parti.
- 19 novembre 2026 — **Une base de code sur PostgreSQL a les générations.** Comme sur rag3db, une base neuve garde
  l'histoire de ses lignes : une édition retire au rang en attente et garde ce qui est publié. La visibilité s'y
  lit par un index.
- 19 novembre 2026 — **La chauffe du service d'embarquement chauffe ce qu'il calcule vraiment.** Elle passe par le même
  découpage que les requêtes (au plus 32 textes, sous le budget d'octets), au lieu des lots de 128 que conseille
  granite. granite-278m démarre ainsi sur l'iGPU de luciepc, où un lot de 128 longs textes faisait paniquer burn à la
  chauffe (le défaut de burn reste, à l'amont).
- 19 novembre 2026 — **La pose d'un service d'embarquement se prouve contre une tolérance mesurée.**
  `scripts/embed_parity.py` embarque un jeu fixe de 100 textes seuls, puis en lots de 8, 32 et 128, et dit l'écart
  entre lots : au plus 5,5e-5 pour granite-278m, 1,3e-3 pour bge-m3 (mesuré le 19 novembre). Une pose garde le bit près
  pour un même lot, et reste sous deux fois cette tolérance entre lots.

- 19 novembre 2026 — **Une requête de recherche passe devant les lots d'index au service d'embarquement.** Une requête
  de 4 textes au plus n'attend plus que le lot d'index en cours, jamais les suivants, et pas le trou d'une rafale sur
  une carte partagée. Mesuré pendant un index : la latence d'une requête au 95e centile passe de 116 ms à 38 ms, sans
  perte de débit pour l'index.

- 19 novembre 2026 — **Le journal d'index nomme les morceaux que le modèle a coupés.** Un service d'embarquement dit
  désormais quels textes son modèle a tronqués à sa fenêtre ; le journal d'index nomme les morceaux concernés (fichier
  et ligne) : « 3 morceau(x) coupé(s) à 512 jetons par le modèle : src/x.rs:120 (morceau 4), … ». Le compteur du
  service (`truncated_texts`) ne compte plus sa chauffe, qui disait 169 coupes à chaque démarrage de granite.

- 18 novembre 2026 — **La fin d'un index dit une libération ou une dette qu'elle n'a pas pu faire.** Une erreur en rendant les réclamations d'embarquement s'ajoute à la dernière ligne du journal, avec sa table et sa cause, sans en effacer la cause de fin ; une dette restante illisible se dit « dette inconnue », plus jamais « 0 ».

- 18 novembre 2026 — **Un modèle déclaré dit `access` et `provider`.** `access` dit la manière d'y accéder (`local`, `service`, `compatible`), `provider` le fournisseur (`openai`, `vertex`, `anthropic`, `llama_server`). L'ancienne forme, `provider` pour la manière et `protocol` pour le fournisseur, se lit encore **jusqu'au 29 novembre 2026** ; un modèle qui mêle les deux est refusé, en nommant les deux mots. `/model` rend les deux mots neufs.

- 18 novembre 2026 — **Un llama-server déclaré a le budget d'un modèle local.** Déclaré `compatible`/`openai` à une adresse de ce poste (`127.0.0.1`, `localhost` ou `::1`), un modèle de langage repart après une compaction avec la moitié de sa fenêtre, et non plus avec les 100 000 jetons d'un modèle du cloud.
- 19 novembre 2026 — Dans le terminal de l'agent, la réponse que l'hôte recopie dans la boîte ne s'affiche plus une seconde fois quand elle a déjà défilé : elle se reconnaît à son champ `origin`, et non plus à un texte français.

- 18 novembre 2026 — Dans le terminal de l'agent, ce qu'on tape pendant une commande `!` ne se garde plus jamais dans sa sortie, même tapé avant que la commande coupe l'écho : un mot de passe tapé avant l'invite de `sudo` se voit à l'écran, comme dans tout terminal, mais n'entre ni dans la consigne envoyée à l'équipier, ni dans le journal.

- 18 novembre 2026 — Dans le terminal de l'agent, ce qu'il attend se dit dans le style du thème : pendant une écriture, le verbe de la cause se déforme en glyphes du thème, un caractère à la fois ; pendant une réflexion ou une lecture, la cause prend la couleur du halo. Ce qu'elle nomme (outil, cible, modèle, durée) reste lisible.
- 18 novembre 2026 — **Un fournisseur mort au démarrage est nommé.** Le refus disait « « rag3weaver-embeddings » est
  mort avant de répondre » quel que soit le programme lancé par l'activation (une fixture, un fournisseur tiers, une
  copie renommée). Il nomme désormais le programme à côté du type de service : « « rag3weaver-embeddings »
  (fournisseur.py) est mort avant de répondre (code 70) ». De même pour un fournisseur qui vit sans répondre.
- 18 novembre 2026 — **Les relations d'un premier index se posent plus vite.** Quand une seule paire d'un paquet de liens existait déjà, tout le paquet passait par le chemin lent ; seules ces paires-là y passent maintenant. La pose des liens tombe de 7,5 à 4,6 s sur rag3weaver et de 26,5 à 17,8 s sur le dépôt, et les arêtes ne changent pas. Les bases ne repassent pas.

- 18 novembre 2026 — **En Python et en C, une fonction nommée `default`, `from` ou `of` est un appel.** Les mots ignorés de Python et de C étaient ceux de JavaScript ; ils viennent maintenant du langage (les mots-clés de Python, les mots réservés de la grammaire C). Sur les fichiers Python du dépôt, 3 liens de plus ; le C ne change pas. **Toutes les bases repassent une fois** (pointeur codeparsers : les mots vides en données, `72ab7a8`).

- 18 novembre 2026 — **En Rust, `Settings::default()` est un appel, et `std::fs::remove_file(…)` n'est plus un appel du projet.** La liste des mots ignorés de Rust était celle de JavaScript : `default`, `new` ou `from` n'étaient jamais relevés. Elle vient maintenant de la documentation de std. Et un chemin de la bibliothèque standard ne se relie plus à une fonction homonyme du dépôt, même avec un appel du projet sur la même ligne. Sur rag3weaver, 287 appels de plus sont reliés et 258 liens faux disparaissent. **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 8 ; pointeur codeparsers : les mots vides en données, `34c74e4`).

- 18 novembre 2026 — **Un texte trop dense pour bge-m3 est coupé, plus de panique sur la carte.** 11 000 « é » passent
  sous le plafond de 12 000 caractères, mais font 11 002 jetons, plus que les 8 194 positions de bge-m3 : le calcul
  paniquait sur la carte et le service s'arrêtait. bge-m3 coupe désormais chaque texte à sa fenêtre en jetons (8 192)
  et compte la coupe ; le service dit sa fenêtre et ses coupes dans son identité, et `RAG3WEAVER_EMBED_MAX_TOKENS`
  la resserre.

- 18 novembre 2026 — `rag3weaver-tty --plain --demande …` attend aussi un run que l'hôte reprend juste après sa fin (une consigne arrivée pendant le dernier pas) : la fin d'une demande, c'est une fin qu'aucune ligne ne suit depuis 2 s, la tâche n'étant plus en cours.

- 18 novembre 2026 — **Une méthode définie hors du fichier de sa classe est une méthode.** `void Foo::f() {}` dans un `.cpp`, quand `class Foo` est dans un `.h` de la même source, s'écrit `method` et non plus `function` : l'arbre compact montre une méthode. Une limite : si le `.h` est indexé après le `.cpp`, dans un lot suivant, la définition reste une fonction jusqu'à la prochaine réécriture du `.cpp`.

- 18 novembre 2026 — **Un embarquement par un fournisseur `compatible` peut estimer et indexer.** Depuis la clé du
  débit par adresse et par poste, un fournisseur `compatible` (une API d'embarquement au contrat OpenAI) n'avait pas
  d'adresse : l'estimation échouait, et un index de 512 morceaux et plus finissait en échec une fois ses vecteurs
  écrits. Il dit désormais son URL de base, sans les identifiants, et son débit se note sous elle. Un débit qui ne
  peut pas se noter se dit au journal sans faire échouer l'index.

- 18 novembre 2026 — Le terminal de l'agent a ses commandes et ses options en anglais, à côté des françaises qui marchent toujours : `/help`, `/steps`, `/name`, `/task`, `/repo`, `/log`, `/clear`…, et `--repo`, `--task`, `--request`, `--log`, `--steps`… Tab complète maintenant l'argument de `/task` et de `/repo`.

- 16 novembre 2026 — **L'ordre des ex æquo tient aussi d'une base réécrite à une base neuve.** Deux résultats au même score se départagent par leur chemin, leur ligne et leur nom (une version par son identité de contenu), et non plus par un identifiant que la réécriture d'une ligne change. Une base qui a son histoire et un index neuf du même arbre rendent la même liste.

- 16 novembre 2026 — **Une fonction définie plusieurs fois donne le type de celle que le fichier importe.** `let host = hote(…); host.hosted()`, où `hote` existe dans quatre modules avec quatre types de retour, n'était relié à rien ; c'est maintenant la méthode du type que rend le `hote` importé. Sur rag3weaver, 86 appels de plus sont reliés par le type. **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 7 ; pointeur codeparsers : le module du retour, `bd13385`).

- 16 novembre 2026 — **Deux expressions d'une même ligne ont chacune leur fichier.** Deux générateurs ou compréhensions Python sur une même ligne (`print(sum(… for x in A), sum(… for y in B))`) partageaient une seule arête vers leur fichier : l'une des deux restait sans fichier dans le plan et dans `usages`. Les 27 cas de la base du dépôt (scripts Python, une lambda de spdlog) n'en ont plus. **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 6 ; pointeur codeparsers : les octets du nœud, `d754ee5`).

- 16 novembre 2026 — **Une locale d'un motif de tuple ou redéclarée dit son type.** `let (mut catalog, _store) = make_pair(); catalog.drain()` vise la méthode du bon type, et `let outil = …?; let outil = outil.bind()?;` ne perd plus le type de `outil` : chaque `let` vaut là où il est écrit. Sur rag3weaver, 245 appels de plus sont reliés et 278 passent du nom au type. **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 5 ; pointeur codeparsers : les liaisons situées, `6291939`).

- 16 novembre 2026 — **Une ligne très longue ne fait plus un morceau géant.** Le découpage du code par lignes coupe une ligne plus longue que la taille d'un morceau (1 500 caractères pour le code) en morceaux de cette taille, et le contexte autour d'un morceau ne dépasse plus cette taille de chaque côté. Un fichier de données d'une ligne faisait un morceau de 53 000 caractères, que le vecteur ne savait pas chercher. Le code ordinaire se découpe comme avant ; une base déjà indexée garde ses anciens morceaux jusqu'à la réécriture de leur contenu.

- 16 novembre 2026 — **Une recherche lexicale rend le même ordre d'une base à l'autre.** Deux résultats au même score sortent désormais dans un ordre fixé par leur identité (le contenu ou la clé), et non par la place de leurs documents dans l'index ; la coupe aux k premiers prend en compte tous les ex æquo avant de trancher. Deux bases au même contenu rendent la même liste.

- 16 novembre 2026 — **Le journal d'index dit enfin ce qui a été coupé.** La ligne de nouveautés de la coupe au plafond
  (828ff28153) promettait que le journal d'index dise combien de textes avaient été coupés : il ne le disait pas,
  l'avertissement partait sur le bus d'événements du catalogue, que le journal ne lit pas. Désormais, après chaque
  passe, le journal écrit « N texte(s) coupé(s) à M caractères avant l'envoi au service « nom » », et aussi les
  textes tronqués par le modèle à sa fenêtre de jetons, qui n'y étaient jamais dits non plus. Deux index lancés dans
  la même milliseconde ont chacun leur journal.

- 16 novembre 2026 — **Un texte trop long ne fait plus tomber l'embarquement de tout son lot.** Depuis le 15 au
  soir, un seul texte de plus de 12 000 caractères (un fichier de données d'une ligne énorme) faisait refuser par
  le service chaque lot de 512, et un index neuf du dépôt restait sans aucun vecteur. Désormais, le client coupe
  chaque texte au plafond que son service déclare, et le journal d'index dit combien il en a coupé ; le service
  coupe lui-même pour un client d'avant, au lieu de refuser le lot. Ce qui dépassait le plafond n'est pas
  cherchable par le vecteur ; la ligne, elle, reste entière en base.

- 16 novembre 2026 — **Un membre d'une bibliothèque n'est plus pris pour un nom du projet.** `process.platform`, `path.join(…)` ou `process.env` dans du JavaScript étaient reliés à un `platform`, un `join` ou un `env` du dépôt. Le membre d'une bibliothèque standard ou déclarée (provenance `builtin` ou `dependency`) ne se relie plus par le nom, et un membre lu au niveau d'un fichier garde son propriétaire. Un paquet du projet garde ses liens. **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 4 ; pointeur codeparsers : le membre au niveau du fichier, `edfc72d`).

- 16 novembre 2026 — **Les outils de recherche de l'agent se choisissent mieux.** `search_code` se dit l'outil à prendre d'abord pour une question en mots, un « où est décidé… » ou un nom incertain, et `grep_files` l'outil d'une chaîne exacte seulement (descriptions en anglais, gabarits `code` et `atelier`). Au-delà de 1 000 lignes trouvées, `grep_files` refuse sans rien rendre, en disant le total, le seuil (`refuse_above`) et les dossiers où restreindre par `path_prefix`. `git rev-parse`, `git ls-files` et `git describe` tournent sans demander d'accord.

- 15 novembre 2026 — **Le repli d'une carte pleine peut aller vers une autre activation.** Avec
  `fallback: {"activation": "<nom>"}`, l'embarqueur d'une carte pleine (ou trop lente) lance ou rejoint une activation
  déclarée, sur sa propre carte et à sa propre `address`, au lieu d'un service posé à la main. Le repli doit être le
  même fournisseur, au placement près : seuls le périphérique, l'adresse et les variables de carte peuvent différer,
  et tout autre écart est refusé au chargement, nommé. Sa recette est attestée, et l'état le dit. Sa carte se mesure
  aussi : si les deux sont pleines, l'activation principale se fait, et l'état dit les deux mesures. Un repli pris pour
  le débit qui retombe juste après son retour double sa tenue, jusqu'à `fallback_hold_max_factor` (16 par défaut).

- 16 novembre 2026 — **Une méthode héritée se trouve par le type dérivé.** `newEntry->setOID(oid)`, où `newEntry` est un `TableCatalogEntry` et `setOID` une méthode de sa base `CatalogEntry`, n'avait pas d'arête : le type lu ne cherchait que dans la classe elle-même. Il cherche maintenant dans ses bases, la plus proche d'abord, et s'abstient si deux bases portent le nom. Sur le moteur et ses tests, 804 appels de plus sont reliés par le type. `RAG3WEAVER_INHERITANCE_DEPTH` règle la profondeur (4 par défaut). **Toutes les bases repassent une fois** (`REGLES_DE_L_ANALYSE` monte à 3).

- 16 novembre 2026 — **La synchronisation d'une base à générations retrouve ses garde-fous.** Une source tronquée (plus de fichiers disparus que `maxMissingRatio`) ou vide est de nouveau refusée sans `force` ou `allow_empty`, et rien n'est retiré ; le rapport dit les fichiers et les scopes qui partent ; le plan seul ne retire rien ; un fichier écarté à la lecture (généré, minifié) quitte l'index ; et `files_unchanged` compte les fichiers que l'écrivain n'a pas réécrits parce qu'ils n'avaient pas changé.

- 16 novembre 2026 — **Un appel C vers l'API C se voit.** `examples/c/main.c` appelait `rag3db_connection_init` et les autres fonctions de `src/c_api/` sans qu'aucune arête ne se pose : une source `.c` ne relevait pas ses `#include`, et `rag3db.h` perdait ses prototypes derrière sa garde `extern "C"`. Les appelants C de l'API, et ceux qui la voient par l'en-tête, sont maintenant dans `usages` et `impact`. **Toutes les bases repassent une fois** : `REGLES_DE_L_ANALYSE` monte à 2, pour toute la pile de la résolution d'arêtes de codeparsers (homonymes, marque « nom », receveurs, appels C).

- 16 novembre 2026 — `rag3weaver-tty --plain --demande …` reste attaché jusqu'à la fin de sa demande, et son journal porte les appels d'outil : un script peut le lancer puis lire le journal. Il rendait la main en 3 s quand une demande précédente de la même tâche avait laissé sa fin dans la boîte ; il ne suit plus que le flux de sa tâche.

- 15 novembre 2026 — **Une réindexation garde l'histoire d'un dépôt** : sur une base à générations, une ligne publiée qui change n'est plus réécrite sur place, elle est fermée, et la ligne neuve naît au rang en attente avec les arêtes qui y arrivaient ; un fichier supprimé est retiré, pas effacé ; dix sauvegardes ne publient rien ; un retour au texte publié efface l'attente. Le coût suit le diff : un fichier dont le contenu et la version de l'analyse (parseur, règles, gabarit) n'ont pas changé est sauté. **Chaque base repasse une fois en entier** à sa prochaine synchronisation (environ dix fois le temps d'un index ordinaire, 45 min sur ce dépôt, tant que l'écrivain travaille fichier par fichier), puisque ses fichiers n'ont pas encore de version de l'analyse, et de nouveau à chaque montée de `REGLES_DE_L_ANALYSE`, que `check_features` exige d'un lot qui change l'analyse. La publication dit les arêtes recopiées depuis l'ouverture.

- 15 novembre 2026 — **L'agent d'une tâche ouverte se renomme** : `POST /ide/teammate/name {backend, task, agent_name}` (le `/nom` du terminal) donne un nouveau nom à l'agent sans rouvrir la tâche ; le tour suivant le dit, et il est gardé avec la tâche. `""` lui rend le nom du backend ; un nom vide d'espaces ou sur plusieurs lignes est refusé en nommant `agent_name`.

- 15 novembre 2026 — **Un modèle de langage que le binaire ne sait pas joindre n'empêche plus d'ouvrir le backend.** Bâti sans la feature `openai-llm`, un backend qui déclare `models.llm` s'ouvre quand même, comme un backend sans service d'embarquement s'ouvre en plein texte seul ; son reçu dit « modèle de langage <nom> indisponible : la feature openai-llm n'est pas dans ce binaire », et c'est le tour de chat qui refuse, avec la même phrase. Le refus « pas de forme compatible » nomme les features.

- 15 novembre 2026 — `/nom <x>` dans le terminal de l'agent nomme l'agent de la tâche (`/nom -` lui rend le nom de son dépôt), et chaque ligne de l'agent porte son nom : `[Algareth · compte rendu]` au lieu de `[équipier · compte rendu]`.

- 15 novembre 2026 — **L'agent d'un dépôt a un nom et un personnage** : `agent: {name, persona}` au manifeste du backend. Le nom (« équipier » par défaut) est celui que l'équipier dit ; la persona est un personnage bref, ses motivations et ses goûts, techniques compris, par exemple « Tu as goût aux beaux paradigmes et aux abstractions ; tu préfères une interface claire à une astuce. » (600 caractères au plus). Elle colore le ton et peut peser sur un choix de conception, sans jamais primer sur la demande ni sur une règle. Une tâche surcharge les deux, et peut les recevoir à sa création (`POST /ide/taches {…, agent_name, agent_persona}`). Un nom vide ou sur plusieurs lignes, une persona trop longue : refusés à la lecture, en le disant.

- 15 novembre 2026 — Toute tâche reçoit le socle d'un agent de code, quel que soit le manifeste de son backend : lire par 200 lignes, remplacer un texte unique ou les lignes a à b, insérer, écrire un fichier neuf, chercher par motif, lancer une commande derrière la porte ; l'outil que le backend déclare sous le même nom gagne, et une tâche sans droit d'écrire n'en reçoit que la lecture.

- 15 novembre 2026 — **Le service d'embarquement ne meurt plus en silence.** Un calcul qui panique sur la carte (une
  réservation de mémoire refusée) rend un 503 nommé au client, au lieu d'une connexion coupée. Le service répond
  ensuite à toutes ses requêtes en vol, puis s'arrête avec le code 70 en disant sa cause en dernière ligne de son
  journal. Il ne sort plus jamais avec un 0 muet que systemd relançait sans rien dire, vingt et une fois en une
  après-midi pour le bge-m3 de luciepc. Un texte de plus de 12 000 caractères (`RAG3WEAVER_EMBED_MAX_CHARS`, dit dans
  l'identité) est refusé par un 413 nommé, sans calcul. Un fournisseur lancé par une activation, arrêté ainsi, est
  dit « service d'embarquement arrêté : <cause> ».

- 15 novembre 2026 — L'équipier ne se dit plus « fait » sans rien rendre : une demande où il n'a rien laissé (ni ligne dans la boîte, ni fichier écrit, ni plan clos) est relancée une fois en citant son step_done, puis attend l'utilisateur au plus teammate.reply_wait_s avant un échec nommé ; `expects: "none"` garde une demande silencieuse. Dans une tâche, il parle comme un agent de code et à l'utilisateur, son droit d'écrire se relit à chaque ouverture, et `git status` marche sous le bac.

- 15 novembre 2026 — **Une chaîne de méthodes du projet dit son type.** `let files = self.teammate_files()?; files.append(…)`, `let c = ctx.cancellation(); c.wait_timeout(…)` ou `GraphTool::from_mermaid(t).map_err(…)?` visent maintenant la méthode du bon type, et non plus un homonyme par le seul nom. Sur rag3weaver, environ deux mille arêtes de plus sont résolues par le type ; 123 faux liens de `.collect()` partent. **Toutes les bases repassent une fois** (pointeur codeparsers : les chaînes de méthodes, `65b1a93`).

- 15 novembre 2026 — **Une méthode standard ou une variante ne va plus à l'homonyme d'un autre fichier.** `reste.is_zero()`, `results.split_off(n)`, `params.join(", ")` sur une locale dont le type ne se lit pas, et `LogicalTypeID::STRING` ou `Flow::Stop`, étaient reliés par le seul nom à une méthode ou une fonction du même nom ailleurs dans le dépôt. Ils s'abstiennent maintenant, et `usages` les montre « par le nom » sans les attribuer. Sur le moteur, 2 329 fausses arêtes partent ; sur rag3weaver, 646. Une méthode propre au projet garde son lien. **Toutes les bases repassent une fois** (pointeur codeparsers : la marque « nom », `fad1b6f`).

- 15 novembre 2026 — **Le socle d'agent de code s'agrandit** : `write` crée un fichier neuf en entier et rend son diff (un fichier qui existe est refusé, sauf `force`), et `glob` rend les chemins d'un motif (`**/*.rs`) sans ce que `.gitignore` écarte. Avec `read_file` (200 lignes numérotées, « lignes a-b sur N »), `replace_text`, `replace_lines`, `insert_lines` (qui exigent une lecture récente des lignes visées), `grep_files` et `list_files`, c'est le jeu de fichier qu'une tâche reçoit pour travailler comme un agent de code ordinaire.

- 15 novembre 2026 — **Une requête trop longue ne fait plus tomber le service d'embarquement.** Avant d'être
  embarquée, une requête de recherche est coupée à `models.embed.query_max_chars` caractères (6 000 par
  défaut), sur une frontière de mot, que ce soit en dense, en dual ou en creux. La recherche dit la coupe, et
  le plein texte garde la requête entière. Une requête de 8 000 jetons demandait 4 Go d'attention à la carte,
  et avait fait redémarrer vingt et une fois le service bge-m3 de luciepc. Un plafond au-dessus de
  `context_tokens × 3` est refusé au chargement, et l'état dit la valeur et sa source.

- 15 novembre 2026 — **Carte pleine, l'embarqueur se replie vers un service déclaré.** Une activation
  peut déclarer la mémoire qu'elle prend sur sa carte (`required_mib`, plus `margin_mib`) et un débit
  minimal (`min_throughput`, sur `window_secs`). Avec `fallback: {"service": "127.0.0.1:7879"}`, une
  carte pleine ou trop lente fait servir l'index par ce service, modèle et dimension vérifiés, au lieu
  de charger une seconde copie du modèle sur une carte déjà prise (l'index de 904 s du 14 novembre).
  Le repli tient au moins `fallback_hold_secs`, puis revient à la carte quand elle a la place. Le
  journal d'index dit d'où vient chaque passe de vecteurs, et chaque repli ou retour avec sa cause.
  L'état d'index le porte aussi.

- 15 novembre 2026 — Le terminal de l'agent ne montre plus de mot d'état nu ni de verdict de l'hôte (« attend », « fini : fait sans plan », « étape faite ») : l'animation du thème tourne dès que l'équipier part, avec à côté ce qu'il attend (« le modèle répond… (gemini-3.8-flash, 12 s) », « run_command cargo check travaille… (40 s) ») ; quand c'est ton tour, chaque thème a son animation de repos ; une phrase dit seulement ce qui change quelque chose pour toi : une fin sans réponse, une erreur.

- 15 novembre 2026 — Dans le terminal de l'agent, une demande d'accord vit dans la zone vivante, le temps qu'on y réponde : la ligne d'état la dit même quand l'équipier s'anime, `o` ou `n` y répond, et l'historique n'en garde qu'une ligne, « accordé : … » ou « refusé : … », que la réponse vienne du terminal ou de l'IDE. Deux boutons, Oui choisi d'avance et Non, se choisissent par ← → et se valident par Entrée ; la demande se dit encore une fois le pas fini. Une proposition de déclarations du dépôt principal attend de même : `o` l'applique, `n` la rejette.

- 15 novembre 2026 — Le terminal de l'agent ne garde dans l'historique que la demande et la réponse : les appels d'outil, les étapes faites et les mots de l'hôte défilent sur une ligne discrète de la zone vivante, et restent lisibles par Ctrl-O et le journal ; `--etapes` ou `/etapes` remontrent tout.

- 15 novembre 2026 — Sous tmux, Maj-Entrée passe à la ligne dans le terminal de l'agent si tmux est réglé pour les touches étendues en CSI u (`set -g extended-keys on`, `set -g extended-keys-format csi-u`) ; le terminal lit le réglage et le dit quand il manque. Le tmux par défaut garde son repli dit, Alt-Entrée.

- 15 novembre 2026 — `/model` dans le terminal de l'agent : la liste des modèles de langage que déclare le manifeste de la tâche (le défaut et celui de la tâche marqués), et `/model <nom>` pour en changer ; l'hôte garde le choix avec la tâche et son chat le suit (`GET /ide/teammate/models`, `POST /ide/teammate/model`) ; un choix devenu inconnu se voit, et le chat refuse alors en disant de choisir.

- 15 novembre 2026 — Le terminal de l'agent a ses commandes : `/aide`, `/theme`, `/tache`, `/depot`, `/journal`, `/effacer`, `/context` (le remplissage du contexte du modèle) et les autres ; `!<commande>` la lance là où tourne le terminal, dans un pseudo-terminal où `sudo` demande son mot de passe, et sa sortie part à l'équipier, sans jamais le mot de passe ; Tab complète les commandes, leurs arguments, les exécutables et les fichiers ; l'historique des envois survit à la séance.

- 15 novembre 2026 — Les thèmes du terminal et de l'IDE deviennent des palettes nommées en OKLCH (huit couleurs par thème, un mode sombre ou clair) : leurs couleurs et leur coloration syntaxique en sont dérivées par un seul script, qui part de la couleur de palette la plus proche de la teinte voulue, tient le contraste WCAG ou refuse, et rougit si un thème a été retouché à la main. Les cinq thèmes sont convertis au plus près : écart moyen du code de 0,013 à 0,029 en OKLab, fond, texte et halo inchangés.

- 15 novembre 2026 — **Plusieurs modèles de langage dans un manifeste** : `models.llm` peut être une liste de modèles nommés, chacun avec son fournisseur, sa fenêtre (`context_tokens`) et son plafond de sortie (`max_output_tokens`), un seul `default: true`, et le budget du contexte qui repart après une compaction (`restart_budget_tokens`, 100 000 jetons par défaut en cloud, la moitié de la fenêtre en local) ; la tâche retiendra un nom, `/model` les montrera. Un manifeste d'aujourd'hui, avec un seul objet, se lit comme une liste d'un modèle par défaut, nommé d'après son modèle : rien à changer. Les erreurs se disent à la lecture : nom manquant ou en double, aucun ou plusieurs défauts, une liste ailleurs que sous `llm`, un nom inconnu avec la liste des noms déclarés.

- 15 novembre 2026 — Le terminal de l'agent montre ce que l'équipier lit et écrit : chaque appel d'outil numéroté, l'aperçu coloré d'une lecture dans la langue du fichier (un .md en prose, ses blocs de code dans leur langue), une écriture en lignes retirées et ajoutées, les blocs de code de la boîte colorés, et un extrait coupé qui le dit ; Ctrl-O ouvre un appel en grand dans un écran à part, l'historique intact derrière.

- 15 novembre 2026 — Un ALTER TABLE ou un DROP TABLE attend désormais les écritures ouvertes sur sa table, comme sous PostgreSQL, au lieu de passer sous elles. Une écriture n'écrit plus jamais une ligne sur l'ancien schéma : 100 lignes sur 100 ne lisaient pas la colonne ajoutée avant le correctif. Une écriture dont la table a changé de colonnes depuis le départ de sa transaction est refusée par un message qui commence par `Schema changed, retry:`, et se recommence ; c'est le geste que rag3weaver apprendra. De deux ALTER d'une même table, le second attend le premier, est refusé ainsi, puis passe relancé (il était refusé tout de suite avant). Un CREATE_VECTOR_INDEX tient la table en partagé : il n'arrête aucun écrivain, et un commentaire ou un index ne fait rien recommencer. Le prix, à savoir : un ALTER posé pendant une indexation en masse attend la plus longue transaction d'écriture (un paquet de 2 048 fichiers, ou le chargement final des relations), soit des minutes, et les écrivains qui arrivent attendent derrière lui ; en service, l'hôte ne fait d'ALTER qu'à l'ouverture ou à une montée de schéma. Le refus d'un ALTER qui attend trop longtemps nomme l'écrivain qu'il attendait. (branche `alter-attend-les-ecrivains`, cœur c++)

- 15 novembre 2026 — La saisie du terminal de l'agent s'écrit sur plusieurs lignes : la zone du bas grandit avec elle jusqu'à huit lignes, puis défile autour du curseur ; Maj-Entrée passe à la ligne là où l'émulateur sait la distinguer (kitty, WezTerm, foot, Ghostty), Alt-Entrée partout, et la saisie vide dit lequel. Sous tmux, qui fait de Maj-Entrée une Entrée, le terminal le dit ; ticket ouvert.

- 15 novembre 2026 — Le cœur Rust du pont navigateur : le protocole de l'extension Chrome (révision 5 du fork de jackwener/browsermcp), les baux d'onglet et deux gardes avant tout envoi, un onglet rendu à l'humain ne se reprenant que par un nouvel emprunt et les passe-partout restant fermés par défaut — sans extension ni route encore.

- 15 novembre 2026 — Les couches d'un dépôt se déclarent par un seul objet, `tracked` dans le manifeste du backend : une racine (calculée, vide ou déclarée) et des sources à sélecteur git (`branch:`, `refs:`, `worktree:`, `commit:`, `tasks`), chacune avec sa parente, son histoire et sa couche de travail ; même un cas que personne n'avait prévu se déclare. Sans rien déclarer, le worktree du backend et les tâches de l'atelier ; l'état de chaque backend dit sa racine, ses couches, leur parente (déclarée, inférée parmi les suivies, égales, ambiguë), les flux multi-env (develop → staging → main) nommés au lieu d'une parente fausse, et un identifiant stable par couche qu'un renommage de branche ne change pas. Une source `refs:`, un motif large, ne s'écrit qu'à la citation par défaut : cent branches ne coûtent pas cent écritures par fetch (`844d01247`, puis ce lot).

- 14 novembre 2026 — Le terminal de l'agent, rejoué contre un vrai hôte : une demande ne s'affiche plus deux fois sous tmux, « fini » ne se lit plus à l'ouverture d'une tâche qui repart, tous les genres de la boîte sont en français (compte rendu, étape faite…), la prose passe à la ligne entre deux mots, et le repli sous mosh garde sa commande entière. Le même essai a trouvé que l'équipier rend parfois un compte rendu au lieu du texte demandé : ticket pour archi.

- 14 novembre 2026 — La saisie du terminal de l'agent devient un éditeur de ligne : flèches, Début et Fin, sauts de mot, Suppr, Ctrl-W, Ctrl-U, Ctrl-K, historique des envois aux flèches, saut de ligne par Alt-Entrée, collage d'un bloc, Ctrl-C qui vide avant de quitter, AltGr gardé sous Windows ; prouvé au clavier à travers ssh, tmux et mosh. Plus de rouge uni : la prose de l'équipier prend la couleur du terminal, avec le Markdown courant (titres, puces, gras, italique), et les en-têtes de la boîte gardent l'accent du thème, en français.

- 14 novembre 2026 — Sous mosh, qui ne garde aucun historique au-delà de l'écran, le terminal de l'agent ouvre de lui-même un journal de la séance en texte brut, et dit dans sa zone vivante la commande qui le relit (`less <journal>`) ; `--journal <fichier>` fait de même partout. Rien à installer ni à régler ; les journaux de plus de sept jours partent d'eux-mêmes. Rouge puis vert sous mosh par le harnais, la latence inchangée (47 ms).

- 14 novembre 2026 — Le terminal de l'agent se tient sous tmux et sous mosh sans rien exiger : affichage de 14 à 48 ms en médiane, écho de 0,3 à 17 ms, couleurs des cinq thèmes justes (tmux les ramène en 256 quand il le faut), position du curseur rendue par le multiplexeur. Seule dégradation corrigée : Échap attend 500 ms sous tmux, Ctrl-G arrête désormais sans délai ; l'historique perdu sous mosh a son ticket.

- 13 novembre 2026 — Le terminal de l'agent est mesuré à travers ssh, dans les deux sens entre deux machines : environ 47 ms de l'hôte à l'écran, 11 à 20 ms pour l'écho d'une frappe, 3 Ko/s pendant un pas, le redimensionnement, les touches et les couleurs des cinq thèmes vérifiés. La mesure a trouvé un vrai défaut : sans réponse du terminal à la position du curseur, la vue paniquait ; elle passe maintenant en texte brut en le disant (`ec4f7aa6d`).

- 13 novembre 2026 — On répond à l'équipier depuis le terminal : sa demande d'accord pour une commande s'affiche avec la commande, `o` l'accorde et `n` la refuse ; sa question se répond par la saisie ; et son état (attend, en erreur, fini) vient de l'hôte. Prouvé par le vrai chemin de l'hôte avec un faux équipier qui attend un accord (`212893a17`).

- 13 novembre 2026 — Le terminal de l'agent de code change d'univers : au thème « daemon » s'ajoutent **forêt**, **cyberpunk**, **cyborg** et **alien** (`--theme <nom>`), chacun avec ses trois animations (réfléchit, lit, écrit), sa palette du code et un jeu ASCII, tous tenus au même contraste minimal contre leur fond ; la règle a relevé d'un cheveu trois couleurs de daemon (`56deb90ea`, `87061f03c`).

- 13 novembre 2026 — Un index physique natif neuf BM25 sans modèle dense peut ingérer ses contenus dérivés, publier son état et reprendre le même programme après interruption, avec fermeture/réouverture et recherches vérifiées ; raccord synthétique qualifié, sans migration des index existants ni projection de coordonnées fichier (`b0a5177c0`).

- 12 novembre 2026 — Deux réponses à la même carte d'accord ne republient plus un droit ; un usage CetteFois consommé reste consommé et un refus gagnant n'est pas annulé par un oui concurrent.

- 12 novembre 2026 — Les gabarits notebook et validated-result conservent BGE-M3/1024 mais laissent chaque poste fournir ses adresses de service ; une adresse explicite dans une copie reste prioritaire. Les configurations utilisateur existantes ne sont pas migrées.

L'inverse d'une feuille de route : ce qui est **atteint**, en une ligne par grande
étape, jamais par commit. Une ligne entre quand une capacité nouvelle est sur
master, prouvée, et qu'on peut la montrer. Les titres sont faits pour accrocher,
le reste de la ligne dit en une phrase ce que ça change ; le hash dit où.

## Novembre 2026

- **15 nov. — Chaque surcharge garde ses arêtes, et un paramètre C++ son nom.** Des homonymes de même
  signature (les constructeurs d'une classe, deux `impl Trait for …`) avaient un seul identifiant dans
  l'analyse, et leurs arêtes se rabattaient sur le dernier : sur le code de rag3weaver, 65 scopes n'avaient
  pas de `DEFINED_IN`, il n'en reste aucun. Un paramètre C++ par pointeur ou par référence (`Foo* p`,
  `const Foo& r`) n'était pas lu : les signatures le montrent maintenant, et son nom n'est plus pris pour une
  référence (22 177 fausses références en moins sur le moteur). **Toutes les bases repassent une fois**
  (pointeur codeparsers : homonymes et paramètres C++, `ff82d22`).
- **15 nov. — Les appels à `T::new()` se voient enfin.** `new` était un mot vide en Rust (copié de la
  liste de JavaScript, où c'est un mot-clé) : aucun appel à un constructeur `new` n'était relevé, et
  `usages` de `Inner::new` ne rendait rien. Sur le code de rag3weaver, les relations vers un `new` passent
  de 542 à 2 894, et les scopes qui en appellent un de 403 à 1 596 ; un échantillon trouve le `new` du bon
  type à chaque appel. Le même correctif vaut pour Python et C. Et `fmt/format.h` retrouve ses parents :
  une macro seule sur sa ligne (`FMT_BEGIN_NAMESPACE`) n'ouvre plus une fonction anonyme, ses 45 fonctions
  sont de nouveau sous leur namespace, 481 scopes au lieu de 455 (codeparsers `5f7c837`).
- **15 nov. — Les dépendances d'un vieux projet Python se lisent aussi.** `setup.cfg` (`install_requires`
  en lignes de continuation, `extras_require`), `setup.py` (la liste `install_requires=[…]` écrite en
  littéral), le `Pipfile` (`[packages]`, `[dev-packages]`) et les groupes de PEP 735
  (`[dependency-groups]`, un `include-group` n'étant pas un paquet) ; côté Node, les `bundledDependencies`.
- **15 nov. — Les dépendances de conan, de CMake et d'un workspace Go se lisent.** Les `[requires]` d'un
  `conanfile.txt`, les `requires` d'un `conanfile.py`, les `find_package` et `FetchContent_Declare` d'un
  `CMakeLists.txt` deviennent des dépendances de C et C++ ; `go.work` se lit comme `go.mod` (ses `use`
  notés, ses `replace` suivis). Un port vcpkg garde son nom tel quel : le dossier de ses en-têtes n'est
  écrit nulle part dans le registre (ticket « source à trouver »).
- **15 nov. — Une méthode se retrouve sous son type, même hors de son bloc.** Un récepteur Go générique
  (`func (p *Pile[K])`) nomme son type `Pile` (deux de ses méthodes n'en avaient aucun) ; un bloc `impl`
  Rust porte le nom court du type (`impl<U> Foo<U>` → `Foo`) et le dit (`extends_type`) ; le chemin écrit
  du propriétaire est gardé (`parent_path` : `kz::Foo`, `crate::a::Barre`) ; une définition C++ hors classe
  est une méthode quand sa classe est dans le fichier ; `impl crate::Outil for …` et `impl Conv<u8> for …`
  se disent IMPLEMENTS. Deux colonnes neuves sur Scope, vides sur une base d'avant (codeparsers `5885e13`).
- **14 nov. — `~/lib/b` et `#utils/a` sont du projet, plus des paquets inconnus.** Les `paths` d'un
  `tsconfig.json` (commentaires et virgules finales compris) sont lus comme alias du dépôt, et les imports
  internes `#…` de Node sont toujours du projet ; un alias que les manifestes ne disent pas (celui de vite)
  se déclare : `workspace.imports: { javascript: { local_prefixes: ["@/"] } }` (codeparsers `7c2c5aa`).
- **14 nov. — Un `using` C# trouve son paquet NuGet.** Les `using` se lisent enfin (le parseur C# n'en
  trouvait aucun) et chacun a sa bibliothèque et sa provenance, sans rien deviner : `using
  Newtonsoft.Json.Linq` est une dépendance du `.csproj` (le paquet `Newtonsoft.Json`, au plus long
  préfixe), `System.Text.Json` est la bibliothèque standard (417 espaces tirés de la doc .NET), un espace
  du `RootNamespace` est du projet ; un alias (`using J = …`) lie son nom. Se lisent : les `.csproj`,
  `packages.config` et `Directory.Packages.props` (codeparsers `4194456`).
- **14 nov. — `import yaml` se reconnaît dans `PyYAML`.** Un nom de distribution Python qui n'est pas celui
  de son module (PyYAML → yaml, scikit-learn → sklearn, Pillow → PIL, beautifulsoup4 → bs4…) se relie
  désormais par une table livrée de 1 094 distributions (tirée de pipreqs, sa source et sa date en tête).
  Un dépôt déclare les siens dans son manifeste (`workspace.imports: { python: { distributions:
  { "mon-paquet": ["mon_module"] } } }`), qui complètent la table ou la remplacent (`replace: true`) ;
  une langue sans règles d'import est refusée en la nommant (codeparsers `85fe233`).
- **14 nov. — Un import se juge aux manifestes de sa langue, et Go garde sa casse.** Chaque manifeste
  range ses noms sous la langue qu'il décrit, et `go.mod` se lit (le module, ses `require`, ses `replace`
  suivis : un module remplacé par `../local` est du projet). Un chemin Go garde sa casse et ses tirets
  (`github.com/Azure/…` n'est pas `github.com/azure/…`), et les imports Go produisent enfin leurs
  bibliothèques. **À savoir** : une dépendance déclarée pour une autre langue ne compte plus — un nom
  que seul `package.json` déclare ne fait plus d'un import Python ou Rust une dépendance (codeparsers
  `6ba8478`).
- **14 nov. — Un fournisseur se déclare une fois, et chaque capacité le cite.** Le manifeste déclare
  ses activations par leur nom (`activations: { "bge-m3": {…} }`), et le creux, le relecteur et
  l'OCR d'un même processus le citent (`"activation": "bge-m3"`). Ils partagent un seul processus et
  une seule éviction : chacun tient son bail, et le groupe s'arrête quand plus aucun ne le tient.
  Déclaré à la demande, le groupe ne démarre qu'au premier appel d'une de ses capacités. Un nom cité
  qui n'existe pas est refusé au chargement.
- **14 nov. — Une écriture validée ne disparaît plus quand un autre COMMIT échoue.**
  Sous plusieurs écrivains, un COMMIT refusé (tampon plein, journal non synchronisé) était annulé
  après avoir rendu la main ; un autre écrivain qui validait juste à ce moment pouvait perdre ses
  lignes avec l'annulation. Le COMMIT refusé s'annule désormais avant de laisser passer quiconque
  (`373b5477b`, à poser avec la lib suivante).
- **14 nov. — Un fournisseur qui plante se relance, et le dit.** Un modèle déclaré `maintenir` ou
  `a_demande` dont le fournisseur meurt en plein travail est relancé une fois par le calcul suivant,
  identité revérifiée. Si la relance échoue, le refus dit les deux temps : parti, puis relancé une
  fois sans réponse, et quoi faire. Le `/sante` du relancé compte ses relances (`relances: n`), et un
  fournisseur qui meurt en boucle se voit sans lire un journal.
- **14 nov. — Le plein texte ne perd plus de mots, et une recherche filtrée classe comme sa vue.**
  lucivy 4.3.5 : une fusion de fond lancée entre deux commits ne fait plus perdre au dictionnaire les
  mots des segments neufs (un document pouvait sortir des recherches floues, et des exactes pour un
  mot qu'il était seul à porter). lucivy 4.3.7 : une recherche restreinte à des identifiants
  (`allowed_ids`) classe ses résultats comme si l'index ne contenait qu'eux, au lieu d'un score
  faussé par la taille du dépôt. lucivy `v4.3.5`, `v4.3.7`.
- **14 nov. — rag3weaver ne dépend plus d'openssl au bâti.** Le TLS passait déjà par rustls,
  compilé dans le binaire ; deux dépendances tiraient encore openssl sans s'en servir. Elles n'en
  tirent plus rien : un poste passé à openssl 4 bâtit à neuf sans rien installer ni régler, la CI et
  les utilisateurs aussi, et douze paquets quittent le lock (`015172c00`).
- **14 nov. — Chaque lourd a sa part de CPU, le poste garde ses cœurs libres.** `poste lourd` donne à chaque travail un quota CPU (les cœurs
  du poste moins deux, partagés entre les places) et le même nombre de fils aux outils (`CARGO_BUILD_JOBS`,
  `RAYON_NUM_THREADS`, `RUST_TEST_THREADS`) : quatre lourds qui saturent ne débordent plus des cœurs utiles,
  sans baisser le nombre de lourds.

- **14 nov. — Un modèle déclaré à la demande ne prend la carte que quand on s'en sert.**
  Un modèle déclaré `a_demande` ne démarre qu'au premier calcul : ouvrir le backend ne lance rien, une
  recherche par les mots seuls non plus. Il rend la carte après `rendre_le_bail_secs` sans appel,
  puis s'arrête après `inactivite_secs` sans usage, et revient seul au prochain index ou à la
  prochaine recherche dense, identité revérifiée. Joué en vrai par l'hôte de luciepc sur granite-107m
  (card2) : démarré pendant le premier index, la carte rendue 30 s plus tard puis libérée à 60 s,
  revenu en 4 s au second index (`2ed42a6cd`, `5286273ef`).
- **13 nov. — Un fournisseur peut tourner sur l'autre poste.** Le manifeste déclare l'hôte distant
  (`hote`, `adresse_distante`) : l'activation lance le modèle là-bas par ssh, dans une unité
  `systemd --user` à son nom (`rag3weaver-fournisseur-<modèle>-<port>`), le joint par un tunnel ssh
  et vérifie son identité. Un ssh en échec se refuse net, sans attente. Lucie voit et arrête ces
  unités d'une commande, et les services posés à la main ne sont jamais touchés. Joué en vrai du
  portable vers luciepc (`6eff62969`).
- **14 nov. — Une recherche par clé ne manque plus une ligne validée pendant un point de reprise.**
  Un lecteur admis pendant l'écriture d'un point de reprise pouvait chercher une clé déjà validée
  et ne pas la trouver ; la recherche par clé attend maintenant, quelques millisecondes au plus, que
  l'index ait recopié ses pages et publié son nouvel état (`0c41f9fe6`, posé le 14 nov.).
- **14 nov. — Un COMMIT sous un index vectoriel garde les lignes de toutes les tables.**
  Une transaction qui écrivait dans plusieurs tables, dont une portant un index vectoriel, pouvait
  valider sans les lignes de certaines tables de nœuds ; toutes sont maintenant validées ensemble
  (`2ac8080ca`, posé par la lib `0c41f9fe6` le 14 nov.).
- **14 nov. — Une fonction d'un fichier minifié n'embarque plus la ligne entière.**
  Le contenu d'un scope est borné aux octets de son nœud (codeparsers les donne désormais), et non à
  ses lignes : dans un bundle d'une seule ligne, chaque fonction portait la ligne entière, 844 Mo de
  trop dans l'index mesuré par lucivy. Le code ordinaire garde ses versions ; les fichiers concernés
  changent de versions à leur réindexation, jamais en silence.

- **14 nov. — Un même contenu ne s'embarque plus qu'une fois.** Une base de code neuve range chaque
  contenu de scope comme une version partagée : une fonction identique dans deux fichiers, ou
  déplacée, n'est embarquée qu'une fois, et chaque occurrence garde ses lignes et ses relations. Une
  base d'avant ouvre comme avant et se dit « à migrer » (`e62151904`).
- **14 nov. — Une tâche est une couche.** Chaque dépôt déclare ses branches suivies ; une tâche y
  entre avec sa parente, et l'état d'index dit les couches de chaque dépôt, leur parente et les
  ambiguës (`0672d624f`).
- **13 nov. — En JavaScript, un mot entre apostrophes ne passe plus pour un usage.** `external: ['fs',
  'path']` ne relie plus la configuration au `require("path")` : codeparsers b5c91e1.
- **13 nov. — Plusieurs onglets de l'IDE, un seul flux.**
  Les onglets d'un navigateur partagent le flux de l'hôte par un `SharedWorker`, qui porte aussi
  un petit état partagé entre les pages (la forme des fenêtres détachées à venir). Six onglets
  ouverts ne prennent plus les six connexions que le navigateur ouvre vers l'hôte ; une page
  quittée ferme son flux, et l'IDE n'attend plus une minute après quelques rechargements.

- **13 nov. — Une tâche de l'équipier ne se dit plus faite à mi-chemin.**
  Un pas qui dit ce qui reste n'est jamais une fin : le pas suivant part, la boîte le dit.
  Une request peut déclarer ce qu'elle exige (`expects: report` ou `approval`, par l'IDE, la
  boîte de Codex ou `mail send --expects`) : sans le report ou l'accord du superviseur, la
  tâche le dit et attend sans appeler le modèle.

- **13 nov. — Le grep situe ses matches dans les symboles.**
  `symbol_hierarchy_depth`, optionnel et à zéro par défaut, ajoute le contenant
  puis ses parents par inclusion de plages indexées, dans les outils code et atelier.
  Positions UTF-8, fraîcheur, ambiguïtés et coupures de budget restent visibles ;
  la couverture dépend des scopes réellement indexés. Livré d3f5a264d (source qualifiée6786c03b5).

- **13 nov. — Le manifeste peut démarrer son modèle dense local.**
  `models.embed.activation` compose une acquisition partagée, l’annulation
  indépendante d’un demandeur, le contrôle de l’identité et une chauffe visible.
  Première politique : maintenir le fournisseur local ; activation distante et
  éviction restent à venir. (`138268398`)

- **13 nov. — Les déclarations complètes ont leurs publications durables.**
  L'API Rust crée un catalogue dédié neuf, y conserve les valeurs et leurs
  reçus atomiquement et distingue l'événement de publication de l'empreinte
  du contenu. A→B→A garde trois publications ; un replay exact rend le reçu,
  historique si la tête a avancé. Identité étrangère, schéma hors contrat et
  entrée non stable refusent ; la migration physique reste une suite distincte.
  (`31db55abb`)

- **13 nov. — Le chat explore, code, teste et reprend sa tâche dans l’IDE.**
  Sur un projet Git isolé, Gemini via Vertex exécute un vrai test nommé, relit
  le diff et reprend la même conversation depuis la page. Le bac à sable lit
  les métadonnées vérifiées du worktree et l’histoire de son dépôt, sans ouvrir
  les administrations voisines ni ajouter d’écriture au principal.
  [Preuves et recette](everything-declarative/12-11-2026/04-parcours-agent-ide-vertex.md).


- **12 nov. — Explorer les symboles sans leurs corps.** `navigate_symbols` expose dans le
  dépôt et le relais contextuel de l'atelier l'arbre d'un fichier, les parents/enfants
  par plages et les membres partiels réellement indexés. Homonymes, limites, plages
  ambiguës et index périmés sont nommés ; aucune exhaustivité AST ou d'héritage promise.


- **12 nov. — Le diagnostic observe aussi les relations persistées.** Les
  configurations, définitions de relations et le journal sont lus dans le même
  snapshot RO ; une table absente reste distincte d'un ensemble vide. Le lecteur
  partage les décodeurs du catalogue et refuse les métadonnées malformées. Le
  rapprochement avec les déclarations garde séparés faits observés et fournis ;
  aucune génération durable ni migration appliquée n'en découle. (`f19e3cbb0`)

- **12 nov. — Un plan reconnaît les déclarations complètes qui lui ont été fournies.**
  L'API Rust compose et valide les schémas et configurations, lie les recettes
  et modèles fournis, puis compare leurs empreintes versionnées au plan figé. Un manque ou
  un contrat inconnu refuse ; cette correspondance ne prouve ni le stockage,
  ni une génération durable, ni le droit d'appliquer une migration. (`d2cb7f063`)

- **12 nov. — Un accord reprend la ligne montrée.** La carte accorde la ligne complète dans
  son domaine ; sa reprise lance réellement la commande, tandis qu'une variante repasse
  par la porte. Les accords à usage unique sont consommés atomiquement. Le droit de lire
  un script extérieur reste déclaré séparément dans le bac à sable. (`b42a4ada9`)

- **12 nov. — Un plan compare les gabarits depuis leurs contenus fournis.**
  L’API Rust fusionne base/local/cible, nomme les conflits et valide le candidat
  par le chargeur déclaratif fermé, sans repli disque ni extraction de cache.
  Les transitions de données ou ressources non qualifiées refusent ; acquisition,
  adoption persistée, application et politique vivant/épinglé restent à livrer.
  (`8b3fab422`)

- **12 nov. — Un aperçu décrit les correspondances de chunks et de vecteurs connus.**
  L'API de bibliothèque conserve occurrences, cellules et provenance sur des faits
  fournis ; elle refuse les valeurs manquantes ou incompatibles, sans modèle ni
  écriture. Son rapport reste explicitement non qualifié vis-à-vis des faits du
  plan : aucun transfert ni `apply` n'est livré. (`20e4e2ffc`)

- **12 nov. — Le plan de migration contrôle son historique.** `migration inspect`
  et `migration plan` exposent les métadonnées et un plan préliminaire en lecture
  seule ; fichiers modifiés, versions orphelines et états incohérents sont refusés.
  L'admission précède les effets d'ouverture et les modèles ; `apply` reste
  indisponible et aucune ancre existante n'est transformée. (`e4239bdda`)

- **12 nov. — Des occurrences distinctes partagent leur index.** Une déclaration de dérivée
  par contenu réutilise versions, morceaux et vecteurs dans une cellule ; la recherche publique
  conserve les occurrences, leurs données et leurs positions. L'option est éprouvée par
  manifeste, sans activer les gabarits code ni migrer les bases existantes. (`831d08a35`)

- **11 nov. — Les manifestes dérivés s’ouvrent selon leurs dépendances.** Racines, relations et
  schémas nommés composent leurs vrais faits ; une dérivée garde l’identité définie par sa
  dérivation, et les manques, cycles ou définitions incompatibles sont nommés avant tout appel
  à la base. Les propriétés de relations compatibles restent additives. (`bffbe5033`)

- **11 nov. — Les imports relatifs suivent la valeur exportée.** En JavaScript/TypeScript,
  les dépendances issues de `require` et des imports par défaut suivent le symbole ou la valeur
  exportée, même sous un alias local ; une instance mène à sa zone d'export. Les modules absents
  ou externes gardent une liaison marquée ; une ambiguïté reste non résolue. Ce contrat de
  navigation ne promet pas la destination lexicale du LSP : cinq désaccords stricts restent
  dans le [bilan de validation](codeparsers/11-11-2026/04-bilan-navigation-et-provenance.md),
  sans score global de précision. (`d92c0f4b7`, codeparsers `a730a9b`)

- **11 nov. — L’atelier cherche dans le dépôt choisi et suit ses commandes.** Huit lectures
  prennent une référence explicite de backend ; les liens gardent cette cible après troncature
  et rechargement. `wait_output` suit le journal d’une commande accordée. Une invocation vérifie
  et exécute la même version des déclarations, y compris pendant un rechargement. (`09e86e689`)

- **11 nov. — Le chat suit l'hôte par le flux et garde ses actions après une panne.**
  Au repos, il n'interroge plus l'hôte ; la fin du tour pousse son état, avec le même usage
  dans la barre et le récapitulatif. Une erreur conserve les outils déjà exécutés et leurs
  résultats, permet de reprendre et se dit aussi pour un tour relancé hors du formulaire.
  (`8d5139f9e`)
- **11 nov. — Un morceau partagé rend toutes ses occurrences admises.** En recherche dense et creuse,
  chaque occurrence garde ses champs et ses positions ; ses meilleurs scores sont conservés, les
  égalités ont un ordre stable et les filtres continuent de s'appliquer. (`6c4b5ad0c`)

- **11 nov. — L’archiviste garde le nom des fiches, même long.** Il choisit une candidate par un identifiant court, puis range la section sous son nom exact ; un identifiant inconnu ou ambigu est refusé. Les noms des bilans restent lisibles par le modèle. (`cx-memoire-alias-candidats`)

- **9 nov. — La jauge du contexte se voit avancer.** Elle écrit son pourcentage, garde une barre
  visible même à moins de 1 % d'un modèle à un million de jetons, suit chaque appel au modèle
  pendant le tour, et ne se perd plus quand l'hôte redémarre. (`jauge-du-contexte`)
- **9 nov. — Une commande en attente se décide d'un clic, et l'atelier repart seul.** Quand la
  porte de l'atelier met une commande en attente, la même carte d'accord la montre sous l'appel ;
  accorder laisse passer cette commande exacte, jamais toute sa famille, et la décision relance le
  tour sans qu'on retape rien ; la carte d'un chemin hors de la racine aussi.
  (`atelier-commandes-sur-la-carte`, `atelier-chemin-relance`)
- **9 nov. — Un modèle qui refuse se voit attendre, et n'attend plus sans fin.** Chaque recul du
  client du modèle après un 429 ou un 503 se dit au journal et dans le statut du chat, avec son
  numéro, son code et son attente. Chaque appelant borne ses reculs : cinq minutes pour un tour de
  chat, deux pour un pas de l'équipier, dix pour le juge. Au-delà, l'appel échoue en nommant la
  cause et le temps attendu, au lieu de dormir vingt minutes en silence comme l'équipier le
  9 novembre.
- **9 nov. — L'atelier lit et écrit, et demande avant de sortir de chez lui.** Il lit 200 lignes
  à la fois ou un scope par son nom, remplace un texte unique ou des lignes qu'il vient de lire, et
  rend le diff de chaque écriture ; un worktree qu'il a ouvert se réindexe, sans question. Hors de
  sa racine, ou sur un dépôt que l'utilisatrice tient, une carte sous l'appel demande l'accord, et
  chaque décision s'inscrit dans un journal à part. Un atelier posé neuf prend pour racine le
  dossier d'où on le lance, ou `~/rw-code`. (`atelier-lire-ecrire`)
- **8 nov. — En JavaScript, une locale ne se confond plus avec celle du bloc voisin.** Deux `const ctx`
  dans deux blocs d'un même fichier ne s'échangent plus leurs usages : codeparsers c660893, 20 faux
  sur 30 deviennent justes au juge TypeScript.
- **8 nov. — L'équipier travaille aussi sans git.** Une tâche sur un dossier qu'aucun dépôt ne
  suit s'ouvre dans une copie de ce dossier, se relit par différence et se fusionne par recopie,
  refusée si le dossier a bougé entre-temps. Une racine hors dépôt n'est plus « lue telle quelle,
  jamais écrite » : la tâche écrit dans sa copie si `task_writes` le permet. `git_init` en fait un
  dépôt, seulement si on le déclare (tache-sans-git).
- **8 nov. — Depuis le chat, l'atelier ouvre un worktree ou une branche.** La conversation de
  l'atelier (`rag3weaver-backend atelier`) attache un worktree déjà sur le poste par un mot
  (`attach_worktree`) : il est inscrit, ouvert, son index part en fond, et il paraît sous « Dépôts »
  sans recharger la page. `open_branch` ouvre une branche dans un worktree frère et l'attache, la
  commande git lancée dite dans la réponse ; `list_worktrees` dit chemin, dépôt, branche et index.
  Rien n'est cloné ni poussé. (8258fe56b, `atelier-open-branch-2`)
- **8 nov. — Un quota ne fait plus tomber le chat : une minute, puis le double.** Le client du
  modèle suit la règle de Lucie après un refus : une minute, puis le double à chaque refus, au plus
  dix minutes, cinq reprises au plus. Un 503 attend comme un quota, et le 429 que Vertex rend au
  milieu du flux se rejoue tant que rien n'a été écrit dans le chat. L'erreur finale dit ses reprises
  et son temps en minutes. Le chat, le juge des bilans, l'archiviste et l'équipier suivent la même
  règle ; le client Anthropic garde la sienne. (`llm-reprise-2`)
- **8 nov. — Ce que j'ai cherché se retrouve, avec ce que j'ai ouvert.** La vue « mes recherches »
  de l'IDE rend les recherches faites dans un dépôt, les miennes et celles des agents sous leur nom,
  la plus récente d'abord. Pour chacune, elle montre ses premiers résultats et ceux que j'ai cliqués,
  avec de quoi la relancer : tout est lu dans le journal des runs, où le clic se range aussi. Au
  passage, le journal ne perd plus un ajout fait pendant l'écriture d'un run, et un clic ne rajeunit
  pas un vieux run (`932197e79`).
- **8 nov. — Le score d'une ligne dit d'où il vient.** Une ligne fusionnée nomme le signal qui l'a
  placée (`bestSignal`) et l'échelle du score de son morceau (`chunk.signal`). Le morceau montré est
  celui du signal qui pèse le plus dans son rang, et non plus celui du plus grand score brut : un
  bm25 à 1,6 au troisième rang ne l'emporte plus sur un dense à 0,4 au premier (`d540813d5`).
- **8 nov. — Le code du chat a les couleurs du dépôt.** L'hôte colore un bloc par les grammaires
  tree-sitter qui indexent déjà le code (Rust, C++, TypeScript, Python, et six autres), pour
  l'IDE et le terminal à la fois. highlight.js ne sert plus que de repli (`POST /highlight`,
  coloration-b).
- **8 nov. — Une base dont le journal recopie puis met à jour une relation se rouvre.** Une
  transaction qui supprime une arête, la recrée par un COPY de relations, puis la met à jour, ne se
  rejouait plus après une mort : « not found in the forward direction », et la base de code de
  Lucie ne s'ouvrait plus. Le rejeu retrouve maintenant la relation du COPY par son décalage
  définitif. Le journal réel de cette base se rejoue, avec 106 612 relations dans chaque sens et
  aucun écart.
- **8 nov. — Une base rouverte retrouve toujours son index vectoriel.** Toute ouverture charge les
  extensions notées à côté de la base, même quand le journal est vide : une mort juste après un
  point de reprise laissait l'index attendre son extension. Une extension qui ne se charge pas ne
  passe plus inaperçue : la base s'ouvre, et SHOW_INDEXES le dit dans `extension_error`, avec le
  chemin et la cause.
- **8 nov. — Une phrase collée retrouve son fichier, et le surlignage ne demande plus rien à l'hôte.**
  Avec lucivy 4.3.2, une ligne de plus de 100 caractères copiée d'un fichier le ramène premier par
  le signal exact, et une requête entière garde son flou jusqu'à 900 caractères (mesuré : 464 ms à
  933) ; le surlignage des morceaux du seul vecteur lit les positions que le service bge-m3 rend,
  sans tokenizer ni modèle dans l'hôte (139 ms pour trois textes) ; et un second processus qui veut
  écrire une base déjà tenue est refusé en nommant l'écrivain en place (`80ca3d561`, `617de00da`,
  `0a8ff53d9`, `217dd10a1`).
- **8 nov. — Les fichiers d'annulation du dataflow ne s'accumulent plus dans `/tmp`.** À la fin d'un
  graphe, tous les fichiers `*.undo.json` de plus de 64 Ko sont supprimés avec le reste, au lieu d'être
  gardés par défaut (seules les migrations `migration-…` conservent leur annulation pour un retour
  arrière ultérieur) : la fuite de mémoire vive en `/tmp` est étanchée (`b860ea2dd`).
- **8 nov. — Un gros COPY de blobs tient dans un petit tampon.**
  Un seul COPY de 112 blobs d'1 Mio échouait sous 256 Mio de tampon (« buffer pool is full ») ; un
  COPY se borne désormais en octets, vide ses lignes au disque par lots sans attendre un groupe
  plein, les ajoute à la tête née du même COPY par copie-échange (jamais sous les pieds d'un lecteur),
  et écrit son journal par tranches : le COPY passe, forcé comme journalisé, annulé sans laisser une
  page (`dadbf0041`).
- **8 nov. — Un backend dont la racine a disparu le signale nommément.** Quand le dossier racine d'un
  workspace n'existe plus sur le disque (worktree supprimé), `daemon_status` porte « racine absente : <chemin> »
  et chaque outil touchant les fichiers, `index` et `estimate` compris, rend « la racine du dépôt a
  disparu (<chemin>) : rouvrez le backend sur une racine qui existe » plutôt qu'une erreur brute
  d'entrée-sortie (`b0a9ab6e5`, `1b9983b59`, `1de9c908c`).
- **7 nov. — Un appel dans une garde de `match` compte comme usage.** En Rust, `motif if
  verifie(x) =>` : la garde est du code, et son appel apparaît dans `usages` et `impact`. Avant,
  codeparsers prenait la garde pour une partie du motif et l'appel n'existait pas pour l'index
  (`vue_portee`, appelée seulement là, avait 0 usage) ; sur code-lourd, 19 appels de plus et
  aucune locale prise pour un appel. codeparsers 672a0d5.
- **7 nov. — Le flux de l'IDE ne perd plus un événement quand deux relais se croisent.** Un id
  tiré hors du verrou laissait un relais envoyer N+1 avant N, et N se perdait en silence : un
  jeton manquant en direct dans le chat (1 à 3 tours sur 8 sous un modèle rapide), une ligne de
  boîte de l'équipier. L'id se tire désormais sous le verrou des abonnés ; un témoin à quatre fils
  (8 000 publications, 7 577 reçues avant) le garde. Et la barre range chaque backend par la
  nature que son gabarit déclare (`kind`), son dépôt et sa branche lus dans son espace de
  travail. 23757c7d6.
- **7 nov. — Le chat tient l'ordre d'arrivée.** Une réponse de l'agent se lit comme elle
  s'est faite : mots, appel d'outil, mots, appel, réponse finale, pendant le tour comme après un
  rechargement ; chaque outil déplié dit son heure, sa durée et son résultat entier ; la liste
  ne saute plus pendant le flux, ni quand on déplie un outil ; le chat prend tout l'écran.
  3d09b32c2.
- **7 nov. — La barre parle en dépôts.** « Dépôts », « Mémoire », « Projets » : chaque dépôt
  attaché nommé par son dossier et sa branche, les worktrees de ses tâches par la leur ; sous
  chaque conversation, la jauge du contexte (le dernier appel sur le contexte du modèle déclaré),
  ses compteurs et les fiches écrites pendant la conversation ; les runs à rôle (l'archiviste…)
  dans les tâches de fond. Le mot « backend » ne paraît plus à l'écran du chat. 3d09b32c2.
- **7 nov. — Le journal de l'hôte dit l'heure et l'auteur.** Chaque ligne de `daemon.log`,
  celles du moteur comprises, commence par l'heure ISO à la milliseconde, et une ligne née d'un
  appel nomme son client, sa session et son dépôt : une rafale s'attribue. Le relais ne fige
  jamais l'hôte (sortie non bloquante, patience mesurée, lignes perdues comptées). 3d09b32c2.
- **7 nov. — Deux écrivains à la fois ne mêlent plus leurs nœuds sous un COPY de relations.**
  Une transaction qui créait des nœuds puis les reliait par un COPY pouvait, si une autre validait
  des nœuds dans la même table entre-temps, relier en silence les nœuds de l'autre (1000 → 1001 lu
  2000 → 2001) ; le COPY verse désormais les nœuds de la transaction dans leur table avant de
  résoudre la moindre clé, comme un COPY de nœuds le faisait déjà (`c4f8610b9`).
- **7 nov. — La recherche surligne ce que le vecteur a trouvé, filtre juste et ne s'étouffe plus sur un prompt collé.**
  Un morceau trouvé par le seul dense porte ses passages surlignés par bge-m3, calculés à
  l'affichage et nulle part ailleurs (0 appel à l'indexation, prouvé par un service qui compte) ;
  un filtre ne laisse plus passer dans le signal creux les morceaux d'un autre document ; et une
  requête de 200 mots répond en 80 ms au lieu de 26 s, en disant ce qu'elle a coupé (`c5a40d376`,
  `aaf475d4b`, `77d0b0676`).

- **7 nov. — Une lecture survit à l'échec d'une de ses instructions.** Dans une transaction en
  lecture seule, une instruction qui échoue (un index absent, un graphe projeté absent) ne fait plus
  refuser les suivantes : les signaux d'une recherche sous instantané ne tombent plus ensemble.
  Une interruption arrête aussi toute la requête, CREATE réécrit compris ; `17a094d12`.
- **8 nov. — Le code se colore dans le terminal, avec les couleurs de l'IDE.** Un bloc de code
  de l'agent est colorié par l'hôte (`POST /highlight`, les grammaires tree-sitter de codeparsers)
  et peint dans la palette du thème « daemon », lu par le terminal (l'IDE ne le lit pas encore)
  (`templates/themes/daemon.json`). Le bloc se tient entier jusqu'à sa clôture, se replie à la
  largeur sans perdre un caractère, et reste lisible sans couleur quand la langue est inconnue.
  f2e6e2521, 3696a71cb.
- **7 nov. — Le Daemon Code Summoning dans le terminal.** Quand l'agent réfléchit, des runes
  tournent autour de ⛧ (« INVOCATION DU CODE… ») ; quand un outil lit, un symbole alchimique se
  transmute ; quand il écrit ou exécute, le Glitch tire « COMPILING CURSE » et ses frères. C'est
  la page de Lucie (ragforge, déc. 2025) refaite en cellules, l'animation choisie selon ce que
  l'outil a le droit de faire. Elle tient sous ssh : 60 à 158 octets par image, au plus 1,6 Ko/s,
  et se dégrade en 256 couleurs, en 16, sans couleur et en ASCII. La vue dit le dépôt, la branche
  et la tâche, et ne montre que son worktree. f66e72d31.
- **7 nov. — Le terminal de l'agent de code a sa vue.** `rag3weaver-tty`, sans option, ouvre une
  vue inline en ratatui et crossterm, la même sous Windows, macOS et Linux. Le texte de l'agent
  coule dans l'historique du terminal (défilement, copie, tmux), et seules trois lignes se
  redessinent en bas : la ligne en cours, l'état (réfléchit, agit, attend), la saisie. Entrée parle
  à l'équipier, Échap l'arrête. L'écran se redessine au plus 30 fois par seconde : 28 octets par
  token mesurés, bornés à 35, pour une connexion ssh. 1fc1e24bd.
- **7 nov. — L'équipier se suit depuis un terminal, même à travers ssh.** `rag3weaver-tty --plain`
  lance une demande à l'agent de code et écrit au fil de l'eau ses tokens, ses outils et sa boîte.
  Après une coupure, il reprend là où il en était, sans perte ni doublon (`Last-Event-ID`, prouvé
  par un flux coupé au milieu d'un run). Il tourne là où est l'hôte, ou sur une autre machine par
  un tunnel. C'est un crate à part, sans le moteur, et chaque outil dit maintenant ce qu'il a le
  droit de faire (`policy` dans `describe`). cfc5cc8e8.
- **7 nov. — Chercher sans avoir ouvert un dossier.** La recherche de l'IDE se tape dès
  l'accueil, sur chaque backend, sur tout l'index ; depuis l'arbre, le dossier courant la
  suit comme un filtre (le `scope` de `search_code`), effaçable d'un clic. Avant, la saisie
  n'apparaissait qu'une fois un dossier ouvert, et ce dossier ne filtrait rien. e2d5c9c88.
- **7 nov. — L'IDE entier est en React.** Après le cadre, le chat, le fichier et la
  recherche du 25 octobre : les tâches de l'agent et leur relecture avec l'équipier, les
  bilans de session par fiche, l'arbre, le symbole rendu section par section, le graphe, le
  DAG vivant, les réactions, les propositions, et l'édition dans la page (CodeMirror du
  magasin embarqué, Ctrl-S sur l'empreinte lue, le conflit montré par sa différence).
  L'ancienne page n'a plus de vue à elle. 43d7489ee, 08d10babf, 7897d2c96, a4ffea748.
- **7 nov. — Un lecteur ne voit plus jamais les lignes d'une écriture annulée.** Un bloc
  entièrement annulé perdait ses versions, ce qui voulait dire « tout validé » pour un lecteur
  qui le tenait encore : 10 + 2 048 relations d'un COPY annulé comptées, 4 fois sur 60. Les
  lignes annulées sont désormais marquées telles, au grain du bloc, nœuds et relations ; `42b85dc62`.
- **7 nov. — Un appel C++ ne voit que ce qu'il inclut.** La résolution suit les #include
  et la déclaration d'en-tête : 299 arêtes justes sur 300 au juge clangd, et une mention
  qui s'abstient se dit au lieu de passer pour devinée. 9fd37ab1c.
- **7 nov. — La mémoire parle à Claude Code.** Des hooks posés dans une seule session
  d'essai, par un script qui crée son worktree : à l'ouverture, qui tu es et ce que tu
  tenais ; à chaque tour, les fiches en rapport, ce que d'autres ont changé dans les
  fichiers que tu touches, le dernier verdict du juge ; après une compaction, le défi
  d'identité ; à 70 % du contexte réel, la suggestion de ranger. Jamais bloquant, muet
  sans hôte. d42787227.
- **7 nov. — Claude parle au trait Llm.** L'API Messages d'Anthropic derrière le même
  trait que Gemini et les modèles locaux, en HTTP brut, réflexion adaptative rejouée,
  refus nommé ; un seul point de branchement rend tout modèle au reste du runtime.
  L'équipier et le juge peuvent désormais tourner sur Claude comme sur Gemini.
  90df16ace.

## Octobre 2026

- **26 oct. — La recherche surligne ce qu'elle a trouvé.** Les positions rendues par
  lucivy arrivent jusqu'à la page, au caractère, dans l'extrait de chaque résultat ; et
  l'avertissement « rien de probant » se tait quand la phrase entière a été trouvée.
  11d350001.
- **26 oct. — Un graphe dans un graphe, une fois par élément.** Un manifeste cite un
  sous-graphe par fichier et l'appelle une fois ou par élément d'un flux, les résultats
  rendus dans l'ordre ; et un flux qui ne se lit pas en une seule valeur est refusé au
  lieu de se taire. 1bd1be619.
- **26 oct. — Créer l'index vectoriel ne fige plus les écritures.** Le CREATE pose
  l'index, attend seulement les écrivains déjà ouverts, puis bâtit pendant que les
  autres écrivent ; un index en construction ou incomplet se dit dans SHOW_INDEXES,
  et la recherche répond par les mots en attendant. Format 43. 97daa41ed.
- **25 oct. — L'IDE change de peau.** Le cadre et le chat passent en React, shadcn/ui
  et lucide : mode sombre, les backends en cartes avec leurs tâches, le chat de la
  tâche et de l'atelier sur la forme du deck builder avec les outils dépliés pendant
  le flux ; le bundle est bâti par le dépôt, embarqué et vérifié, jamais chargé
  d'ailleurs. Les autres vues suivent une à une. 81fdc2f40.
- **25 oct. — La recherche trouve ce qu'on a sous les yeux.** La requête entière part
  à lucivy telle quelle, en parallèle d'une recherche par mots, et l'exact passe
  devant la fusion : « Vue d'ensemble » rend sa page aux rangs 1, 2, 3 au lieu
  d'être absente des trente ; les questions en langue naturelle gardent leur
  3 sur 3. 159087582.
- **25 oct. — L'équipier.** Un agent qui accomplit une tâche seul, par pas, et parle à
  un superviseur par une boîte aux lettres ; un plan quand il le faut, le hors-plan en
  proposition, et le juge à chaque pas ; sur Gemini, la doc d'un dépôt de test en un
  pas, notée 10. 0ab04909a.
- **25 oct. — Un lecteur ouvert avant le point de reprise n'est plus attendu.** Il relit
  sa génération, gardée à côté jusqu'au point de reprise suivant ; un lecteur nouveau voit
  l'écriture. f8c0c8df0.
- **25 oct. — Le juge juge aussi les outils.** À chaque run, un second rapport
  par outil appelé : un défaut typé par genre (paramètre manquant ou mal nommé,
  retour bavard, hors sujet, incohérent…) et par gravité, avec sa preuve exacte et
  la forme corrigée, rangé dans la fiche de l'outil ; sur Gemini, sept défauts
  nommés sur un outil volontairement faux. bdf5929c7.
- **25 oct. — Un point de reprise ne fige plus les lecteurs.** Une lecture entre,
  lit le dernier validé et rend la main pendant qu'il s'écrit ; les blocs neufs se
  bâtissent hors des verrous et s'échangent sous eux. 66994dd43.
- **25 oct. — Le juge de session.** Un agent relit chaque tour du chat par son
  journal, rejoue ce qui lit, vérifie le résultat, se compare aux sessions
  précédentes de la même tâche et range sa fiche de bilan dans la mémoire ; sur
  Gemini, il nomme la description d'outil qui a trompé l'agent. 4b64a98e5.
- **25 oct. — Le chat code dans une tâche.** Sur un dépôt étranger ouvert dans
  l'IDE, le chat lit, cherche et édite le code sur la branche de la tâche, jamais
  ailleurs, et mène à sa relecture ; Gemini le fait en 13 s. ae127d634.
- **25 oct. — Un dossier qui dit de quoi il parle.** Chaque fiche porte la version
  de son format, et le dossier un `manifeste.yaml` : une base reconstruite après un
  changement de format relit les anciens fichiers par leurs migrations, ou dit
  lesquels elle ne sait pas lire. bea6c6a98.
- **25 oct. — La recherche de l'IDE montre ce que l'hôte sait.** Chaque résultat
  avec son score et ce que chaque signal en a dit, l'état de l'index en tête, les
  replis en pied, et une case pour faire relire. b0e5451d0.
- **25 oct. — Une recherche ne peut plus tuer un écrivain.** Le plein texte (lucivy
  4.3.1) ne panique plus sous validations concurrentes, et une recherche en échec
  ne fait plus perdre d'écriture ni geler une validation ; prouvé 80 fois sur 80
  sous charge et par le témoin réel à quatre lecteurs. 277f8b11d.
- **25 oct. — La mémoire dans des fichiers qu'on lit.** Chaque fiche est un fichier
  Markdown (son état, ses ancres, ses apports) ; si la base se perd, elle revient
  entière de son dossier. d72bcf5e0.
- **25 oct. — Le plan d'un fichier dans l'IDE.** La fiche d'un fichier montre ses
  scopes imbriqués, rendus par l'outil `outline` en JSON (un Plan déclaré), chacun
  vers sa ligne et son symbole, avec ce que vaut cette lecture. cbb41d312.
- **25 oct. — La recherche dit ce que chaque signal a trouvé.** Chaque résultat porte
  le score et le rang du plein texte et des vecteurs, et `search_code` rend sa méta
  en JSON. 0427c2c2d.
- **25 oct. — Les grammaires d'aujourd'hui.** tree-sitter 0.27 : les enums du pont
  cxx rattachés à leur module, des fermetures devenues fonctions nommées, les
  méthodes de snappy à leur classe ; un recul connu dans fmt, en ticket. dfb706b07.
- **25 oct. — Les requêtes préparées ne s'accumulent plus.** Une préparation porte
  sa requête et la rend en mourant : quatre lecteurs d'un vrai dépôt tiennent dans
  7,1 Go au lieu de 30. fb4d83b65.
- **25 oct. — Un service revenu est repris sans rien redémarrer.** Un backend
  ouvert sans son service d'embarquement le retente, et se rouvre de lui-même dès
  qu'il répond : les vecteurs reprennent, l'avertissement dit toujours le vrai.
  2a5a38cb0.
- **25 oct. — Aucune écriture du plein texte ne se perd en silence.** Chaque index
  finit par compter ses documents contre les lignes de la base et dit l'écart, au
  journal et dans l'état. 4d1a4a0ee.
- **25 oct. — La recherche tient sans ses vecteurs.** Pendant un rattrapage,
  `search_code` répond par les mots et dit pourquoi le dense manque, au lieu de
  tomber en entier. c46561dd0, 1f9c07c7b.
- **25 oct. — Ce que la mémoire sait d'un fichier.** `cited_by` rend les fiches qui
  citent un chemin, un dossier, un symbole ou un source, avec leurs ancres et les
  apports qui le citent, lues par un Plan déclaré, sans Cypher. 665a4a97c.
- **25 oct. — Trier par ce qui arrive aux liens.** Un Plan déclaré s'ordonne par le
  max ou le min d'un champ des lignes liées (les fiches par la date de leur dernier
  apport), en Cypher comme en SQL. beda3d8f1.
- **25 oct. — Les colonnes gardent leur numéro pour toujours.** Une colonne
  supprimée laisse un trou à sa place au lieu de faire renuméroter les autres au
  point de reprise : plus rien ne bouge sous les plans liés, première marche vers
  un point de reprise qui ne fige personne (V2-1a, format 42). 4ae060070.
- **25 oct. — Le raisonnement se règle et se compte.** Chaque modèle déclare son
  budget de raisonnement (`models.llm.reasoning`, absent par défaut), et un run
  compte à part les jetons de raisonnement et ceux servis par le cache. 527a0356c.
- **25 oct. — Le chat de l'atelier est dans l'IDE.** Un agent qui lit tes gabarits
  et propose une modification depuis le navigateur, rien d'écrit avant Appliquer,
  jugé sur le résultat avec Gemini (« fais compter le compteur par cinq » : l'aperçu
  compte par cinq). a13b22417, 657e568bd, a454d6a91.
- **25 oct. — Le premier outil sans une ligne de Cypher.** `outline`, le plan d'un
  fichier, est un Plan déclaré en JSON, rendu dans les deux dialectes (rag3db et
  PostgreSQL) par l'IR du Plan. 89b5d5dbd, sur c1e6f7dd1.
- **25 oct. — Une base de fiches se reconstruit depuis ses fichiers.** Les fiches
  mémoire vivent en fichiers lisibles (en-tête YAML, bloc machine invisible), et la
  base perdue se refait depuis le dossier, à parité champ à champ. 80ea996c2.
- **25 oct. — Tout run s'arrête d'un clic.** Un seul chemin d'arrêt pour tout ce qui
  tourne dans l'hôte, et le bouton Arrêter dans le DAG vivant. 95c985c4c.
- **25 oct. — Un oracle juge nos relations.** clangd compare 300 relations C++ à la
  vérité du compilateur : 73 % justes, 5 % fausses sous le juge strict (218 et 14 sur 300), et on sait lesquelles. Rust,
  TypeScript, Python, Go suivent. Branche codeparsers/oracle-clangd.
- **25 oct. — lucivy ne se fige plus.** Le plein texte ne se bloque plus sous lecteurs
  et réindexation, et un shard sans écrivain ne perd plus d'écriture ; pris par une
  branche en attendant la publication. 44c790c20.
- **25 oct. — Le moteur sait quel moteur a écrit la base.** La version du format de
  stockage est posée à la main, l'en-tête et le journal nomment le bâti, et un
  moteur trop vieux refuse en le disant. f84433579.
- **19 oct. — Les lectures n'attendent plus la montre.** Pendant qu'un index
  s'écrit, chaque lecture voit l'état d'avant en moins de 100 ms (max 97 ms contre
  1 282). L4, L5, L6 : a5a6e63e6, b2ee0f8ce, 27f80e5ed.
- **19 oct. — Une relation douteuse se compte et se dit, elle ne se devine pas.**
  Plus de résolution par le fichier, le dossier ou le nom seul : la mesure sur une
  vraie base a refusé trois fois l'inverse. 9b22ef8d7, c2ef8a941.
- **19 oct. — Le catalogue dit tout.** Chaque chemin d'écriture publie sur le bus,
  en JSON, ce qu'il a réellement écrit. 60348d75a.
- **18 oct. — Le DAG vivant dans le navigateur.** Les nœuds s'allument pendant
  qu'un outil tourne, les composants React se rechargent à chaud, et le même IDE
  s'ouvre sur un dépôt étranger. C1, C2, lots 3 et 4, c15915b73.
- **18 oct. — L'hôte dort et se réveille.** L'hôte vit derrière une socket
  systemd : il s'arrête après 30 minutes d'inactivité et revient à la première
  connexion, avec un jeton stable. 
- **12 oct. — Un magasin de libs.** Chaque lib du moteur a son dossier, les
  binaires la trouvent par RUNPATH, et `courant` se pose seulement après le
  verdict.
- **11 oct. — Plusieurs écrivains par défaut.** Le moteur accepte plusieurs
  écrivains, avec des verrous nommés ; le second attend au lieu d'échouer.
  0a630b764.


## Recherche de passages dans des fichiers nommés (lot en validation)

`search_in_files` compose le découpage en lignes et le classement hybride dans un
graphe déclaré. Catalogue code/snapshot/atelier, résultats paginés avec lignes,
cache par durée de vie du modèle et attente creuse bornée ; lexical conservé si
le creux tarde. Validation ciblée et dépôt restent nécessaires avant livraison.
Les poignées `output:` restent le lot suivant, dépendant des poignées de sortie.
