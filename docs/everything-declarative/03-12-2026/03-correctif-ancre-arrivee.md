# Ancre : arrivée du message, navigation et ressources possédées

Suite autorisée du [diagnostic](02-diagnostic-ancre-fil.md), coordonnée avec
Archi : aucun verrou Thread/useAnchor/TaskThread, déclaration mod réservée ED.
Branche/WT isolés cx-ed-anchor-arrival-r1 surd4a3b27e25 ; L1 reste3fc49f327a
et Usage séparés. Pas de rejeu manuel du train, pas de modification de file.
L'occurrence03:45:42 du train8808 reste archivée (18 fichiers + manifeste).

## Rouge avant correctif

Témoins publiés87c17f82e3 avant exécution. Premier profil omettait token-count :
fixture granite-278m refuse avant navigateur. Cause/rouge conservés ; seul le
profil a été corrigé, pas le gabarit. Source2edb1e590c produit identique :
0/3/0 en32,16s, vrais Chrome/serveur/HTTP mailbox et contenu natif.

La réponse du fil est retenue jusqu'à la première recherche infructueuse du
hook ; le témoin n'utilise pas getElementById pour déclencher sa propre attente.
L'observation est passive : elle ne crée ni message ni attribut data-lit.
Échecs : message tardif jamais lit ; ancienne cible encore lit après hashchange ;
timer2500ms encore présent après démontage. Ce n'est pas une sonde CPU simulée.

## Primitive partagée

useAnchor garde sa signature. Recherche immédiate ; si l'id manque, observation
childList et changements d'id, jusqu'au montage réel. Dès la cible trouvée,
déconnexion et scroll/surbrillance2500ms (durée conservée). Un numéro de
génération invalide les callbacks d'un ancien hash ; ancienne marque et timer
annulés lors de navigation. hashchange/popstate suivis ; le changement de
chemin/query redémarre l'effet après le commit React si la vue est réutilisée.
Cleanup enlève observer, listeners, timer et marque. Pas de polling ni délai
initial augmenté. TaskThread et les autres consommateurs ne sont pas modifiés.

Le bundle rebâti/contrôlé à luciepc ne change que app.js et bundle.json ;
CSS et worker ont les mêmes octets. L'instrumentation des témoins laisse les
timers ordinaires intacts et mesure seulement les expirations2500ms ; aucun
contenu HTTP n'est substitué. Nettoyage serveur/Chrome même après panic,
garde FD intégrée préservée. La déclaration ajoutée est hive_anchor_tests seule.

## Qualification à produire sur la tête bundle exacte

Sous poste CPU32GiB/j8, target dédié target-ed-anchor-arrival réutilisé entre
rouge/vert, même SDK2589c50f complet du magasin, jamais rebâti. Profil témoin
rag3db-native,code,daemon,navigateur,token-count (pas de provider/service réel).
Quatre SHA SDK avant/après ; source propre, RAG3WEAVER_EXIGER_NAVIGATEUR=1.

- trois nouveaux témoins : arrivée tardive ; cible présente et navigation
  hash/interne ; cleanup après démontage et insertion/navigation ultérieures ;
- historique a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction,
  jusqu'à envoi effectif/relecture du texte sans reload ;
- historique a_card_tied_to_a_thread_shows_its_shortcut_and_it_leads_there ;
- bundle --check puis check_features exact (nombre déclaré, actuellement9).

Outer2400s et premier refus stoppe la recette ; logs neufs
journaux-ed/anchor-arrival-20261203-green. Aucun résultat anticipé dans cette
page, aucune attestation recyclée après un changement de tête. Ticket ouvert
jusqu'à qualification et décision d'intégration distincte ; pas de dépôt en
file autorisé par le présent mandat. Le nouveau diagnostic ownership/TLS
conduit par Archi reste indépendant, aucun de ses helpers n'est repris ici.

## Qualification auteur acquise — source figée

