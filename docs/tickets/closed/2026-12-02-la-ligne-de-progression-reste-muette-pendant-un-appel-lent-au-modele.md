# La ligne de progression reste muette pendant un appel lent au modèle

- **État** : fermé le 2 décembre 2026 par le lot `ed-progress-waiting`. Voir « Fermeture ».
- **Pour** : everything declarative
- **Famille** : produit
- **Gravité** : défaut d'interface. L'interface ne doit jamais rester muette : une tâche lancée semblait figée.
- **Atteignable en service** : oui. Tout appel au modèle qui tarde (le premier après un redémarrage, un fournisseur lent).
- **Touche rag3weaver** : oui (`daemon_host/chat.rs`, `daemon_host/teammate.rs`, `daemon_host/thread_progress.rs`,
  `templates/teammate/thread.json`, `ui/ide/src/views/TaskThread.tsx`)

## Ce que c'était

Le 2 décembre à 4 h 47, sur l'hôte de démo, le premier appel d'une tâche à DeepSeek V4.1 Flash a pris 3 min 30 s. La
ligne de progression ne change qu'à chaque appel d'outil : pendant tout ce temps, la page de la tâche n'a rien montré
d'autre que la demande, ni progression, ni activité. Rien ne disait que l'agent attendait son modèle.

## Fermeture

Pendant qu'un appel au modèle n'a pas répondu (de `generation_start` à `generation_end`, dans les événements du tour),
la progression de la tâche est `waiting` : « en attente du modèle <nom> », l'instant du départ, et le seuil déclaré dans
`teammate/thread.json` (`progress.slow_after_s`, 30 s) au-delà duquel la page ajoute « réponse lente du fournisseur ».
La page compte les secondes elle-même (« depuis 12 s »), mises à jour chaque seconde. La réponse venue, la ligne du pas
revient. Témoin, rouge d'abord, par un faux modèle qui tarde :
`teammate_tests::the_progress_says_it_waits_for_the_model::the_progress_says_it_waits_for_the_model_while_a_call_has_not_answered`.
