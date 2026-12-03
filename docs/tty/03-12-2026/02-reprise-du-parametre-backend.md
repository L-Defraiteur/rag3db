# A2 rendu : composition documentaire et qualification de la reprise

## Reprendre

Lucie autorise la reprise après rendu officiel de `created-backend-param-2`
à04:51:18, pour conflit du README, sans assertion rouge de test. L'absence du
lot dans queue.tsv et sa tête3c8639b425 dans returned.tsv sont vérifiées sur
luciepc. Parent `ed-create-backend-files-2` acquis dans landed.tsv : PR1226,
36ed0f29ccce2079d9eb98d6cb44509393a1c2b9, base de cette composition.

Ticket réutilisé :
`docs/tty/tickets/2026-12-02-reposer-le-parametre-des-backends-crees-sur-le-parent-fichiers.md`,
présent et mis à jour dans la nouvelle source avant qualification.

## Sources conservées et tête destinée au dépôt

- A2 historique : `cx-created-backend-param-2`,3c8639b42591142d32fd775dc8047f8ef609e5d4, inchangé.
- Préparation3 conservée : f8fddcdeb45b5b2e1a24ea40823584aff49704a5.
  Sa fusion Git n'est pas déposée : le pousseur sélectionne les commits sans
  fusion, et aurait rejoué les anciens commits conflictuels. Qualification
  observée de cette préparation : six tests ciblés verts, e2e_tty2+7 verts,
  CHECK_FEATURES VERT9/9. Aucun résultat n'est réattribué à la tête4.
- Source composée définitive : **cx-created-backend-param-4**,
  **ace502408e9fcd08cdc71e66796f7e5e3f38c11b**, un commit normal sur36ed.
  Code, assertions et contenu du README identiques à la préparation3 ; seul
  le ticket explicite le passage à ce commit composé.

Le README garde les trois apports : réponse périmée de boîte ignorée,
expiration sans défaut dite perdue, accès de l'équipier aux backends créés.
Les nouveautés conservent horaires déclarés, passe épinglée, fermeture des
bases et backend nommé. Aucun autre mécanisme ni modification du parent.

Rouge fonctionnel antérieur conservé surdef1ac46de31e61fef0cc7ddbb66b28f2bf213e6 :
`unexposed tool run_graph`, résultat null au lieu de4242 par call_with ;
archive `journaux-tty/2026-12-02-created-backend-param2-red-def1/`.
La reprise ne modifie pas le correctif ni ce témoin.

Un premier appel de qualification3 a été refusé avant compilation : deux
filtres positionnels, argument `suites` superflu. Preuves distinctes
`invocation-refusee.log` et `arguments-refuses.log`, pas un rouge produit ni
un test joué. Commande corrigée avant qualification.

## Qualification exacte et dépôt

Sur la tête4 propre et poussée avant calcul : helper1/0/0 (0,51s),
entrée call_with1/0/0 (0,42s), parent4/0/0 (0,53s), e2e_tty2/0/0
puis7/0/0 (0,07s puis4,50s), CHECK_FEATURES VERT9/9. Aucun skip.
Portées : validation-2uo43mvj, validation-tmq62rgk, validation-t0k88oy7,
validation-vxfwiv2i. Commande de dépôt normal demandée après ces verts :
ID `created-backend-param-4`, branchecx4, SHAace502408e, rust, témoin de
call_with, lib et e2e_tty, parent `-` car ED déjà atterri, auteurtty.
Au moment de cette note : acceptation en attente du verrou, pas de landed.

SHA256 des logs helper/invocation/parent/e2e_tty/attest :
```
cc9aac68ca3e67a26fd27d1eccdf6060925b179a879fa4c132a1d5b45c1ccfce
46842bebccd351ef9d721846360d4d9a663c7b1770fcd6a63804468dc63c93ac
5f9749ae0ca5ba22a04127c45e812e60d1de4b02aa3b1ef2f258f0222f8ccad3
21de1e09a2b03c95ec8b73399ee7db83570f85497cab6d20759bbf6f6171eee2
c71b0815fc9eea69357138b5218820ee79ce4b9ce90f1ed13955061cb1bd3576
```
Preuves : `~/.cache/rag3weaver-build/journaux-tty/2026-12-03-created-backend-param4/`
à luciepc, source.txt, helper.log, invocation.log, parent.log, e2e_tty.log,
attest.log et qualifier.sh. Poste CPU32G, jobs8, timeout70m/KILL30s ;
worktree tty/21-11-2026-tty-card et target tty existant. Lib épinglée
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.

Banc doit être prévenu au dépôt accepté, puis au landed vérifié et ancêtre de
master. Le dépôt seul ne lève pas la dépendance de son magasin. Aucun Vertex,
rejeu d'un lot concurrent ou ancien ID parent en attente à réutiliser.
