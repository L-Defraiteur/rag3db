# A2 repris sur le parent fichiers qualifié : rouge, vert, dépôt accepté

## Dépendance et consigne

Le pousseur a rendu `created-backend-param` c519284dccd221554d74df6d488d233b2d961daa
à23:10:51 par propagation du conflit de `ed-create-backend-files`, sans assertion
rouge propre au fils. Sur consigne de Lucie, aucun ancien ID n'a été redéposé ;
branches et preuves historiques conservées. ED a fourni le nouveau pin SOURCE,
puis sa qualification, puis l'acceptation au pousseur, dans cet ordre.

Parent utilisé : **ed-create-backend-files-2**, branche du même nom,
**c5b2c5f86cd1be66be2632517a599f8f8d0c73a7**. Ses quatre contrats sont verts et
son attestation conclut9/9. Une garde annexe ED attendait encore8/8 : ce rc annexe
est conservé séparément, sans transformer une relance en preuve. La ligne queue
du parent au SHA exact a été relue avant les calculs du fils et avant son dépôt.
A2 est son frère d'`ed-launch-pieces-2`, pas un descendant de celui-ci ; aucune
modification ou relance manuelle liée à dailycap ou au FD.

## Sources et écart découvert

Nouvelle branche : **cx-created-backend-param-2**. Ticket publié avant reprise :
`docs/tty/tickets/2026-12-02-reposer-le-parametre-des-backends-crees-sur-le-parent-fichiers.md`.
Le rapport04 de cette branche conserve la préparation. Les deux anciens commits
ont été portés sous5b28f5d818ced9f8eb7277012f6dec332e9dd9a8 et
a2b978156b11837ac37a84575fa5ad4f9864ba87 ; seul conflit dans nouveautés, résolu en
gardant toutes les entrées master et A2. Les quatre contrats du parent n'ont
aucun diff. Pas de rebase ou force sur une branche poussée.

La lecture a trouvé un défaut que le témoin historique du helper ne couvrait pas :
le vrai agent passe par `Etanche::call_with`, absent du raccord A2 historique
(seuls call/call_in y étaient raccordés). Nouveau témoin prépublié et poussé sur
**def1ac46de31e61fef0cc7ddbb66b28f2bf213e6** :
`daemon_host::teammate_tools::created_backend_call_tests::a_teammates_invocation_reaches_only_the_backend_its_task_created`.
Il appelle cette entrée réelle, attend un résultat JSON4242 du backend créé,
refuse le nom voisin en citant magasin, vérifie l'identifiant d'appel et le repli
sans argument backend. Le parent ne sert pas de graphe arbitraire : il ne peut
pas réussir le témoin par hasard en jouant lui-même ValueNode. Hôte de fixture
fermé même en panique. Assertions du témoin historique inchangées ; deux helpers
de test seulement rendus pub(super), pas d'accès de production ajouté pour le test.

## Rouge avant correction, puis qualification réelle

Rouge surdef1 :0PASS/1FAIL/0ignored,0,43s, avec
`{"error":"unexposed tool run_graph"}` et résultat null au lieu de4242.
Pas de faute de fixture/import/compilation masquée en rouge fonctionnel.
Correctif7104dfa2f43b7f78373a8196207a09471ecb2b15 : les trois lignes du même
résolveur de backend sont raccordées à call_with. README anglais mis à jour.

Tête finale figée, propre et poussée avant qualification :
**3c8639b42591142d32fd775dc8047f8ef609e5d4**. Le nouveau témoin reste identique.

| Contrôle sur cette tête | Résultat lu |
|---|---|
| ancien helper A2 |1PASS/0FAIL/0ignored,0,50s |
| nouvelle entrée call_with |1PASS/0FAIL/0ignored,0,41s |
| quatre contrats du parent |4PASS/0FAIL/0ignored,0,48s |
| e2e_tty, deux groupes réellement exécutés |2PASS puis7PASS,0FAIL/0ignored,0,06s puis4,43s |
| check_features sur arbre propre |CHECK_FEATURES VERT9/9, dont nect4r |

Pas de passe complète d'auteur ; elle revient au pousseur. La suite e2e_tty de
l'ancien lot est conservée. L'attestation du fils est la sienne, pas celle d'ED.
Les refus des scénarios négatifs de test_etat_suite_e2e sont attendus ; cette
garde a conclu VERT. Aucun rejeu aveugle ou faux8/8.

## Archives et ressources

À luciepc, sous `~/.cache/rag3weaver-build/journaux-tty/` :

- `2026-12-02-created-backend-param2-red-def1/`, source/lib/rc/witness,
  log complet et charge copiés avant correction ; SHA witness.log
  `f40876ecd758974dad38df7f0a7556fb5c6c30cbbd7b11e45d54978e061c3883` ;
- `2026-12-02-created-backend-param2-green-3c863/`, source/lib et logs helper,
  invocation, parent, e2e_tty, attest et un log par jeu de features.

SHA des logs verts, respectivement helper/invocation/parent/e2e_tty/attest :

```
846f9c9bffe94487b79146c65005da2235baec53119ef95df2fd40d19a883879
87547174a58dda30d31bb2c587cf81ab14b8bb7fe26a628ceaba8767fc475949
1263d66d5e2197dc02524d122d813bcbef077fd012f510854c1d775fbf5e12b0
4027ef704258cdc76f5fa7bde7690fe006ffd81225b4653e8c7f0557037a4032
19e2b79ddae0cdd68d25161c131cb5f86af530de385e7fa653843ac464390d82
```

Portées conservées sous validations/ : rouge validation-dnj2asd7, verts
validation-c9xdqhm5/helper, validation-pydwve1f/invocation,
validation-he2vx837/parent, validation-bh3j225b/e2e_tty.
Validations sous poste cpu/32G, CARGO_BUILD_JOBS=8, timeout rouge30m/KILL30s,
groupe vert70m/KILL30s ; lib épinglée
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Worktree `~/git_workspaces/tty/21-11-2026-tty-card`, target tty existant
`~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate` : propres
après la passe terminée rc0. Pas de nouvelle place, cible ou vérificateur parallèle,
ni service, port ou hôte persistant lancé. Worktrees/target et preuves restent
utiles à la reprise : aucun nettoyage ajouté ou inventé.

## Dépôt et Reprendre

**Dépôt accepté created-backend-param-2**,22lots en file au dépôt, branchecx2,
tête3c8639b42591142d32fd775dc8047f8ef609e5d4, kindrust, témoin de l'entrée réelle,
suite lib, extra e2e_tty, **parent ed-create-backend-files-2**, auteurtty.
Ni l'ancien parent ni l'ancien ID fils réutilisés. Accepté ne signifie pas
atterri : PR fusionnée et ancêtre de master encore à vérifier. Ticket ouvert.

Le présent rapport est un lot docs indépendant pour garder la tête validée
figée. À la reprise, lire queue/log/landed et la boîte tty ; diagnostiquer et
archiver un éventuel rouge avant toute relance, sans toucher les frères ni
réordonner les lots. Fermer le ticket après l'atterrissage réel et ses contrôles.
ED est informé des résultats et reçoit l'ID accepté. Les opérations réservées
à Lucie restent en attente.
