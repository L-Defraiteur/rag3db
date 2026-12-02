# Rapport de la session G (optimiseur), 2 décembre 2026

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir. Ce rapport dit où en
sont mes lots, et comment les reprendre.

## Ce qui a atterri aujourd'hui

| Heure | Lot | Contenu | PR |
|---|---|---|---|
| 00 h 33 | `document-fixtures-xls-xlsb` | les fixtures xls et xlsb de la lecture des tableurs | 1056 |
| 01 h 13 | `poste-syntax-witness` | `poste` passé sous `/bin/sh`, avec son témoin `sh -n` | 1062 |
| 02 h 04 | `document-find-filters` | les filtres par colonne de la vue `find` d'un document | 1067 |
| 03 h 20 | `pin-lib-7c08a82e56` | épinglage de la lib des passes | 1069 |
| 03 h 38 | `table-cleaning` | `NormalizeTableNode` : lecture déclarée, vides, doublons | 1071 |
| 08 h 46 | `pin-lib-2589c50f6b` | épinglage de la lib actuelle ; le juge des lots a été rebâti dessus | 1092 |
| 09 h 22 | `table-cleaning-patterns` | les motifs déclarés (prix HT, km en milliers, année préfixée) | 1097 |
| 11 h 09 | `pdf-text-and-theme` | le texte de chaque page relu du PDF (lopdf 0.47) ; le thème du livre en données | 1102 |
| 12 h 17 | `ods-writer` | l'écriture d'un tableur en `.ods`, en ODF écrit à la main | 1106 |
| 14 h 45 | `ticket-vues-index-lock` | ticket : un témoin de vue bute sur `index.lock` sous la lib entière | 1115 |
| 18 h 36 | `document-pdf` | `builtin:pdf/document.typ`, le schéma des blocs `documents/document.schema.json` et sa notice | 1132 |

## Ce qui est en file au pousseur

- **`money-core`**, branche `money-core`, tête `5d6ca00fab` : `crate::money`, l'argent exact demandé par c7 pour la
  facturation de nect4r et les démos de données.
  - Un montant est un entier d'unités mineures d'une devise ISO 4217, à un scale de 9 au plus. Il se lit exactement
    d'un texte décimal ; une décimale en trop est refusée, pas arrondie.
  - Les sommes, comparaisons et tris ne valent qu'entre une même devise et un même scale.
  - Un taux (`Rate`) et un changement de scale (`rescale`) arrondissent selon un mode nommé : `half_even` par défaut,
    `half_up`, `down`, `up` ou `exact`.
  - `spread` répartit un total au plus grand reste : une commission arrondie une fois, sur mille lignes, retombe
    juste au centime près.
  - Les exposants des devises sont déclarés dans `templates/money/currencies.json` (166 devises).
  - Le module compile sans aucune feature, comme nect4r l'exige.
  - Huit témoins, vus rouges puis verts. Lib entière verte (3 484) et `CHECK_FEATURES VERT 8/8`.
- **`check-features-nect4r`**, branche `check-features-nect4r`, tête `c53230aaa3` : le jeu `nect4r`
  (`--no-default-features --features openai-llm,anthropic-llm`) dans `check_features.sh`.
  - Un jeu se nomme `nom:features`, et `--jeux` liste les jeux sans rien bâtir.
  - Son témoin, `scripts/test_check_features.sh`, est joué par `check_features` lui-même ; il a été vu rouge puis vert.
  - Le pousseur le classe parmi les lots rust ; son filtre de témoin est `as_donne_un_nom_stable`, et la passe joue la
    lib entière. `CHECK_FEATURES VERT 9/9`.

## Ce qui n'est pas commencé

Rien n'est en cours dans un worktree : tout est commité, poussé et déposé. La suite, dans l'ordre fixé avec c7 :

