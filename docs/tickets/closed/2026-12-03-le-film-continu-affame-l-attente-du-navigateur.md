# Le film continu affame l’attente du navigateur

- **État** : corrigé sur branche par 671c8f8ed7, attente rendue sous film ; sept régressions vertes sur ae794cfa7c, aucune intégration annoncée.
- **Famille** : produit
- **Gravité** : blocage des témoins IDE filmés
- **Atteignable en service** : non, navigateur de test uniquement
- **Touche rag3weaver** : oui, daemon_host/navigateur.rs sous cfg(test)
- **Signalé par** : Banc, diagnostic de prise métier
- **Ouvert le** : 2026-12-03
- **Pour** : Banc
- **Parent** : [Lecture board](../../banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md).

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


Sur 671c8f8ed7, l’attente retourne et le vrai acteur/read_file est visible
avant retour (held=true, conclusion=false). Les cinq contrôles métier passent.
Un autre refus de harnais, clic avant chargement des citations après remontage,
interrompt ensuite la prise (0/1/0, 70,59 s, Common p5tp2_if ROUGE).
Le film 1920×1080/50,64 s et les preuves restent conservés ; aucune annonce de
prise complète ni de verdict global vert. La prochaine source attend la citation
réelle avant le clic et cadre la bulle d’analyse plutôt que la seule clôture.


Clôture bornée au drainage affamant : attente rendue et lecture visible avant
retour sur671c ; sept contrôles complémentaires 7/0/0 surae794, portée
validation-v_x5cph7 VERT0/restes[]/nettoyétrue. Les refus métier/citation et le
fil initial figé restent portés par le parent et son autre fils, pas absorbés
par cette clôture. Produit identique a125/ae794 pour ces contrôles.
