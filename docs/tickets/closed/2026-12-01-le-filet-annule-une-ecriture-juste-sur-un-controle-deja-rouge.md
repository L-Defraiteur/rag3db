# Le filet annule une écriture juste quand son contrôle était déjà rouge avant elle

- **État** : fermé le 1er décembre 2026 par le lot `net-red-before-2`. Voir « Fermeture ».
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

## Fermeture

Le lot `net-red-before-2` (rouge 8da41c65c9, tête eaab4a77d3), déposé le 1er décembre 2026 après une passe verte (lib,
navigateur, les quatre suites e2e, `check_features` 8 sur 8) :

1. **Un contrôle se juge contre son état d'avant l'écriture.** Quand un contrôle par commande échoue, le filet le
   rejoue une fois sur l'état d'avant : les chemins changés sont remis comme l'instantané les tient, le contrôle joue,
   l'écriture est remise. Le résultat est gardé par état, dossier et contrôle. S'il était déjà rouge, seules comptent
   les erreurs que l'écriture **ajoute**, comparées sans leurs numéros de ligne et sans le résumé « could not
   compile ». Une écriture juste est gardée ; une écriture qui ajoute une erreur est annulée, rendue avec cette erreur
   seule.
2. **Le modèle l'apprend une fois par pas** : « le contrôle rust échoue déjà avant ton écriture (…) : tes écritures sont
   gardées, jugées sur les erreurs qu'elles ajoutent ».
3. **Les témoins**, `change_checks/a_check_red_before_judges_what_the_change_adds_tests.rs`, jouent un vrai `cargo
   check` : une dépendance par chemin absente et une erreur de type déjà présente dans un autre fichier (une constante
   changée est gardée), puis une erreur ajoutée (rendue seule).

**Ajouté au même lot, d'après la mesure de banc** (`docs/banc/01-12-2026/02-le-cout-du-filet.md`) : quand le contrôle
passe, le filet ne coûte aucun appel de modèle de plus, seulement environ 3 s ; mais un `cargo check` à froid d'un
gros dépôt dépasse les 180 s de `max_seconds`. **Un contrôle qui dépasse sa borne ne conclut pas et n'annule jamais** :
l'écriture reste, et le modèle lit « contrôle « rust » non conclu en 180 s : ton écriture est gardée, sans avoir été
vérifiée ». Cela inverse la règle du 30 novembre (« ne la garde jamais par défaut ») ; son témoin est devenu
`a_too_long_check_leaves_the_change_tests.rs`.

**Un défaut ancien trouvé en route** : chaque exécution d'un contrôle écrivait sa sortie dans un fichier nommé par le
seul processus et le contrôle ; deux contrôles à la fois dans un processus (deux tâches, deux témoins) lisaient la
sortie l'un de l'autre. Chaque exécution a maintenant son fichier.

**Le coût du filet sur un dépôt vert est mesuré** par banc (`docs/banc/01-12-2026/02-le-cout-du-filet.md`, la paire
g-5 et g-6) : aucun appel de modèle de plus, environ 3 s de contrôle. **Reste à mesurer** le coût quand un contrôle
rend vraiment une erreur au modèle.
