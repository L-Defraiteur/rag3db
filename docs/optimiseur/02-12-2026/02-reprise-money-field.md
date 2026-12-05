# Money-field : reprise et preuves du 2 décembre

## Périmètre et lectures

Passation origin/master `docs/orchestration/02-12-2026/03-passation-a-codex.md`
et rapport `01-rapport-de-la-session.md`, sections « Reprendre » et « Ce qui
n'est pas commencé », lus. Money-core intégré par PR 1159, a021b3b0, débloque
le premier lot Money-field. Ticket : `../../tickets/closed/2026-12-02-money-field.md`.

Check-features-nect4r a terminé vert et a été intégré par PR 1169,
ab3d343133 ; le lot a fusionné master pour reprendre les neuf jeux de features.
Le pousseur et ses lots en cours sont préservés.

## Résultat produit

Money est un type sémantique stocké en Struct `currency STRING, minor INT64`.
La déclaration porte une seule devise et une échelle 0–9, avec l'exposant ISO
par défaut depuis la table de Money. La valeur porte seulement minor et currency.
Aucun flottant, décimal textuel, change, arrondi ou rescaling implicite.

Les deux formes de configuration gardent currency/scale. Le catalogue contrôle
les valeurs avant ingestion, création, mise à jour et lien ; les changements
de devise/scale sont refusés à la réinscription et à l'évolution. JSON Schema
accepte un champ `object`/`format: money` avec currency/scale. Les déclarations
Money imbriquées sont refusées. Lecteurs localisés et conversions explicites
restent les lots suivants. README et nouveautés mis à jour.

## Preuves

Worktree local et PC `~/git_workspaces/G/02-12-2026-money-field`, branche
`money-field`. Target dédié `~/.cache/rag3weaver-build/target-G/money-field-20261202`.
Le target conseillé ods-writer n'avait pas de provenance et reste intact.

Tous les journaux ci-dessous sont sur luciepc dans
`~/.cache/rag3weaver-build/money-field-20261202/` :

| Source / journal | Résultat et interprétation |
| --- | --- |
| 1f82dcd478 / red-1f82dcd478.log | 0 vert, 3 rouges, 0 ignoré : unknown variant money à la désérialisation, avant accès natif |
| c2eb9aff80 / green-c2eb9aff80.log | 4 verts, 2 rouges de fixtures sans contenu/signaux cohérents ; diagnostiqués et corrigés |
| 208eeb0b4e / green-208eeb0b4e.log | 6/6 verts, premier passage non épinglé |
| 208eeb0b4e / suites-208eeb0b4e.log | Suites courtes vertes ; arrêt avant e2e_code_sync car courant fc64 était trop ancien |
| 00061726d1 / pinned-00061726d1.log | Money 6, core Money 8, JSON Schema 8, évolution 2, configuration 38, e2e_code_sync 27 : tous verts, aucun ignoré |
| 476186d658 / native-476186d658.log | Money 6/6, aucun ignoré ; témoin étendu au défaut natif NULL et aux propriétés de relation |

Le pin des deux derniers journaux est celui du pousseur, sans modification de courant :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Le moteur et libvector viennent du même dossier. Validation e2e_code_sync :
`~/.cache/rag3weaver-build/validations/validation-fj63513y`, VERT, 1 suite jouée sur 1.

| Journal immuable | SHA256 |
| --- | --- |
| red-1f82dcd478.log | 1acf022800d4b5f06cdbe91c865e525d14501ff8700cb1eca164cac88ae1cb6c |
| pinned-00061726d1.log | 5887f0283ac551766c6835ee199d55297094523dfb327b72adddff7fa726f044 |
| native-476186d658.log | 316b56cf2f4dddb0d860502b7354172aa95ebe0ff07dd99557f6830c94f76306 |

## Dépôt et reprise

Le dernier commit de ce rapport fige la source pour check_features. L'attestation
exact-head propre est écrite hors source dans `check-features-deposit-02.log` au même
endroit, puis fournie à l'enqueue `money-field-20261202`, témoin `a_money_field_roundtrips_exact_minor_units_and_sums_by_currency`, suite
`money_field`, supplémentaire obligatoire `e2e_code_sync`, auteur G. Le reçu de
l'enqueue est conservé dans `enqueue-deposit-02.log`. Leur existence seule ne prouve
pas le vert : lire conclusion/code retour et queue/log/landed du pousseur.

Après dépôt, ne plus modifier la branche ; diagnostiquer tout retour rouge avant
rejeu. Le ticket reste ouvert jusqu'au reçu d'atterrissage. La suite fonctionnelle
est money-reader, puis money-evolution ; aucun de ces lots n'est inclus ici.
Les bases, services, retours 72h et nettoyages réservés à Lucie sont préservés.

Le premier dépôt (`enqueue-final.log`) a été refusé sans entrée dans la file :
« money est un module, pas une fonction de test ». La recette nomme donc la
fonction exacte ci-dessus ; les six témoins étaient déjà verts, et la première
attestation `check-features-final.log` était VERT 9/9 sur 6575b094df.
L'attestation est refaite sur cette correction documentaire, sans rejeu des
suites dont le code est inchangé. Le pousseur est par ailleurs en pause,
« recopie de pusher.sh refusée : témoin rouge contre la copie (lot
pusher-tidies-landed-lots) ; appeler c7 » : le dépôt ne lève pas cette pause.