Tête EXACTE66efd990ed14e230e374a9b189070d57d445e54e,
branche cx-ed-anchor-arrival-r1, propre aux deux postes. Les preuves sont
publiées sur branche séparée cx-ed-anchor-arrival-proofs-r1 ; au pin documentaire 3671655d7d, les deux seuls
changements de cette dernière sont des documents, pas une nouvelle source
produit qualifiée. Aucun dépôt, PR ou intégration n'est déduit de ces preuves.

| Étape | Verdict réel |
| --- | --- |
| Nouveau module hive_anchor_tests | 3/0/0, 11,64s : arrivée tardive ; cible présente/hash/popstate ; cleanup présent et pending après démontage. |
| Historique fil/mailbox/envoi | 1/0/0, 10,80s ; ancienne assertion lit observée puis instruction réellement envoyée/relue sans reload. |
| Historique raccourci de carte | 1/0/0, 8,25s ; parcours réel jusqu'au fil. |
| Bundle --check | VERT, octets cohérents ; CSS et worker inchangés. |
| check_features | VERT9/9, chaque jeu de la source vérifié par son nom ; tête66/arbre propre. |
| SDK | Quatre SHA identiques avant/après ; SDK du magasin2589c50f complet inchangé. |

Cinq fonctions navigateur distinctes, aucun ignoré ; pas une lib/NAV entière.
Ordre réel capturé en ms dans la page : recherche absente53,10 ; réponse
libérée1338,80 ; message monté1358,20 ; lit1358,30. Les assertions portent
sur cet ordre causal et le vrai attribut, sans fabriquer le rendu. Le contrôle
observe le véritable DOM ; les deux cas de cleanup injectent un élément témoin
pour vérifier l'absence de réaction après changement de cible/démontage, pas
pour simuler un message métier réussi.

Portée CPU32GiB/j8/timeout2400s terminée rc0 ; aucun processus correspondant
au WT/target par exe/cwd lors du scan final. Ce scan limité n'atteste pas
l'absence GPU ni les FD ni une sécurité de reprise future du target. Aucun
provider/service/hôte partagé lancé ou modifié. Les assets du compteur sont
ceux de la fixture ; l'embarquement absent n'est pas présenté comme qualifié.

58 pièces référencées + reçu, réhachés et tailles comparées PC/local zéro écart.
Paquet PC journaux-ed/anchor-arrival-20261203-proofs/qualification.json,
SHA2565257e0b559b7b28ec3cc04f6391da8478e87599d5dc7c02c79a668416b623323.
Copie portable anchor-arrival-20261203-proofs-local ; sources exactes, scope.diff,
occurrence03:45:42, refus du profil incomplet, rouge causal et verts conservés.
Les anciens rouges des trains et de la sonde ne sont jamais remplacés.

## Reprendre / intégration distincte

Source66 reste immuable, WT local rag3db-cx-ed-anchor-arrival-r1 et PC
ed/03-12-2026-anchor-arrival, target-ed-anchor-arrival conservé. Pas de processus
de qualification actif. Rapport/preuves sur branche cx-ed-anchor-arrival-proofs-r1.
La file n'a pas été modifiée : Lucie l'interdit dans ce mandat. Ne pas déposer
la tête documentaire comme si elle avait l'attestation66 ; une tête qui change
réclame sa propre qualification selon procédure. Aucun rejeu manuel M1/S3/CP.

Archi conserve le chantier ownership/TLS et ses helpers ; à une future repose,
préserver ce patch et la déclaration module ancre (seul delta daemon_host.rs ici).
Le déblocage réel des lots rendus demandera l'intégration effective de l'ancre,
puis leur qualification sur parent compatible selon orchestration. Les cinq
verts auteur ne requalifient ni Secret Fields ni les poignées ni les autres
refus de carte d'accord/worker. L1 reste3fc49f327a, en attente Usage, séparé.
