# Train lexical + TTY : deux observations navigateur distinctes

Verdict officiel du3décembre2026 à06:34:05 :
pusher-20261203-061821-143-emb-lexical-backend-02-12+1,
tête8d1bc3cc69 sur b5352c2e50, navigateur115PASS/2FAIL/0ignored.
Ce rapport est documentaire : ni rejeu ni redépôt manuel du produit.
L'isolé automatique6ce1aeae4a, reposé à06:34:10, reste sans verdict final au
moment de cette première consignation ; aucun résultat n'est anticipé.

## Archive avant rotation

Copie complète vérifiée des12fichiers du train : répertoire de journaux entier,
.out et .peak (600686octets). Puis conservation des5fichiers de la portée de
validation-qxat7h2x, de l'inventaire initial et du journal officiel figé.
Manifeste complet19fichiers :

- PC : ~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-063405/complete-manifest.json ;
- tablette : ~/.cache/embarquement-notes/browser-train-20261203-063405/complete-manifest.json ;
- SHA256c344eea4e30f985c7773eb47af49fb120b3818a8d428beca2c53c241875ab502.

Les19tailles/SHA ont été revérifiés sur la copie portable. L'autorité, la recette,
les descendants et le verdict sont conservés sans publier leurs contenus bruts.
Le navigateur.log commun reste entier avec les deux sections d'échec. Ne pas
prétendre des bruts indépendants par test : ED signale le défaut d'outillage
1df6c51cad, où des relances multi-tests peuvent écraser les archives précédentes.
Aucun brut manquant n'est reconstruit.

## Observation ancre

Témoin hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction,
navigateur.log:541-542, rappelé à573. Le marqueur
`document.getElementById('msg-4bc6cfc7b7f1/le-fil:0').dataset.lit === 'true'`
n'est pas observé après20s de calme. URL avec l'ancre correspondante, document
complete, ancien=false, requêtes terminées, en_vol[] et erreurs[]. Cela ne prouve
pas à lui seul la cause fine ni une responsabilité du lot lexical ou TTY.

ED a rattaché cette occurrence à son ticket canonique sur la branche
cx-ed-anchor-arrival-proofs-r1 :
`docs/everything-declarative/tickets/2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md`.
Consignation vérifiée dans Git au pin4d9216df3105dc609103db31365d2d67a211f8be
(ticket seulement), sans changer la source correctrice.
La source correctrice66efd990ed et ses5témoins/F9 appartiennent à ED, pas à ce
train ; elle n'est pas intégrée dans8d1bc3cc69. Aucun vert n'est transféré.
Le ticket conserve le pin du train, les lignes, l'archive/SHA et la limite des
stdout communs ; ED attribue la vérification d'archive à EMB, sans réhachage
indépendant revendiqué.

## Observation avant carte d'avancement

Témoin worktrees::tests::la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement,
navigateur.log:568-569. L'attente refuse d'abord l'entrée dans le chat :
`!window.__temoin_ancien && document.readyState !== 'loading' && (document.getElementById('lien')?.textContent === 'flux : ouvert')`.
Après20s de calme, l'URL vise /ide/code/251a182d06ce/chat mais la vue relevée
reste atelier/chat atelier. Trois requêtes /ide/chat finies, en_vol[], erreurs[].
Le scénario n'atteint pas son assertion sur la carte. La condition du lien
#lien n'est pas observée ; cette trace ne juge pas #send et ne détermine pas
la cause du décalage d'URL/vue.

TTY a demandé de rattacher cette observation au ticket commun CP existant,
sans nouveau ticket carte ni réouverture de l'ancien ticket du22novembre :
`docs/codeparsers/tickets/2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md`,
branche cx-codeparsers-handles-browser-diagnostic-03dec. CP a consigné le signal
92350fb1bd, puis l'archive exacte et son SHA
f9cb6c4ac3cbbb86bea74dc977bdc2cdb9da4e93, relus dans Git. TTY coordonne ce
rapprochement, sans attribution de cause fine ni nouvelle commande de test.

## Frontières et suivi

L'ancre et le prérequis d'entrée chat sont deux observations distinctes ; leur
présence dans le même train n'établit pas une cause commune. Le nom du témoin
« carte » ne prouve pas une régression de la carte. Le vert d'un pin ED différent,
le bundle vérifié et un nettoyage réussi n'effacent pas le rouge officiel.
La lib du train est3565PASS/0FAIL/148ignored : les148ignorés ne sont pas verts.
Les suites lectures/code et features9/9 ont leurs résultats dans resume.log,
sans convertir ce navigateur115/2 en réussite.

L'isolé6ce1aeae4a est suivi uniquement via log/queue/landed du pousseur. Aucune
commande Cargo/navigateur, SDK, PR41/46, file ou redépôt manuel n'est exécutée
par ce diagnostic. Le verdict officiel sera consigné séparément à son arrivée.
