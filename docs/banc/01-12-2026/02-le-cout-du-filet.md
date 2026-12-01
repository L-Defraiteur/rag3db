# Le coût du filet des modifications, 1er décembre 2026

Le filet (`teammate.watch_changes`, 30 novembre 2026) joue, après chaque outil d'un pas, le contrôle déclaré des
fichiers changés (`templates/dataflow/change_checks.json` : `cargo check` pour un `.rs`), et annule un changement dont
le contrôle échoue. Il est éteint par défaut « jusqu'à ce que son coût soit mesuré sur de vraies tâches ». Cette page
le mesure sur une tâche courte et déterministe.

## Le protocole

- DeepSeek V4.1 Flash par Vertex (raisonnement `medium`), Flash-Lite aux petits rôles, sur l'hôte isolé du banc
  (master `58c5e06e45`, son propre HOME, une garde qui arrête l'hôte si un appel payé n'est pas le modèle attendu).
- Une phrase qui nomme sa ligne ; des draws alternés sans puis avec le filet ; le coût lu au registre de l'hôte ×
  `prices.json`.
- Un plafond dur de 0,47 $ (le reste du budget accordé), dans la passe (un draw seulement si dépensé + pire draw ≤
  plafond) et dans le `monthly_cap` de l'hôte.

## Première paire : un contrôle déjà rouge (tâche f)

« Dans src/search.rs, la constante EMBEDDING_CACHE_MAX vaut 100 : passe-la à 200. Ne change rien d'autre. », sur une
copie de la crate rag3weaver seule : sa dépendance `rag3db` (`../../tools/rust_api`) manque, et son `cargo check`
échoue **avant toute écriture**.

| Draw | Filet | Appels | Durée | Coût | Résultat |
|---|---|---|---|---|---|
| f-1 | non | 12 | 42 s | 0,021 $ | juste, une ligne |
| f-2 | oui | 47 | 296 s | 0,111 $ | rien : chaque écriture annulée |
| f-3 | non | 16 | 90 s | 0,042 $ | juste, une ligne |
| f-4 | oui | 59 | 747 s | 0,181 $ | rien : chaque écriture annulée |

Le filet a annulé chaque écriture juste, sur un rouge qui n'était pas d'elle ; le modèle a réessayé par quatre voies.
Défaut déposé en ticket :
[`docs/rag3weaver-archi/tickets/2026-12-01-le-filet-annule-une-ecriture-juste-sur-un-controle-deja-rouge.md`](../../rag3weaver-archi/tickets/2026-12-01-le-filet-annule-une-ecriture-juste-sur-un-controle-deja-rouge.md).
Ce surcoût est celui des essais répétés, pas celui du filet.

## Seconde paire : un contrôle vert avant le pas (tâche g), le cas normal

« Dans src/scope.rs, la constante DEFAULT_ID vaut "default" : passe-la à "main". Ne change rien d'autre. », sur une
copie de la crate `rag3weaver-ir` seule (2 450 lignes, `serde` et `serde_json`), dont `cargo check` est vert en 2 à 3 s
avant le pas ; l'hôte a le registre cargo et la chaîne Rust réels, hors ligne.

| Draw | Filet | Appels | Durée du tour | Coût | Taux de cache | Résultat |
|---|---|---|---|---|---|---|
| g-5 | non | 6 | 20 s | 0,0086 $ | 0,72 | juste, une ligne |
| g-6 | oui | 6 | 24 s | 0,0133 $ | 0,47 | juste, une ligne |

Les deux tours font les mêmes quatre outils (`read_file`, `edit_file` refusé faute d'arguments, `replace_text`,
`step_done`). Le filet a bien joué dans g-6 : la cible de g-6 est touchée 3 s après l'écriture, celle de g-5 ne
l'est pas.

**Lecture.** Le filet n'ajoute aucun appel au modèle quand le contrôle passe. Il coûte le temps de son contrôle (ici
3 s, plus `settle_ms`). Les 0,005 $ d'écart viennent du cache, plus bas dans g-6 (0,47 contre 0,72) : à six appels,
c'est le jeu ordinaire du cache de Vertex, pas un effet du filet (les appels et leurs sorties sont les mêmes). Une
seule paire ne départage pas plus finement.

**Ce qui reste à savoir** : le temps du contrôle sur un gros dépôt (un `cargo check` à chaud de rag3weaver dure des
dizaines de secondes, à froid il dépasse les 180 s de `max_seconds`, ce qui ferait annuler l'écriture), et le coût
quand le contrôle rend vraiment une erreur au modèle.

## Dépense

0,377 $ pour les six draws, sur les 0,47 $ restants des 2 $ accordés pour M0 et le filet. Reste 0,093 $.
