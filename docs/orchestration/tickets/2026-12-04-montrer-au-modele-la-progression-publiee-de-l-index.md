# Rendre au modèle la phase et les compteurs déjà publiés par le suivi de l’index

- **État** : ouvert
- **Famille** : produit
- **Gravité** : réponse incomplète et relances inutiles
- **Atteignable en service** : oui, par show_progress dans le terminal pendant une première indexation.
- **Touche rag3weaver** : oui, hôte de l’atelier et résultat texte.
- **Pour** : orchestration et architecture
- **Signalé par** : Lucie pendant la première indexation sur la tablette le 4 décembre.

L’extrait de l’agent répète que les compteurs ne sont pas disponibles. Le flux du même backend publie une phase vecteurs à 41816 sur 118974 tandis que le texte consulte l’état occupé du catalogue. Ce signal n’établit ni la disponibilité ni l’absence d’une génération de recherche. Le dernier compteur doit correspondre au suivi en cours du dépôt demandé et ne pas survivre à sa fin. Le test doit confronter le résultat de l’outil à la trame du flux.

Le témoin ciblé lit le même échantillon de la phase vecteurs dans le flux et dans le texte de l’outil (600/1000). Après le verdict, l’ancien compteur disparaît. Contrôle réussi sur branche. La notification qui ouvre un tour est suivie séparément au ticket Archi du 16 novembre.

### Revue Archi du contrat d'identité — 4 décembre

ED4d3a50ab88/rapport20 et Recherche51a09843ce relus, produitb5b19/Archi99aed
recoupés sans composition ni essai. Accord borné : champ optionnel index_origin
(version/execution_id/observed_at_ms/target=label,root,context,git observés),
index mutable séparé. Capture unique avant lancement dans lancer_sur (y compris
reprise à ouverture), corrélation au journal accepté, carte/show_progress relisent
la même origine ; pas de nouveau Git côté carte. Persistance interne et lecture
sans ouverture requises pour réouverture, null si absence d'instantané.
HEAD observé au lancement ≠ commit effectivement indexé ; indexed_tree est
une métadonnée de publication relevée en fin, pas une preuve de source figée.
Bloquants : capture/transport/persistance manquants aux pins relus, aucun pin
composé qualifié ; SCP sans utilisateur reste à Recherche. Archi garde le
suiveur/stockage/lien d'exécution, ED carte/projection, Recherche producteur
canonique/résolution. [Revue12](../../rag3weaver-archi/04-12-2026/12-contrat-identite-du-lancement-pour-la-carte.md).
Aucun changement runtime, composition, test ou file dans cette revue.
