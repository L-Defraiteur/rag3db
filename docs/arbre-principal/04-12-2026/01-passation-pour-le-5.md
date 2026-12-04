# Passation arbre principal — 4 décembre 2026

Pour la reprise Claude du 5 décembre au matin. Pause demandée par Lucie : aucun
nouveau travail produit, build, essai, appel payant ou rejeu. Sauvegarde et
vérifications uniquement sur luciepc. Aucun commit dans le principal, aucune
fusion, mise en file, archive, suppression ni copie de preuve vers tablette.

## Depuis la dernière passation

La reprise du 3 décembre a seulement vérifié que le lot attribué était terminé,
et consigné ses dépendances. Rapport
[reprise sur PC](../03-12-2026/02-reprise-sur-pc.md), source
30838c5ba35e36da777b3612c0f0adc31d1a3b61, atterri via PR1244 en
cd81c9d6ed20662db246222d0d93bdf60ab28fe8 : log/landed relus sur PC le 4.
Aucun nouveau code produit depuis. Ce rapport du 4 est une sauvegarde de reprise,
pas un lot à mettre en file pendant la pause.

Vérifications du 4 : les six worktrees existants listés plus bas sont propres ;
leurs HEAD correspondent exactement aux branches distantes par ls-remote.
Lecture seule après fetch : nect4r origin/main f67d1ab ; ticket Services présent
dans closed ; PR46 toujours OPEN/DRAFT, même tête3e1845f. Aucun essai pour
reproduire l'ancien refus d'adresse GitHub.

## Réalisé et tickets

- Console embarquée : nect4r PR36 fusionnée en e6516eeee6fd4590091c07a8c7686ed08aa645aa.
- Routes Keys : PR39 fusionnée en 0f1747efab3688312d71c115c64007085aad67ee.
- Services HTTP : PR43 fusionnée en 8040ce5c1f6e41c96becfe3a48698c0a5783ce97.
- Console Services : PR44/c8449cde0fc31cb4319ea47a36443271caea3b35,
  puis clôture PR45. Ticket nect4r :
  docs/tickets/closed/2026-12-02-service-http-management-missing.md,
  présence et état corrigé relus sur origin/main le 4.

Le volet attribué est terminé, sans nouvelle passe à rejouer. HTTP et console
préservent les refus503 quand contexte, stockage ou observations manquent ;
aucune devise, date ou compteur nul ne remplace une donnée indisponible.
Pas de vraie clé, provider réel, déploiement ou activation de serveur par ce lot.

