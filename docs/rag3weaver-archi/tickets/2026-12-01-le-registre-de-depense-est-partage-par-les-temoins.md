# Le registre de dépense est partagé par tous les témoins d'un processus

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : moyenne. Un témoin qui lit une dépense (le plafond d'essai, la dépense par tâche, le journal et son
  rapport) peut voir celle d'un témoin voisin, ou la sienne disparaître sous celle d'un autre ; en service, un seul
  hôte par processus, le défaut ne s'y voit pas.
- **Atteignable en service** : non (un hôte par processus) ; oui pour tout témoin de la lib
- **Touche rag3weaver** : oui (`usage_ledger::user_ledger`, `Ledger::of_user` sous `cfg(test)`, `model_source`
  qui enveloppe les modèles avec `user_ledger()`, `daemon_host/journal.rs`, `daemon_host/trial.rs`)
- **Pour** : archi
- **Signalé par** : ED, le 1er décembre 2026, en rendant robuste son témoin du journal (« rien depuis la visite »
  voyait la dépense d'un témoin voisin)

## Ce qui se passe

Sous `cfg(test)`, `Ledger::of_user()` rend un dossier propre au **processus**
(`rag3weaver-usage-witnesses-<pid>`), et `user_ledger()` le garde dans un `OnceLock` : tous les témoins de la lib, qui
tournent en parallèle dans un même processus, écrivent et lisent le même registre et le même `prices.json`. Un appel de
modèle d'un témoin voisin paraît comme dépense dans le journal d'un autre hôte de témoin.

Les témoins de la dépense l'ont contourné un à un : le plafond d'essai prend un modèle (et donc un tarif) propre à
chaque témoin et date son essai de l'instant du témoin ; la dépense par tâche filtre par la session de la tâche ; le
journal d'ED ne compte plus sur « rien depuis la visite ». Chacun de ces contournements est une règle de plus à
connaître pour écrire un témoin juste.

## Ce qu'on attend

1. **Un registre par hôte** : l'hôte porte son registre (un service injectable, `with_ledger`), que `model_source`
   reçoit pour envelopper les modèles qu'il construit, et que le journal, le rapport, le plafond d'essai et la dépense
   par tâche lisent ; en service, c'est celui de l'utilisatrice, comme aujourd'hui.
2. **Les hôtes de témoin ont chacun le leur**, sous leur dossier temporaire.
3. **Le témoin** : deux hôtes de témoin d'un même processus, chacun sa tâche sur un faux modèle tarifé ; le journal de
   chacun ne montre que sa propre dépense, et le plafond d'essai de l'un ne compte pas les appels de l'autre.
