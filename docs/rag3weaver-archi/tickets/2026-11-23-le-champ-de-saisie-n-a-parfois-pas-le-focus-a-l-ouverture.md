# Le champ de saisie n'a parfois pas le focus à l'ouverture d'un dossier

- **État** : ouvert, le 23 novembre 2026
- **Famille** : produit
- **Gravité** : basse : un témoin navigateur qui rougit parfois ; à l'ouverture d'un dossier, le focus reste sur la page au lieu du champ de saisie, et l'utilisatrice doit cliquer avant d'écrire
- **Atteignable en service** : à voir (le même ordre d'événements qu'au témoin)
- **Touche rag3weaver** : oui (`src/daemon_host/open_folder_chat_tests.rs`, la page du chat de l'IDE)
- **Pour** : recherche (l'IDE)
- **Signalé par** : archi, passe du lot `voice` à luciepc, le 23 novembre 2026

## Ce qui s'est passé

`daemon_host::open_folder_chat_tests::opening_a_folder_lands_on_its_chat_with_a_welcome` a rougi une fois, à
`src/daemon_host/open_folder_chat_tests.rs:40` :

> the agent is ready: the input has the focus — left: "BODY", right: "TEXTAREA"

Passe sur la tête 974dc04698 (lot `voice`, qui ne change que des textes d'invite de l'agent) : 72 témoins navigateur
verts, celui-là rouge.

## Les rejeux

La série entière des 73 témoins navigateur (`scripts/temoins_navigateur.sh`), à luciepc, juste après :

| tête | essai 1 | essai 2 |
|---|---|---|
| 974dc04698 | 73/73 | 73/73 |
| master 643fca10e8 | 73/73 | 73/73 |

Aucun rouge reproduit en quatre passages.

## À faire

Lire si le focus est donné avant que le champ existe (rendu différé) ou repris par un autre élément ; et si le témoin
attend l'événement (le champ posé et focalisé) plutôt qu'un instant.

## Une cause lue, écartée par la mesure (23 novembre 2026, soir)

La cause lue dans `ui/ide/src/views/Chat.tsx` (l'effet `if (chat?.on) input.current?.focus()` sur `[chat?.on]` ne se
rejoue pas quand le chat est prêt avant que le champ soit monté) a été forcée par un témoin,
`the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted` (même fichier). Le premier `/ide/etat` y est
rendu sans le dépôt, et le second arrive une seconde plus tard. Le témoin relève les instants dans la page :

| essai | chat prêt (ms) | champ inséré (ms) | désactivé à l'insertion | focus |
|---|---|---|---|---|
| 1 | 90 | 1 096 | non | `#message` |
| 2 | 130 | 1 096 | non | `#message` |
| 3 | 88 | 1 088 | non | `#message` |

Un champ inséré pendant que le chat est prêt n'est pas désactivé, et `autoFocus` le focalise. Cet ordre ne perd donc pas
le focus. La cause est ailleurs : un remontage désactivé (`chat.on` qui repasse à faux pendant une relecture), ou un
autre élément qui prend le focus. Les deux témoins du focus disent maintenant, quand ils rougissent, les requêtes avec
leurs instants, l'élément focalisé avec son chemin et l'état du champ. Le prochain rouge départagera.

## Nouveau rouge du 3 décembre — passage Money, avant l'assertion de focus

Porteur du diagnostic UI : recherche, avec ED pour le chemin d'état/flux de
l'IDE. Trace relevée par G à la demande de Lucie ; aucun rejeu manuel.
Le lot produit Money reste figé sur `a29913e91c87ef7ea6668f29943c551653121c17`.
La composition M1/Money est un autre sujet, repris séparément par mémoire.

### Trace exacte du pousseur (heures du journal PC)

- 02:01:44 : Money seul reposé sur `1b6f2a1677bcfb9aebdde42be1896f3c3b7bec93`,
  tête jouée `d56ac8b15e2e3f7d0c30fd1ea58b9f7af9a3a86c`.
- 02:16:32 : passe `pusher-20261203-020139-186-money-field-20261202`
  ROUGE navigateur, 115 passés, 1 échec, 0 ignoré ; pic 22 199 078 912 octets.
  Les six témoins Money, code_sync27, code36, lectures30 et features9/9 ont passé.
  La lib annonce3545 passés/147 ignorés : ces ignorés ne sont pas qualifiés.
- 02:17:36 : le pousseur constate le même test vert seul×3 (chaque relance :
  1 passé, 0 échec/ignoré, 2.52s) et garde Money en file pour une seconde passe.
- 02:17:45–53 : deuxième passe automatique en train avec search-in-files,
  tête composée `0c441ea2a19b55b2074f763ae6a5e62ffcedee69` sur la même base.
  Aucun résultat de cette seconde passe n'est déduit des trois relances.

### Ce que dit réellement navigateur.log

Test `daemon_host::open_folder_chat_tests::the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted`,
attente levée dans `src/daemon_host/navigateur.rs:655`, avant l'assertion finale
sur document.activeElement du témoin :

> the input mounted, the chat ready : « !!document.querySelector('#message') && !document.querySelector('#message').disabled » jamais vraie en 20 s (20 s de calme)

La vue est `conversation inconnue : 2d3c9f8d64a5`, en_vol=[], erreurs=[].
Le document est complete. Ressources relevées : `/ide/etat` à35ms/durée24ms,
`/ide/chat?backend=2d3c9f8d64a5` à61ms puis20043ms (HTTP200). Le relevé ne
montre qu'une lecture d'état, donc pas de seconde réponse d'état ramenant le
backend masqué par l'instrumentation. Il ne contient pas les corps des deux
réponses chat : HTTP200 ne prouve pas leur champ on.

Le témoin remplace volontairement backends par[] au premier `/ide/etat` et
retarde la deuxième lecture d'une seconde. Il suppose cette deuxième lecture,
mais ne la déclenche pas dans l'interception. `Chat.tsx` sélectionne le backend
par state.backends.find, puis rend « conversation inconnue » si absent. Cette
trace situe le blocage avant le montage du champ ; elle ne prouve pas une perte
de focus d'un champ monté. Piste à départager avec le propriétaire UI : comment
la seconde lecture est-elle déclenchée et appliquée dans le chemin événementiel,
et quelles transitions expliquent les trois verts isolés ? Pas de polling ni
sleep ajouté pour masquer le défaut, pas de correction produit engagée par G.

Aucune modification de UI/bundle/témoin navigateur dans le diff propre de Money.
Cela ne suffit pas à exclure un effet indirect ; aucune causalité Money n'est
établie par le journal. Ce rouge ne doit être ni rebaptisé défaut Money ni effacé
par les trois verts isolés. Le ticket reste ouvert pour le diagnostic UI.

### Preuves conservées

Sur luciepc sous `~/.cache/rag3weaver-build/` :
`pusher-20261203-020139-186-money-field-20261202/{navigateur.log,resume.log}`,
`pusher-20261203-020139-186-money-field-20261202-relance-{1,2,3}/{relance.log,resume.log}`.
Validation rouge : `validations/validation-tu9tftgc`.

- navigateur.log SHA256 : `14af0634605cf91b93c70a3c4d383047d8fd44138eda9b1e4b8293542e529cf1`
- resume.log SHA256 : `ba78988ed36a03c2b063f5c3a73eb1e2febb53c8701de10448290f5410755212`

La trace n'autorise aucun rejeu manuel ni changement du lot Money en cours de
passe. Mémoire peut demander son pin à G pour M1 ; ne pas mêler les deux causes.

Copie privée supplémentaire vérifiée des huit journaux (navigateur/resume puis
relance/resume×3) : `~/.cache/rag3weaver-build/G-money-ui-20261203-021632-01/`,
SHA256SUMS tous concordants. Les preuves du pousseur restent intactes.

Lecture statique complémentaire : `ui/ide/src/main.tsx` appelle reloadState au
montage (215) et quand openFlux annonce ouvert (221) ; onEtat hote peut également
appliquer un état sans nouvelle requête HTTP. La trace page ne relève pas le
statut du SharedWorker ni les événements d'état : absence de seconde lecture
HTTP n'est donc pas preuve d'absence de tout événement d'état. Recherche et ED
ont reçu le lien de ce ticket pour recouper ces chemins, en lecture seule et
sans nouveau test. La divergence de montage est constatée ; son mécanisme
complet n'est pas encore établi par ces seules observations.

### Recoupement RO avec recherche, propriétaire du témoin

Recherche a relu la tête exacte d56ac8b15e et rehashé les deux bruts (14af/ba789),
concordants. Constat confirmé : précondition de montage manquante, pas assertion
de focus perdue. Porteur du témoin : recherche ; ED en appui sur App/main/host/worker.
La perte rare de focus observée le23novembre n'est pas assimilée au non-montage
constaté le3décembre.

Nuance discriminante de recherche : le second chat à20043ms peut suivre un
statut de flux ouvert, qui lance reloadChat ET reloadState. L'interception k2
peut alors être encore sous sa temporisation1s, AVANT l'appel fetch et donc
avant toute ressource HTTP/en_vol visible au moment du constat. Un seul
/ide/etat relevé ne prouve donc PAS que k2 n'a jamais été invoqué. Les bruts
ne capturent ni compteur de l'interception avant await, ni statut du flux,
ni corps chat ; la cause fine demeure NON ÉTABLIE, et Money non incriminé.

Prochaine preuve à concevoir par recherche avec ED : ordre explicite
chat.on constaté → délivrance du second état → champ monté → focus, en relevant
les transitions discriminantes. Pas de polling ni sommeil correctif, et aucun
run/build/rejeu manuel demandé par cette trace. Les trois verts automatiques
ne réparent pas le journal rouge ; la seconde passe automatique reste seule
responsable de son propre résultat.

ED confirme sur d56 versus sa base1b6f que UI et bundle sont inchangés.
reloadState réussi avec backends[] n'arme aucun retry (seul catch le fait),
et onEtat peut remplacer l'état sans ordre garanti avec fetch. ED rejoint la
nuance de recherche sur k2 sous await et le manque de relevés discriminants.
Aucun correctif UI ni rejeu n'a été exécuté par les deux propriétaires consultés.
