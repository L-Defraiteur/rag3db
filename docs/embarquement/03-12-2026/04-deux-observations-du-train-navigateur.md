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

## Verdict officiel de la passe isolée — 06:48:43

Le journal du pousseur inscrit l'isolé6ce1aeae4a ROUGE témoins navigateur,
115PASS/2FAIL/0ignored, peak14944514048. Lib3563PASS/0FAIL/148ignored.
Il s'agit du verdict de cette passe, pas d'une décision finale de retour ou
d'intégration du lot : cette dernière n'est pas encore observée à la consignation.

La paire d'échecs change :
- ancre hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction,
  navigateur.log:557-558, dataset.lit non observé20s (message79fc2a7631aa/le-fil:0) ;
- atelier_fichiers::tests::the_context_gauge_says_what_weighs_on_hover,
  navigateur.log:508-509, refus sur le prérequis d'entrée chat AVANT le scénario jauge.

Ce second prédicat est cette fois la conjonction #send présent/non-disabled et
#lien « flux : ouvert », avec documentcomplete/ancienfalse. La trace ne départage
pas les deux termes. Vue Chat rw/Prêt, en_vol[], erreurs[] ; cela ne prouve pas
l'ouverture du flux. CP/TTY ont reçu cette observation pour le ticket commun de
prérequis, sans créer un défaut de jauge au survol sur le seul nom du témoin.
ED a reçu la nouvelle occurrence d'ancre pour son ticket existant.

Le témoin de carte d'avancement passe à la ligne480 de cet isolé. Ce changement
ne prouve pas une causalité TTY ; la reproduction de l'ancre sans le lot TTY
ne prouve pas davantage une causalité du correctif lexical. Baseline compatible
et expériences discriminantes restent distinctes, aucune n'est lancée ici.

Archive séparée prise immédiatement après le verdict, avant une éventuelle
rotation : ~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-064843/manifest.json,
18fichiers avec la portée complète validation-xzfkgw39, SHA256
5a1bd54f852488a1cc54501b75fbb676caf6ddda8c7262284a84b5504e727e08.
Copie portable ~/.cache/embarquement-notes/browser-isolated-20261203-064843 :
18tailles/SHA revérifiés. Aucun résultat de relance n'est déduit ou reconstitué.
Les deux archives train/isolé sont conservées séparément. Toujours aucune
commande de test, modification de file ou redépôt manuel par EMB.

## Décision de file officielle — 06:50:15

Le journal du pousseur inscrit « reste en file — instable (1/2), seul dans son
train » puis une seconde passe automatique. À06:50:24 le lot est repris et à
06:50:30 le train lexical+TTY est reposé en0ebdc5515d,
pusher-20261203-065026-061-emb-lexical-backend-02-12+1 sur b5352c2e50.
Le nouveau résultat reste inconnu. Source auteur438c49fe8c gelée, aucune nouvelle
commande de test ou de dépôt manuel n'a été exécutée par EMB.

L'agrégat officiel instable(1/2) n'est pas réinterprété comme un résultat indépendant
par témoin. Les archives prises avant cette analyse restent inchangées. ED a
consigné l'isolé au ticket ancre dans8dd8aaf8fc687071e61c7bc7b7f6e3e66b2fbae2 ;
CP a consigné le nouveau témoin arrêté avant jauge dansace7ae323e, même ticket
commun PRETE. Les deux propriétaires ont ensuite reçu la décision de file et le
nouveau pin automatique. Aucun verdict futur, rendu ou intégration n'est anticipé.

## Second train — verdict officiel 07:05:52

Train pusher-20261203-065026-061-emb-lexical-backend-02-12+1,
tête0ebdc5515d sur b5352c2e50 : navigateur115PASS/2FAIL/0ignored.
Archive distincte avant rotation :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-070552/manifest.json,
18fichiers avec la portée complète validation-got1qa2j, SHA256
e5de6d360417bf191a082171b68e2c03d0ac1f2bca14b32c5c01be4daada1c34.
Copie tablette ~/.cache/embarquement-notes/browser-train-20261203-070552,
18tailles/SHA revérifiés. Les archives antérieures restent intactes.

L'ancre est refusée dans hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction,
navigateur.log:581-582 : dataset.lit non observé20s sur le message
369bf5f6f434/le-fil:0, en_vol[] et erreurs[]. ED a reçu cette occurrence pour
le même ticket ancre, sans transférer ses verts d'un autre pin.

