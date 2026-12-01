# Le filet annule une écriture juste quand son contrôle était déjà rouge avant elle

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : haute. Avec `teammate.watch_changes`, un dépôt dont `cargo check` échoue déjà (une dépendance par
  chemin absente, un paquet qui ne se charge pas hors ligne) ne peut plus recevoir **aucune** écriture d'un fichier
  `.rs` : chacune est annulée, le modèle réessaie par toutes les voies, puis abandonne, en payant chaque essai.
- **Atteignable en service** : oui (toute tâche avec `teammate.watch_changes` sur un dépôt Rust dont le contrôle est
  rouge avant le pas : une crate copiée seule, un poste sans réseau, un dépôt déjà cassé que la demande veut réparer)
- **Touche rag3weaver** : oui (le filet des modifications, `change_checks.rs` et
  `templates/dataflow/change_checks.json`)
- **Pour** : archi
- **Signalé par** : banc, mesure courte du coût du filet du 1er décembre 2026 (DeepSeek V4.1 Flash par Vertex)

## Ce qui s'est passé

La tâche, courte et déterministe, nommait sa ligne : « Dans src/search.rs, la constante EMBEDDING_CACHE_MAX vaut 100 :
passe-la à 200. Ne change rien d'autre. » Elle a été jouée sur une copie de la crate seule (sans `tools/rust_api`),
par l'hôte isolé du banc bâti sur master `58c5e06e45`, avec des draws alternés sans puis avec le filet :

| Draw | Filet | Appels | Durée du tour | Coût | Résultat |
|---|---|---|---|---|---|
| f-1 | non | 12 | 42 s | 0,021 $ | la constante à 200, une ligne changée |
| f-2 | oui | 47 | 296 s | 0,111 $ | **rien** : trois `replace_text` et trois `edit_file`, tous annulés |
| f-3 | non | 16 | 90 s | 0,042 $ | la constante à 200, une ligne changée |
| f-4 | oui | 59 | 747 s | 0,181 $ | **rien** : quatre voies (`edit_file`, `replace_text`, `replace_lines`, un script), toutes annulées |

La passe s'est arrêtée au plafond (0,355 $ dépensés, plus un draw au pire, au-dessus de 0,47 $) avant f-5 et f-6.

Le contrôle `rust` du filet (`cargo check --quiet --message-format short`, au dossier du `Cargo.toml` le plus
proche) échoue sur cette copie **avant toute écriture** : `rag3db = { path = "../../tools/rust_api" }` pointe vers un
dossier absent, et `burn` ne se charge pas hors ligne. L'équipier l'a établi lui-même au tour f-2 (« le contrôle
échoue aussi sur l'arbre intact […] c'est l'environnement, pas ma modification »), puis a réessayé quand même, et
le pas s'est clos sur « raté ». Chaque écriture est jugée comme si son contrôle rouge venait d'elle.

## Ce qu'on attend

1. **Un contrôle se juge contre son état d'avant l'écriture.** Le filet joue le contrôle une fois sur l'état d'avant
   (au premier changement d'un fichier qu'il couvre, et en garde le résultat pour le pas). Un contrôle déjà rouge ne
   fait annuler une écriture que si l'écriture **ajoute** des erreurs (les diagnostics de `--message-format short`,
   comparés sans leurs numéros de ligne).
2. **Un contrôle rouge avant le pas est dit au modèle une fois**, avec sa cause, comme un fait de l'environnement :
   « le contrôle rust échoue déjà avant ton écriture (…) : tes écritures sont gardées, jugées sur les erreurs
   qu'elles ajoutent ».
3. **Le passage du témoin** : un dépôt dont le contrôle est rouge avant le pas, une écriture juste qui n'ajoute
   aucune erreur, est gardée ; une écriture qui en ajoute une est annulée et rendue avec cette erreur seule.

**Le témoin** : un faux modèle sur un petit dépôt dont `Cargo.toml` déclare une dépendance par chemin absente ; il
remplace une constante ; avec `watch_changes`, le fichier garde la nouvelle valeur. Puis une écriture qui introduit
une erreur de type est annulée, et le message rendu nomme cette erreur, pas celle de la dépendance.

## Ce que la mesure dit du coût du filet

Elle ne le dit pas encore : sur ces deux draws, le filet a **empêché** le travail. Le surcoût lu (0,11 $ et 0,18 $
contre 0,02 $ et 0,04 $) est celui des essais répétés, pas celui du contrôle. La mesure reste à jouer sur un dépôt
dont le contrôle est vert avant le pas, ou après ce correctif ; il reste 0,115 $ du budget accordé.
