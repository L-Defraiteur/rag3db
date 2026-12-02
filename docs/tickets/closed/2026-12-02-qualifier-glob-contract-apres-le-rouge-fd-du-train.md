# Qualifier glob-contract après le rouge FD du train

- **État** : fait 7303318159677ddb9bf196b99d2528b15797f8d0 (PR1183 fusionnée ; suivi du lot glob terminé, défaut FD partagé toujours ouvert)
- **Famille** : produit
- **Gravité** : blocage de la qualification du lot glob, épuisement de descripteurs dans la lib
- **Atteignable en service** : non pour les fixtures concernées ; contrat glob destiné aux outils de code
- **Touche rag3weaver** : oui, glob et qualification daemon_host/worktrees
- **Pour** : codeparsers pour le lot ; archi pour le défaut FD déjà suivi
- **Signalé par** : Lucie, train glob-contract+ed-daily-cap du2décembre2026

## Lot et preuves figées

Le suivi régularise le lot glob-contract du rapport codeparsers01 du2décembre.
Tête source inchangée :abb37422d695e9f2d6ce5d9b89fe2dbad5857740,
branche codeparsers/glob-contract, worktree tablette02-12-2026-glob.
Les185 témoins de qualification d'auteur sont annoncés dans le commit du lot ;
le présent diagnostic ne les rejoue pas et ne promeut pas ce vert en passe globale.

Train rouge :9b664f2792fd3fbc3037922aa5849ff575c2b77d, sur6f6bb0c93f,
branches glob-contract + ed-daily-cap (tête ED1c2cb02c9b08d281edf46653484667496807aaa7).
Journal PC :
~/.cache/rag3weaver-build/pusher-20261202-223858-548-glob-contract+1/lib.log.
SHA256 :6d9e6bd8f9acfc4a95d9f0120947930587b5f70b0e14912b188f5c2862eb6146.
Lib3518PASS/4FAIL/146ignored,283.42s ; rc de lib101, passe1. Les146 ignorés
ne comptent pas comme réussites. Lib moteur2589c50f6b épinglée, pic de passe
12739686400octets selon log du pousseur.

Le propre témoin glob_reads_the_worktree_of_a_view_uncommitted_files_included
est vert (ligne2096) ; le témoin ED
an_agents_call_over_the_daily_cap_is_refused_and_the_next_day_starts_again
est vert (ligne4054). Cela ne rend pas le train vert et n'attribue pas sa cause.

## Les quatre échecs et leur chaîne observée

Tous sous daemon_host::worktrees::tests :

| Témoin | Première erreur FD dans sa sortie, puis assertion |
|---|---|
| chunks_refused_by_the_service_are_caught_up_on_open | CSV DEFINED_IN refusé « Too many open files », lignes4166–4175 ; unwrap sur base à rouvrir ;303 dérivations non drainées signalées au Drop |
| a_worktree_whose_first_index_was_cut_resumes_it | Lockfile Lucivy errno24, ligne4198 ; index non fini60s à4201–4202 ; retour génération1 impossible signalé dans la même chaîne |
| a_first_call_does_not_wait_for_a_debt_of_vectors | CSV ScopeContent_CHUNKED_FROM refusé, ligne4216 ; plein texte non prêt120s à4219–4220 |
| owed_vectors_are_caught_up_on_open_when_the_manifest_declares_it | lecteurs meta.json errno24 puis CSV ScopeContent_CHUNKED_FROM, lignes4233–4244 ; plein texte non prêt120s |

Ce sont des refus d'ouverture de fichiers, suivis de réouvertures/refus/attentes
d'index. Le journal ne montre aucune assertion de motif glob ni de plafond ED
parmi ces quatre échecs. Aucun compteur de FD ni RLIMIT_NOFILE du processus
2605074 n'a été conservé dans ces extraits ; pas de nouvelle mesure inventée.

## Rattachement au défaut FD existant et à Archi

