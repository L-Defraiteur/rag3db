# Le film continu affame l’attente du navigateur

- **État** : en cours, rouge causal acquis, correction en qualification.
- **Ouvert le** : 2026-12-03
- **Pour** : Banc
- **Parent** : [Lecture board](2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md).

Sur e84 puis 1c7 et e025, la prise métier reste avant le retour de
`Navigateur::attendre`, malgré le fil natif visible dans les JPEG HD. e025
trace la dernière commande Runtime.evaluate225 répondue, sans commande suivante.
Le drainage `while recevoir(100ms).is_some()` exige du silence ; la capture
continue fournit des événements plus rapprochés et interdit de retester la
condition ou les bornes. La barrière enfant expire ensuite en conséquence.

Correction minimale : traiter un événement puis retester condition et bornes,
sans supprimer les événements ni modifier le runtime agent. Garder les refus,
JPEG et traces privés `banc-deployability-ide-20261203-{e84b498e01,1c7da7b88f,e025c2d9bf}`.
Qualification attendue : même parcours filmé, retour de l’attente, analyste et
lecture visibles avant réponse, résultat métier et sources ouverts, zéro payé.
Les témoins d’isolation et la lecture enfant41 restent distincts.
