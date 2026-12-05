# La démo d'équipe d'agents : où on en est, pour Codex

Le but (décision de Lucie) : **des agents à nous, en équipe, qui bâtissent eux-mêmes le backend** (ingestion,
schéma, requêtes) à partir d'un fichier sale et d'une consigne courte, pas un graphe tout fait. Règle : **chaque étape
est d'abord prouvée par nous** (graphe déclaré, puis faux modèle scripté), puis jouée par un vrai modèle, filmée.

## 1. Déjà prouvé : trois démos de données par graphes déclarés (sur master)

| Démo | Fixture | Témoin |
|---|---|---|
| Le magasin | `extension/rag3weaver/tests/fixtures/demo-magasin/` (export sale, entités `Produit`, `Releve`, relation `releve_de`) | `src/backend_demo_shop_tests.rs` |
| **Le concessionnaire** (voitures d'occasion) | `extension/rag3weaver/tests/fixtures/demo-concession/` : `concession-stock-vo-sale.xlsx` (13 annonces salies exprès), `modeles.csv` (versions ADEME, Licence Ouverte 2.0), `attendu.json` (6 vraies réponses, 7 pièges), `backend/` (entités `Modele`, `Annonce`, relation `annonce_de`, règles de nettoyage), `generer.py` | `backend_demo_dealer_tests::a_dirty_dealer_export_answers_a_customer_through_the_ademe_models` |
| Les recettes et le livret d'Halloween | voir `docs/orchestration/02-12-2026/01-rapport-de-la-session.md` | idem |

**Le catalogue de véhicules d'occasion que tu proposes existe donc déjà comme fixture** : réutilise
`demo-concession` (le classeur XLSX sale, et `attendu.json` pour **vérifier le catalogue contre le classeur**). Les
pièges y sont voulus : prix HT à ramener en TTC, « Hybride » écrit pareil pour un diesel et une essence (seul le
modèle ADEME lié le dit), marques écrites autrement, etc. Un prix « sur demande » serait un piège de plus à ajouter
par `generer.py` (même octets à chaque passe).

## 2. Le témoin 1 de l'équipe (banc) : un équipier seul, sur faux modèle

- **Ce qu'il fait** : un équipier reçoit l'export sale du magasin et la question, et fait tout par ses outils :
  découverte (lister, lire l'export, en lire un extrait, lire la question), puis `create_backend` avec le gabarit
  `donnees`, description de l'export, déclaration de `Produit`, `Releve` et `releve_de`, ingestion de 16 produits et
  16 relevés (16 liens, 0 orphelin), puis requête par le lien : les cinq vraies réponses, aucun piège.
- **Faux modèle scripté** (SSE factice, `faux-modele-par-fake-sse`) qui joue **le chemin idéal déclaré** à côté du
  témoin : chaque pas = outil, arguments essentiels, raison, apport. Un outil d'**alignement** compare ensuite la trace
  d'un vrai agent à ce chemin et classe chaque écart : (a) nos descriptions ou retours d'outil, (b) le modèle,
  (c) le chemin idéal était faux.
- **Où** : branche `banc/02-12-2026-equipe-temoin-1` ; tout est dans `docs/banc/02-12-2026/01-rapport-de-la-session.md`
  (sections « Le témoin 1 », « Le chemin idéal », et **« Reprendre »** avec les commandes).
- **Dépend de** lots qui doivent atterrir d'abord : A1 et A2 de tty (gabarit `donnees`, paramètre `backend` de
  `run_graph` et des vues, fichiers à `create_backend`), un lot d'ED, et `declare-schema` de banc (une entité déclarée
  par un graphe n'avait pas les champs de son schéma avant réouverture). Vérifier dans `queue.tsv` / `landed.tsv`.

## 3. L'équipe (archi, lots B) : en file ou à faire

- B1 `b1-team-roles` (en file) : les rôles déclarés dans `dataflow/agents.json`.
- B2 à B4 : `max_depth`, `max_usd`, `timeout_s` appliqués ; un backend épinglé par équipe ; l'orchestrateur qui
  découpe et attribue. C : l'équipe visible dans l'IDE (ED).
- Avant B2 : `witness-hosts-close-2` (fuite de descripteurs des témoins d'équipier, qui fait rougir les trains).

## 4. L'ordre qu'on suivait

1. Témoin 1 déposé (un équipier, faux modèle, chemin idéal).
2. **La petite tâche à deux agents**, d'abord scriptée, puis avec **DeepSeek** (par Vertex), **filmée dès le premier
   appel de chaque tentative** (`RAG3WEAVER_FILMER`, voir le film de banc, lot `film-2`), sous le **plafond de 10 $ par
   jour** accordé par Lucie pour nos démos ; comparaison au chemin idéal et liste d'améliorations des outils.
3. Ensuite le concessionnaire en équipe : un orchestrateur reçoit le XLSX et « Fais-moi un catalogue où je peux
   filtrer les voitures par prix et ouvrir leur fiche » ; ce que Lucie veut voir dans l'IDE : **une découverte qui
   devient un ticket** (un équipier signale les prix « sur demande », l'orchestrateur crée le ticket, l'attribue,
   vérifie le filtre avant de le clore), et le catalogue vérifié contre `attendu.json`.

## Règles pour ces essais

- Hôte jetable avec des données d'exemple, jamais l'hôte de démo de Lucie (7991) pour des essais.
- Gemini/DeepSeek payants seulement dans le plafond ; le dire quand une passe approche du plafond.
- Témoin rouge d'abord, sur un SHA figé (`tools/poste/red-then-green.sh` quand il aura atterri).

## Jouer avec un vrai modèle (Vertex) sur un hôte jetable

**Les identifiants** : un compte de service Vertex, projet `lr-hub-472010`. Le fichier se **pointe**, il ne se lit,
ne s'affiche ni ne se copie jamais (pas de `cat`, pas de `jq`, pas de copie dans un dossier de test) :

```bash
export GOOGLE_APPLICATION_CREDENTIALS=$HOME/git_workspaces/rag3db/.vault/vertex-sa.json   # chemin à luciepc
export GOOGLE_CLOUD_PROJECT=lr-hub-472010
export GOOGLE_CLOUD_LOCATION=global        # défaut du crate
export RAG3WEAVER_LLM=vertex               # l'intention de la passe gagne sur le régime
export VERTEX_MODEL=…                      # le modèle : DeepSeek V4.1 Flash par Vertex pour nos démos ; reprendre
                                           # l'identifiant exact de docs/banc/01-12-2026/02-le-cout-du-filet.md
export VERTEX_REASONING=medium             # la réflexion, comme les passes de banc
```

Le crate lit lui-même ces variables (`extension/rag3weaver/src/regime.rs` : `VERTEX_MODEL`, `VERTEX_REASONING`,
`GOOGLE_CLOUD_LOCATION`). Pour une suite qui exige le modèle : `RAG3WEAVER_EXIGER_GEMINI=1`, sinon les témoins se
sautent (un témoin sauté n'est pas vert). Voir `docs/procedures/push-d-un-lot.md` (section des suites à modèle).

**L'hôte jetable**, à luciepc, comme l'« hôte isolé » de banc (`docs/banc/01-12-2026/02-le-cout-du-filet.md`) :
- **son propre `HOME`** (un dossier neuf sous `~/git_workspaces/codex/…`), donc sa propre configuration, ses propres
  bases et son propre registre ; **un port libre** autre que 7991 (l'hôte de démo de Lucie, à ne jamais utiliser
  pour des essais) et autre que les services en place (7879, 7891…) ;
- **des données d'exemple seulement** (les fixtures `tests/fixtures/demo-*`), jamais les projets ni les tâches de
  Lucie ; voir le mémo « hôte d'e2e sans données réelles » ;
- **un plafond de dépense** déclaré à l'hôte (`monthly_cap`), et la garde de banc qui **arrête l'hôte si un appel
  payé n'est pas le modèle attendu** ; le coût se lit au registre de l'hôte ; **10 $ par jour** au total pour nos démos ;
- le binaire bâti depuis ton worktree (jamais l'arbre de Lucie), sous `poste cpu`, deux cœurs libres ;
- le **film** de chaque tentative dès le premier appel (`RAG3WEAVER_FILMER`, voir le lot `film-2` de banc) ;
- à la fin, **arrêter l'hôte** (par `pstree`, avec ses enfants) et effacer son `HOME` jetable.

Les données envoyées à DeepSeek partent chez un tiers : uniquement des fixtures, jamais du code ni des données de
client (`docs/orchestration/tickets/2026-11-27-des-mains-locales-pour-le-gros-modele.md`).