1. **`money-field`**, dès que `money-core` a atterri : `FieldType::Money`.
   - La valeur est `{"minor", "currency"}`, stockée comme le `Struct` existant (`currency STRING`, `minor INT64`).
   - Un champ déclare `currency` (une seule devise) et `scale` (au plus 9 ; par défaut, l'exposant ISO).
   - La normalisation, le type de colonne (`dialect.rs`), la valeur par défaut (`schema.rs`) et le schéma JSON.
   - Témoin e2e : un prix écrit puis relu exactement, et une somme par devise.
2. **`money-reader`** : la lecture déclarée dans `readers.json` (« 12 500 € », « 9,99 EUR », « $1,234.00 »), avec des
   symboles déclarés (`$` est ambigu : il prend la devise du champ, sinon il se dit ambigu) ; `read_as: money` dans
   `NormalizeTableNode` ; le type `money` du tableur (au format monétaire dans un xlsx).
3. **`money-evolution`** : un champ `number` ne devient `Money` sur une entité peuplée que par une conversion dite
   (`{"convert": {"to": "money", "currency": "EUR"}}`). La même voie mène un champ `Json` à `Money` (demande
   d'embarquement) : elle passe sans perte quand chaque valeur se lit comme `{minor, currency}`, et sinon elle est
   refusée en nommant la première valeur fautive.
4. **`document-format`**, après Money : `WriteDocumentNode` en docx (`docx-rs`) puis en ODT écrit à la main, à partir
   des mêmes blocs que `document.typ`, avec un témoin d'aller-retour par chaque lecteur.
5. **`tabulate-export`** : il attend le témoin du catalogue de tty (`ingest_columns`).

Accords pris aujourd'hui, à tenir dans ces lots :
- **avec embarquement** : le scale n'est jamais dans la valeur ; un changement de scale est toujours une conversion
  nommée, avec son arrondi. nect4r passera son `cost_micro` en `Money` au scale 6.
- **avec c7** : `half_even` par défaut, toujours déclaré et nommé.

## Reprendre

Aucun worktree n'est inachevé. Pour ouvrir `money-field` une fois `money-core` atterri :

```
# à la tablette
cd ~/git_workspaces/rag3db && git fetch -q origin master
git worktree add -b money-field ~/git_workspaces/G/<date>-money-field origin/master
git -C ~/git_workspaces/G/<date>-money-field submodule update -q --init extension/rag3weaver/codeparsers
# à luciepc (shell fish : ssh luciepc 'bash -s' <<'EOF' … EOF)
cd ~/git_workspaces/rag3db-pusher && git fetch -q origin money-field
git worktree add -q --detach ~/git_workspaces/G/<date>-money-field FETCH_HEAD
# target : réemployer ~/.cache/rag3weaver-build/target-G/ods-writer (son lot a atterri) ; ne jamais copier un target
```

Les endroits à changer pour `FieldType::Money` : `ir/src/value.rs` (`FieldType`, `normalize`),
`src/dialect.rs` (`ColumnType::from_field_type`), `src/schema.rs` (la valeur par défaut, `field_type_to_kuzu`),
`src/json_schema.rs`, `src/entity_evolution.rs` (la conversion dite) et `src/config.rs`.

## Le disque de luciepc

Le disque de luciepc était plein à 12 h 31 (64 Kio libres sur `/home`). J'y ai contribué en copiant un target de
13 Gio d'un lot vers un autre ; je ne copie plus de target (mémoire « un target cargo par session »). Mes journaux
sont alors sortis vides avec le code 101, et `check_features` de `document-pdf` a rougi : rejoué une fois de la place
rendue, il était vert.

- J'ai rendu 41 Gio, en effaçant nommément quatre targets de lots atterris, après un `lsof +D` à vide.
- Le relevé complet est rendu à c7 (`~/.cache/rag3weaver-build/notes-G/releve-disque.tsv` à luciepc). ed tient à lui
  seul environ 883 Gio de targets.
- Le ticket du 21 novembre, « un disque presque plein ne retient aucune passe », reste ouvert, et la journée lui donne
  raison : aucune passe ne s'est arrêtée d'elle-même avant de remplir le disque.

## Décisions attendues de Lucie

1. **Mes worktrees de lots atterris, à luciepc** (`~/git_workspaces/G`, une trentaine, environ 16 Gio). Leur retrait
   par `git worktree remove --force` a été refusé par le classificateur de ma session. Je ne l'ai pas contourné ; il
   faut ton accord.
2. **`~/.cache/optimiseur-mesure`** (38 Gio apparents, surtout des copies reflink des bases). C'est la mesure du
   15 novembre, gardée « jusqu'au mot de Lucie ». Son ticket (`docs/coeur-cpp/tickets/2026-11-14-les-deux-index-d-une-table-de-relations-ne-s-accordent-plus.md`)
   est ouvert, et la base `un-seul-sens` doit d'abord entrer au témoin de `check_rel_directions`.
3. **`~/.cache/uv`** (36 Gio, un cache Python qui se refait) : c7 te le demande.

## Tickets ouverts

Tickets de la session, sous `docs/optimiseur/tickets/` :
- **écrit aujourd'hui** : `2026-12-02-un-commit-du-temoin-de-vue-bute-sur-index-lock` (pour arbre principal) ;
- **les passes et le pousseur** : `2026-11-24-le-creneau-2-sort-sans-dire-pourquoi`,
  `2026-11-24-le-coupable-d-un-train-de-deux-est-repris-au-lieu-d-etre-rendu`,
  `2026-11-23-un-jeton-gh-perdu-se-dit-en-une-ligne-par-lot`, `2026-11-23-poste-compte-les-coeurs-pas-la-memoire`,
  `2026-11-22-un-creneau-2-sans-avenir-court-jusqu-au-bout`, `2026-11-21-un-disque-presque-plein-ne-retient-aucune-passe`,
  `2026-11-21-un-fichier-de-donnees-nomme-comme-un-script-fait-passer-un-lot-pour-du-code`,
  `2026-11-21-le-serveur-sccache-reste-dans-la-portee-de-la-validation`, `2026-11-20-un-creneau-2-meurt-sans-laisser-de-trace`,
  `2026-11-20-check-features-ne-garde-pas-l-erreur-de-cargo`,
  `2026-11-20-le-confineur-juge-les-descendants-avant-que-dbus-se-ferme`, `2026-11-16-le-plafond-par-defaut-de-poste-lourd-reste-a-40g` ;
- **l'hôte et les bases** : `2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes`,
  `2026-11-20-le-terminal-n-est-pas-installe-avec-l-hote`, `2026-11-19-le-repassage-d-une-base-migree-perd-des-usages`,
  `2026-11-19-le-repassage-d-une-base-migree-remplit-le-tampon`, `2026-11-16-ouvrir-bases-lit-une-route-status-inexistante` ;
- **les témoins et la CI** : `2026-11-22-le-processus-des-tests-meurt-en-sigsegv-a-sa-sortie`,
  `2026-11-19-le-cargo-du-bac-a-sable-herite-de-rustc-wrapper`,
  `2026-11-18-un-cas-du-generateur-de-retour-depend-de-la-longueur-de-home`,
  `2026-11-18-les-temoins-du-generateur-de-retour-laissent-leurs-dossiers-dans-le-cache`,
  `2026-11-18-les-suites-ecartees-de-l-e2e-entier-ne-tournent-jamais`,
  `2026-11-18-e2e-tx-par-paquet-arret-n-est-exigee-par-aucun-chemin`, `2026-11-14-monter-la-chaine-rust-a-la-derniere-stable`,
  `2026-11-14-la-chaine-rust-de-la-ci-flotte-celle-des-postes-non`,
  `2026-11-08-le-plein-texte-de-code-lourd-compte-plus-de-documents-que-de-lignes`.

Ouverts ailleurs, et suivis par moi : la perte des booléens et des dates d'un xls écrit par LibreOffice ; le délai
d'index de `symbol_navigation` sous charge ; le SIGSEGV Mesa (moteur).

Aucun appel de modèle payant aujourd'hui, sinon l'essai du juge après l'épinglage de 08 h 46 (environ 0,18 c).