[Ticket FD existant, sur la branche des poignées non atterrie](https://github.com/L-Defraiteur/rag3db/blob/8cc3d8d365552536405fb5fee767b13ed513c0d7/docs/tickets/2026-12-02-les-temoins-d-equipier-laissent-leurs-bases-ouvertes.md).
Il nomme déjà trois des quatre victimes et le refus des CSV COPY sous /dev/shm.
Sa mesure antérieure478FD/241fichiers effacés sous limite700 appartient à cette
ancienne expérience, pas au nouveau train. Cause alors établie : hôtes de
fixtures tenus après fin de témoin sans shutdown.

[Ticket de reprise Archi et qualification du correctif](https://github.com/L-Defraiteur/rag3db/blob/4e634b1a2e39050a492414b7e1f0bc14ae8b84c6/docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md).
Le lot witness-hosts-close-2 est encore en file. Sa tête4e634b1a2e n'est pas
ancêtre de9b664f2792 (merge-base --is-ancestor rc1). Dans le helper réel
src/daemon_host/chat_qui_code.rs::hote, le train rouge n'a pas closes_with_its_witness ;
la branche Archi le porte. Signatures concordantes avec le FD connu ; hypothèse
fortement étayée, pas de preuve que cette fuite soit l'unique contributeur du train.
Le présent ticket suit la qualification de glob ; le défaut FD reste chez son porteur.

## Suivi autorisé, sans nouveau calcul

Le pousseur a engagé la bissection22:52:07 ; glob seul est reposé sur
e957a6a2948f132a6e074eca54dc557ef10056b3 à22:52:11. Lire ses journaux et le
verdict officiel, puis la suite du traitement ED. Ne pas inférer un verdict
final d'un lib.log encore en cours ou d'un seul témoin vert.

Pas de redépôt, rebase, rejeu manuel, relâchement de limite FD/délai, augmentation
d'ulimit, interruption d'un processus ou modification de file. Sources glob,
ED, Archi et poignées préservées. Preuve transmise à ED et Archi avec ce ticket.

Archives PC : ~/.cache/codeparsers-notes/glob-fd-20261202/train-9b664/ :
lib.log, resume.log, check_features.log, events.tsv et manifest.json SHA256.
Le verdict de bissection devra être ajouté après sa fin, pas anticipé.

## Critères de fin

Verdict du lot glob et atterrissage réellement vérifiés, ou retour rouge
classifié sur ses traces avec suivi restant explicite. Le classement du défaut
FD et la fermeture du ticket Archi restent conditionnés par leur propre
qualification/intégration. Un vert isolé de glob ne ferme ni le défaut FD ni ED.

## Apport de la lecture de source et premier résultat de bissection

Le propre témoin glob sous vue utilise aussi le chemin de fixture concerné :
view_glob_tests::glob_reads_the_worktree_of_a_view_uncommitted_files_included
→ atelier_fichiers::tests::atelier/atelier_avec_configuration → chat_qui_code::hote.
Atelier n'a pas de Drop de fermeture dans ce train ; le témoin ferme sa vue,
pas son hôte. Le correctif commun Archi dans hote couvre donc aussi cette fixture.
Aucun solde net de FD de ce test n'a été mesuré ici : ne pas attribuer un nombre
de fuites au seul glob, ni l'exonérer sur le vert de son assertion fonctionnelle.
Le nouveau témoin daily_cap lu en source ne construit pas de DaemonHost ; il
exerce Ledger sur ses répertoires temporaires.

Bissection automatique e957a6a2948f132a6e074eca54dc557ef10056b3 : lib terminée
3521PASS/0FAIL/146ignored en235.23s. Check_features9/9 terminé ; étape navigateur
encore en cours au relevé. C'est un résultat de lib, PAS encore le verdict final
du lot, ni une correction du FD historique. ED a accusé réception du premier
apport et conserve la distinction témoin daily_cap vert / train non qualifié.

Le classement d'un retour rouge ne ferme pas ce suivi : si le lot reste en file
ou attend le correctif commun, conserver son action ouverte jusqu'à intégration
ou transfert explicitement accepté. Aucun dépôt documentaire dans la file n'a
été effectué dans cette intervention, conformément à la consigne de ne pas la modifier.


## Verdict définitif du lot glob, observé sans intervention

Le journal du pousseur donne23:07:04 : glob-contract seul VERT(rc0),
pic14714118144octets. PR1183 ouverte23:07:53, gardePOUSSE23:08:00,
poussé23:08:02 sur7303318159677ddb9bf196b99d2528b15797f8d0.
GitHub confirme PR1183 MERGED, mergedAt2026-12-02T22:07:58Z, même mergeCommit.
Après fetch, ce commit est ancêtre d'origin/master (rc0). landed.tsv porte
la sourceabb37422d695e9f2d6ce5d9b89fe2dbad5857740 et ce commit poussé.
Le lot glob n'est plus dans queue.tsv ; ED y est encore au relevé.

La passe isolée est terminée : lib3521PASS/0FAIL/146ignored235.23s,
check_features9/9, suite navigateur et reste de passe VERT selon resume.log et
verdict officiel. Les146 ignorés restent distincts des réussites. Le train
combiné reste ROUGE101 avec ses quatre premières causes conservées ; il n'est
pas requalifié rétrospectivement par ce vert.

Archives PC : ~/.cache/codeparsers-notes/glob-fd-20261202/ :
train-9b664/ (rouge initial), bisect-e957-lib/ (capture intermédiaire lib),
glob-landed-730331/ (lib/resume/check_features/navigateur/e2e_code/e2e_lectures/
temoins/preuve, pr.json, events.tsv et manifest.json SHA256).
Lib isolée SHA25612a9f48cd8acf7c8a7214538249ca1c596a9c7978c0ef546f3d10dce214d4e15 ;
resume SHA256aaff48995f7cd8ed99f859845667f38f26af35b471ea40b8ce6e2af3dd595896.

ED a reçu les preuves initiales et la lecture du chemin de fixture commun ;
le verdict d'atterrissage et les dernières réserves lui sont transmis ensuite.
Ce suivi de qualification glob est terminé. **Le ticket FD existant et le ticket
Archi ne sont pas fermés** : leurs signatures concordantes ne démontrent ni
correction effective dans ce train ni causalité exclusive de ED. La disposition
ED et les déductions/rejeux du pousseur restent ceux de son automate ; aucun
nouveau calcul ni changement de file par cette session. Les branches glob,
ED, Archi et poignées restent inchangées. Ce dossier documentaire est seulement
poussé sur sa branche, sans enqueue, conformément à la consigne de ne pas toucher
la file. Aucun correctif FD dupliqué ou injecté dans un lot déjà déposé.

### Disposition ED publiée après l'atterrissage de glob

À23:10:42, le pousseur inscrit pour ed-daily-cap : « reste en file — rouge
instable dans le train glob-contract+1, vert seul ×3 », avec les quatre noms
worktrees ci-dessus. À23:10:49, il reprend ED dans un train de deux.
C'est la classification de son automate, pas la preuve que le défaut FD a
cessé d'exister. Aucun verdict exclusif de culpabilité ED n'est retenu ici.
La première cause errno24 et les bruts du train rouge sont conservés ; la
nouvelle passe ED reste son traitement automatique, sans intervention de CP.
