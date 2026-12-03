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