Reste ouvert chez orchestration/Lucie :
[ticket de refus d'adresse personnelle GitHub](../tickets/2026-12-02-github-refuse-ladresse-personnelle-explicite-a-la-fusion.md).
Ne pas modifier le compte ni élargir les scopes. Les anciennes fusions Git ont
conservé auteur et committer personnels, sans force et après CI verte.

Dépendance appartenant à Embar : PR46 DRAFT,
3e1845f00e75e92df12340ce0e9421ea837b04fb, codeaa29924 ; adaptation persistante
et stockage UInt64 exact préparés. CI ordinaire verte signalée précédemment,
137 natifs/122 sans feature qualifiés sur PC par Embar, pas rejoués par arbre.
Ce n'est pas un pin main de backend intégré. Publication/accès SDK, runner natif
et intégration restent sous leurs autorisations ; lot5/admission réelle séparés.
Ne pas fusionner séparément les deux préparations PR41/PR46.

## Tests et limites

Depuis la passation du 3 : aucun nouveau test produit, build ou navigateur.
La reprise du 3 a seulement joué la garde documentaire :957 en-têtes valides.
Le 4 : aucun test, y compris garde documentaire ; sauvegarde seule. Pas de
nouveau verdict runtime déduit des lectures Git/GitHub.

Qualifications historiques du porteur, non rejouées : console0b85/86 Rust et
102 frontend ; Keys115/116 Rust et102 frontend ; Services120/121 Rust et122
frontend,5 vrais juges HTTP rouges404 puis verts, aucun ignoré, build/check-dist
verts. Deux CI vertes avant chaque fusion concernée. Les refus intermédiaires
de compilation Services restent distincts des rouges causaux HTTP.

Les qualifications console Services139 frontend/2Chromium et persistance Embar
sont celles de leurs porteurs, pas des exécutions indépendantes d'arbre.
Fixtures et usages synthétiques ne qualifient ni admission de budget réelle,
ni persistance native CI, ni absence d'accès GPU.

## Reprendre sur PC : chemins, branches et pins

Rapport courant et sauvegarde de reprise :
`/home/lucied/git_workspaces/arbre/04-12-2026-passation-claude`,
branche `cx-arbre-04dec-passation-claude-r1`, créée depuis origin/master
 d5beef3300d43ff3155ad9dcd2a75409dd3e7bda. Le SHA du commit portant ce rapport
se lit par git rev-parse HEAD ; il est poussé et comparé au SHA distant avant
l'accusé final. Ne pas mettre cette branche en file pendant la pause.

Tous les chemins suivants sont sur luciepc, sous /home/lucied/git_workspaces/arbre :

| Worktree | Branche | HEAD local et distant vérifiés le 4 |
| --- | --- | --- |
| 03-12-2026-reprise-pc | cx-arbre-03dec-reprise-pc-r1 | 30838c5ba35e36da777b3612c0f0adc31d1a3b61 |
| 02-12-2026-console-embedded | arbre/2026-12-02-console-embedded | 88713e638255dee1fd986388a4e7713c555d063d |
| 02-12-2026-key-routes | arbre/2026-12-02-key-routes | f29fc5df60bcbf8866900dedfa75202ac47135fe |
| 02-12-2026-key-routes-integration | arbre/2026-12-02-key-routes-integration | 0f1747efab3688312d71c115c64007085aad67ee |
| 03-12-2026-service-http | arbre/2026-12-03-service-http | 29cc7981311dedda20fe5173345882cdb0a11f29 |
| 03-12-2026-service-http-integration | arbre/2026-12-03-service-http-integration | 8040ce5c1f6e41c96becfe3a48698c0a5783ce97 |

## Preuves et restes privés à conserver sur PC

Sous /home/lucied/.cache/rag3weaver-build :

- arbre-console-embedded-02dec-proofs-r1 et bruts arbre-console-embedded-02dec ;
- arbre-key-routes-02dec ;
- arbre-service-http-03dec, y compris rouges, sources, reçus CI et fusion ;
- arbre-key-routes-ticket-header-r1 et arbre-service-http-report-guard-r1 ;
- arbre-reprise-pc-20261203/REPRENDRE.txt et verification-preuves-tablette.json,
  privés ; comparaison historique de58 fichiers tablette tous retrouvés identiques
  sur PC, sans nouvelle copie vers tablette ;
- target-arbre/02-12-2026-nect4r-lot0 : target existant, non publié, non modifié ici.

Aucun code/doc WIP non publié détecté dans les worktrees contrôlés. Les preuves,
targets, notes privées et administrations Git restent volontairement hors Git ;
aucune archive, vidéo, donnée privée, secret ou travail d'autrui ajouté au commit.
Ne supprimer aucun worktree ou fichier personnel. Aucun film créé dans le lot HTTP.

## Commandes, verrous et première action utile

Inventaire /proc du 4 par chemins propres : aucun processus projet identifié dans
les worktrees/targets de cette session. Ce contrôle ne prouve pas l'absence de
travaux d'autres porteurs ou de PID protégés. Aucun verrou de poste pris par
cette sauvegarde ; aucune commande de build/test de la session laissée active.
Seules les commandes transitoires de lecture/sauvegarde Git sont utilisées.

Le 5, après reprise explicite : lire ce rapport et les consignes courantes de
Lucie/orchestration sur PC, vérifier l'état des tickets et de PR46 chez Embar.
Ne pas relancer les lots livrés. En l'absence de nouvelle attribution, signaler
que le volet HTTP est fini et attendre l'arbitrage du propriétaire plutôt que
reprendre son backend ou une opération réservée. Pendant la pause : aucune suite.
