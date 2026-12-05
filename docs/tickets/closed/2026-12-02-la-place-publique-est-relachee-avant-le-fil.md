# Garder la place d'une requête publique entre réception et fin du traitement

- **État** : corrigé le 5 décembre 2026 par le lot `t0w3r-2-public-place` (branche `t0w3r-2/05-12-2026-public-place`)
- **Famille** : produit
- **Gravité** : borne de concurrence contournable par une course
- **Atteignable en service** : non pour le site, aucune mise en ligne autorisée
- **Touche rag3weaver** : oui (`DaemonServer`, `PublicEntry::try_enter`)
- **Pour** : t0w3r-2
- **Signalé par** : t0w3r-2, inspection du raccordement S3

## Constat et preuve

Dans `daemon_host.rs`, le fil de réception fait `p.try_enter().is_none()` : la garde obtenue est immédiatement
lâchée. Le fil de traitement reprend ensuite une place avec `and_then(|p| p.try_enter())`, mais sert la requête
même si cette seconde acquisition rend `None`. Plusieurs réceptions peuvent passer pendant ce trou et dépasser
`MAX_IN_FLIGHT`. Lecture sur la base de S3 `93c2de439c`, issue du lot S2.

## Travail attendu

Réserver une seule fois à la réception, transporter une garde possédée dans le fil et la garder jusqu'à la fin.
Écrire un témoin déterministe qui retient les traitements entre réservation et exécution : au plus la borne
entre, les autres reçoivent 503 sans fil de traitement. Ne pas augmenter la borne ni compter les workers locaux
comme une garantie équivalente.

## Pour le fermer

Témoin rouge puis vert, preuve de libération sur réponse, échec de création du fil et arrêt de l'hôte ; lot
fusionné par le pousseur. Ne pas déployer l'entrée publique avant correction de cette borne.

## Correctif (5 décembre 2026, t0w3r-2)

- `PublicEntry::reserve(self: &Arc<Self>) -> Option<Place>` : la place est prise **une seule fois**, à la réception,
  et `Place` est possédée (elle tient un `Arc` de l'entrée) ; le fil de traitement la reçoit par `move` et la garde
  jusqu'à la fin de `serve`, puis son `drop` la rend. L'ancienne paire `try_enter`/`InFlight`, empruntée, est retirée.
- Plus de prise et de relâche immédiate dans le fil de réception, plus de seconde prise dans le fil de traitement :
  une requête sans place reçoit 503 tout de suite, sans fil.
- **Échec de création du fil** : la `Place` est dans la fermeture passée à `spawn` ; si `spawn` échoue, la fermeture
  est rendue détruite, et la place avec elle (par construction, sans témoin dédié : forcer l'échec de `spawn` demande
  d'épuiser les fils du processus).
- **Arrêt de l'hôte** : une requête en cours garde sa place jusqu'à la fin de son fil ; rien d'autre ne la retient.
- La borne se déclare dans la table (`max_in_flight`, 32 par défaut), ce qui permet le témoin ; elle n'est pas
  augmentée.

**Témoin** : `daemon_host::public_entry_tests::a_burst_of_public_requests_gets_no_more_places_than_declared` (suite `lib`).
Deux places, huit requêtes lancées ensemble sur une route de témoin qui tient sa place 1,2 s (`/public/__hold`,
compilée sous `cfg(test)` seulement) : six doivent être refusées en 503 tout de suite, puis, les deux requêtes tenues
répondues, deux nouvelles requêtes passent (la place est rendue). **Rouge** sur l'ancien câblage, trois fois sur trois :
1, 2 et 2 refus au lieu de 6. **Vert** après le correctif, huit fois sur huit ; les onze témoins de l'entrée publique
passent. Un premier essai de témoin, qui tenait les requêtes par un corps annoncé et jamais envoyé, ne prouvait rien :
tiny_http lit le corps annoncé avant d'envoyer le 503, si bien que les requêtes refusées restaient elles aussi pendantes.

**Copie sur la branche de S3** : ce ticket est né sur `t0w3r-2/03-12-2026-accounts-r3`, sous
`docs/luciformresearch-site/tickets/`. Il vit désormais, fermé, ici ; S3, à sa repose, retire sa copie ouverte (un
même nom de fichier ne vit qu'à un endroit, et `check_tickets` le refuse sinon).