L'autre nom est chat_contextuel::le_relais_du_chat_ouvre_la_cible_effective_et_la_garde_apres_rechargement,
navigateur.log:532-533. La lecture brute refuse le prérequis d'entrée chat
avant le scénario de relais/rechargement : conjonction #send présent/non-disabled
et #lien « flux : ouvert » non observée20s. Documentcomplete/ancienfalse,
vue Chat rw/Prêt, en_vol[] et erreurs[]. Ce nom de témoin ne prouve donc pas un
défaut du relais, de sa cible ou de la persistance après rechargement. L'ancien
ticket « relais tronqué » du19novembre concerne un autre témoin et n'est pas
rouvert par cette seule signature.

CP et TTY ont reçu cette observation pour le ticket commun de prérequis déjà
cité. Les termes send/lien ne sont pas départagés par cette trace ; aucune
cause fine commune avec l'ancre n'est inférée.

À07:05:56, le pousseur a reposé l'isolé automatique6c4090abde,
pusher-20261203-065026-061-emb-lexical-backend-02-12, sur b5352c2e50.
Son verdict n'est pas encore connu à cette consignation. La conservation de ses
traces sera faite au verdict, sans remplacer cette archive de train par l'isolé.
Aucun rejeu ou redépôt manuel, aucune modification de file ou de source produit.

## Isolé suivant et retour officiel — 07:20:35

Le pousseur a inscrit l'isolé6c4090abde ROUGE navigateur,115PASS/2FAIL/0ignored,
puis « rouge — second rouge de la même tête, sans rejeu ». Le lot est rendu :
aucune ligne emb-lexical-backend-02-12 dans queue/landed à la lecture qui suit.
Aucun redépôt manuel n'est effectué. Lib3563PASS/0FAIL/148ignored ; les ignorés
ne sont pas des réussites.

La paire d'échecs est différente de celle du train07:05 :

- navigateur::six_onglets_ouverts_laissent_une_septieme_vue_se_rendre,
  navigateur.log:506-507 : prérequis de la vue arbre non observé20s,
  `#vue li a.length > 0 && window.__ide?.flux?.readyState === 1`, avec
  documentcomplete/ancienfalse. La vue montre arbre/main.rs/5lignes,
  en_vol[] et erreurs[]. Ce refus avant le scénario ne prouve pas une
  dégradation quand sept vues sont ouvertes. CP/TTY ont reçu cette observation
  pour le suivi des prérequis, sans départager ses termes ni cause fine.
- open_folder_chat_tests::the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted,
  navigateur.log:530-531 : champ #message présent/non-disabled non observé20s,
  vue « conversation inconnue :17b47ff80c81 », en_vol[] et erreurs[].
  Le scénario n'atteint pas le jugement de focus. Recherche a reçu les
  références pour son ticket distinct focus/montage, sans assimilation à
  l'ancre ni au relais.

L'ancre et le relais ne figurent pas dans ces échecs. Cette variation ne prouve
pas une correction, un vert transférable d'ED ou une cause commune du lexical,
de TTY et de ces différents prérequis.

Archive séparée prise immédiatement au verdict :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-072035/manifest.json,
18fichiers avec la portée complète validation-20_5bis0, SHA256
47b820831d3823e70500ec9831e21d1818c3411d867af2ac0d22b940c7785341.
Copie portable ~/.cache/embarquement-notes/browser-isolated-20261203-072035,
18tailles/SHA vérifiés. Les archives de07:05 et07:20 restent distinctes de
celles de06:34 et06:48. Toutes les traces sont conservées sans reconstruire
de bruts par-test manquants. Source produit438c49fe8c et préparations privées
inchangées, aucune commande Cargo/navigateur ou modification de file par EMB.

### Rattachements canoniques confirmés

Pour le train07:05, CP a consigné le refus avant relais dansb66203e873 et ED
l'occurrence d'ancre dans62ee81098a, sur leurs branches documentaires respectives.
Pour l'isolé07:20, CP a consigné le prérequis arbre dansb3f8e9cd04, même ticket
commun ; Recherche a consigné le refus avant focus dans59d33148e4, branche
recherche/reprise-02dec-2026, ticket canonique porté par Recherche :
`docs/rag3weaver-archi/tickets/2026-11-23-le-champ-de-saisie-n-a-parfois-pas-le-focus-a-l-ouverture.md`.
La copie portable18fichiers et son préfixe absolu ont été transmis ; les autres
porteurs ne revendiquent pas un réhachage qu'ils n'ont pas effectué. Le refus
arbre, le refus avant focus et l'ancre restent des observations séparées.
