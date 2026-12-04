# Films accessibles ; liste et filtre cohérents après relecture du stock

PC exclusivement. Source **b636a597cc**, même branche/worktree visiteur Banc.
Rouge du juge **avant correctif**, puis témoin natif **1/0/0,47,86s**,
validation-tws_dmkmVERT. Aucun scénario Vertex, service public, stock réel,
déploiement ou mise en file. Anciens films/verdicts intacts.

## Film31 copié sans écrasement

PrincipalPC :
`/home/lucied/git_workspaces/rag3db/démos/2026-12-04/11-concession-scripte-recherche-filtre-fiche-prix-recharge-1080p.webm`.
SHA256 **fad745df5d9026fc321ae341dc6d68a1e30ffe560c8ece248b65982c45d8fd35**,
identique à l'original des preuves31. Nom11 disponible, écriture exclusive xb,
aucun écrasement. git check-ignore-v confirme .git/info/exclude ligne8 /démos/.
Aucun commit ou changement de branche dans le principal. Reçu de copie et sortie
check-ignore sous banc-list-coherence-red-20261204. Film31 reste une preuve
historique où la liste est périmée ; il n'est pas remplacé par le correctif.

## Juge avant correctif — vrai contre-exemple conservé

Sourceae4f7d2d4c, concession_view_coherence.py exécuté hors ligne sur les reçus31
conservés, pas de nouveau parcours pour fabriquer le rouge. Il lit la recherche
réelle, la référence modifiée et son prix depuis la relecture du stock, le filtre
actif depuis les arguments HTTP réellement joués, puis l'état visible.

Résultat **ROUGE,rc1** : fiche correcte, mais refsvisibles/prixliste incorrects.
Au prix relu12345, la référence modifiée ne satisfait plus le filtrelt12000 ;
la liste contenait encore VO-00001/11300 en plus de VO-00022/9400. Le juge
n'envoie ni prix ni ID au produit. Il est borné au changement unique contrôlé
après la fin des agents, pas à une connaissance de mutations tierces inconnues.

## Correctif du double et vrai parcours

Seule la vue livrée par les outils des agents scriptés change : le bouton
Recharger relit la fiche puis redemande le filtre actif **au même backend**,
attend sa fin, et recalcule la liste depuis les vrais records reçus. Aucun prix
réécrit localement, aucun nouveau droit ou registre. En absence de filtre prix,
la branche prévoit une nouvelle recherche ; cette branche n'est pas qualifiée
par le présent cas où le filtre est actif.

Nativeb636, **1/0/0,47,86s**. Backend créé **atelier-vo/9624db8b1392**, vue et
manifestes livrés/relectures du même scénario, jugeAPI6verts. Navigateur neuf
local127.0.0.1:35089, recherche inchangée→filtrelt12000→fiche de la référence
retournée. Mutation TEST du stock jetable11300→12345, relecture indépendante
avant rafraîchissement. Puis la fiche affiche12345 et la liste filtrée ne contient
plus cette référence : **seule VO-00022/9400 reste visible**.

Juge de cohérence **5/5 verts**, même juge que le rouge. Rapprochement indépendant
supplémentaire : prix initial au CSV, ensemble final des8records renvoyés par le
filtre backend égal au CSV moins la référence modifiée, cinq requêtes HTTP200
(search/filter/card/card/filter), identité du backend et fermeture concordantes.
Un appel filtre supplémentaire après relecture est utile : il matérialise
l'état courant du stock au lieu de conserver la liste historique. Aucun parcours
métier ou filtre reconstruit par le juge dans l'UI.

## Images, film corrigé et fermeture

Export **1920×1080,25fps,18,84s**, image finale inspectée native : liste ne montre
que VO-00022/9400, fiche sélectionnée VO-00001/12345. Environ3s page/recherche/
filtre/ficheinitiale/fichemodifiée. Durée distincte du temps47,86s du test.
Le modèle reste doublé ; pas de preuve de succès DeepSeek ou recherche sémantique
libre (BM25). La fiche JSON brute et la politique publique générale restent hors
qualification ; une fiche sélectionnée peut rester ouverte hors filtre tandis
que la liste respecte le filtre. Pas de rechargement complet de page ou live
refresh automatique revendiqué.

Copie additionnelle ignorée, sans remplacement du11 :
`/home/lucied/git_workspaces/rag3db/démos/2026-12-04/12-concession-scripte-liste-filtre-coherents-apres-stock-1080p.webm`.
SHA256 **dfae1c597957c45521725cd0023ed2e3c247f04aeb98be055ddf2fa190490aa8**,
source/destination égales, gitcheck-ignore confirmé. Film d'origine et toutes les
images restent dans les preuves PC. Arrêt texte200/join/shutdownuniqueOk, sans
panique ni réouverture ; port35089 fermé après contrôle.

## Pièces et état du ticket

PC banc-list-coherence-red-20261204 : juge sur31, verdictROUGE/log/rc, copie11 et
check-ignore ;6pièces,manifest3a4cda65d997fe8b4d2e6116a1dd5611923d85f7f4e65076e869fed02ff58539.
PC banc-list-coherence-native-20261204 : verdict.json, visitor-coherence-verdict,
transcript/outils, stockavant/après, toutes réponses HTTP, film/images, fermeture,
export et copie12 ;292pièces,manifest60879d651328b6bf458c5427a9d594f7a62237ebd7e09fca1030dddecb2bc76c.
RegistreSHA inchangé
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Défaut31 de liste périmée corrigé **dans la vue scriptée de ce témoin** ; pas de
vert global/F9/intégration inféré. Ticket site ouvert pour les autres limites.
