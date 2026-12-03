# Une ancre de fil peut manquer le message monté après sa tentative unique

- **État** : en cours le 3 décembre 2026 ; correction et qualification auteur acquises, intégration distincte attendue.
- **Famille** : produit
- **Gravité** : le lien du journal ouvre le bon message sans la surbrillance attendue.
- **Atteignable en service** : oui, ouverture d'une tâche par #msg-id.
- **Touche rag3weaver** : oui, Thread.useAnchor partagé avec TaskThread.
- **Pour** : everything declarative, en coordination Archi.
- **Signalé par** : Lucie ; rouge navigateur M1 03:27:33 et diagnostic Archi cd41f92082.

Le train M1 ad59a58577 refuse dataset.lit à navigateur.log542, 116/1/0.
Le message a été trouvé et son texte lu avant l'assertion : ce n'est pas le
non-montage du champ de conversation, ni la fermeture d'une carte d'accord.
Archi cd41f92082 avait conservé la même signature dans e3a9cc4f23 ; son autre
refus des sept onglets reste distinct. L'ancien ticket FD est maintenant clos
pour sa propre correction ; il ne ferme pas ce défaut d'ancrage.

28 fichiers sauvés avant rotation dans journaux-ed/highlight-diagnostic-20261203-1,
avec manifeste tailles/SHA : train, trois isolés automatiques, queue/log/landed.
Isolés : deux rouges (26,16s/24,47s), un vert (2,63s). Aucune causalité du
produit M1 établie, aucun rejeu manuel ou changement de file.

Source exacte : useAnchor programme une tentative après150ms, puis seulement
hashchange ; si le nœud manque, il retourne sans attendre son montage. Le hook
TaskThread se monte avant la réponse asynchrone qui appelle setItems. Mécanisme
candidat : DOM disponible après tentative, sans changement de hash. Une autre
hypothèse est une surbrillance déjà expirée avant observation (2500ms), ou un
nœud remplacé ; les anciens journaux n'enregistrent pas ces transitions.

Préparer une sonde CPU contrôlée du corps exact du hook extrait par AST,
source SHA imposé : nœud disponible à100 vs200ms, tentative150ms, puis
hashchange. Elle démontrera le mécanisme sous cet ordre, pas les instants
historiques du navigateur ni une qualification de correctif. Aucun Rust,
serveur, navigateur, provider ou lot L1 modifié par cette sonde.

## Diagnostic discriminant acquis

Rapport03-12/02-diagnostic-ancre-fil.md : source exacte et témoins bruts
comparés, instrumentation PR1197 présente mais aucune pile liée à cette
assertion ; la seule capture est le contrôle volontaire bloquee/2s.
Trois premiers retours thread de208/220/223ms, avant leurs messages visibles.

Sonde CPU publiée5f849 avant exécution : disponibilité100ms donne lit=true ;
200ms manque la tentative150ms et reste sans scroll/surbrillance jusqu'à3000ms ;
hashchange la déclenche. Mécanisme intrinsèque démontré, pas attribution
exclusive du rouge historique ni verdict vert de correctif/React/navigateur.
40 fichiers de preuves réhachés PC/local ; manifeste final SHA256
4c91a3fcc8e52095aaa1ee7661bea1340f79f020e709cee9b4d6205bc92f7150.

Archi confirme ticket dédié distinct du FD clos/PR1222, sans édition UI active.
Aucune édition Thread/TaskThread, build Cargo, rejeu navigateur ou mutation de
file. L1 reste en attente Usage. Le ticket reste ouvert pour le vrai témoin
navigateur discriminant, puis correction événementielle/DOM de la primitive.

## Prise corrective autorisée — occurrence 03:45:42 conservée

Lucie confie le vrai témoin déterministe puis la correction partagée, sans
rejeu manuel du train ni modification de file. Branche/WT neufs
cx-ed-anchor-arrival-r1, base d4a3b27e25. Archi confirme Thread/useAnchor,
TaskThread, déclaration daemon_host et témoins libres ; patches FD intégrés
préservés. L1/Usage restent séparés et inchangés.

Nouvelle occurrence : train8808d1cc0c, navigateur.log551 de
pusher-20261203-032949-452-memoire-secret-fields-m1+1, 116/1/0, même lit absent.
18 fichiers copiés avant rotation avec manifeste dans
journaux-ed/anchor-fix-20261203-occurrence2. Bissection automatique laissée seule.

Témoin prévu : vrai serveur et route HTTP mailbox de la fixture existante et vrai Chrome ;
les vraies réponses HTTP thread sont retenues jusqu'à la première recherche
infructueuse du hook. L'attente du témoin ne recherche pas elle-même l'id ;
observateur natif de diagnostic enregistre recherche/libération/insertion/lit.
Aucun sleep pour fabriquer l'ordre, aucune doublure de contenu ni attribution
historique inventée. Deux autres témoins couvrent cible déjà présente,
changement de hash, annulation de l'ancienne cible, puis démontage (timer et
observation débranchés, aucune réaction ultérieure). Publier et voir rouge
AVANT correctif ; rebâtir et qualifier les deux consommateurs après correction.

Premier lancement 87c17f82e3 : rc101/0 succès/3 échecs AVANT navigateur,
atelier_fichiers.rs857 refuse le découpage granite-278m sans compteur de jetons.
Le profil minimal natif/code/daemon/navigateur omettait token-count ; le
pousseur canonique l'a via burn-embedder. Ce rouge de prérequis est conservé
dans anchor-arrival-20261203-red ; il ne prouve aucun comportement de l'ancre.
Correction de recette SEULE : ajouter token-count explicitement. Ne pas
modifier le gabarit/compteur ni ignorer les témoins pour contourner ce refus.
Toujours aucun correctif de Thread/useAnchor avant le vrai rouge déterministe.

## Rouge navigateur causal puis correction partagée

Source2edb1e590c (produit identique87c17), recette token-count corrigée :
0/3/0 en32,16s, résultat EXPECTED_RED. Message monté après la première
recherche, surbrillance jamais observée ; cible précédente encore lit=true
après changement de hash ; timer2500ms encore présent après démontage.
Journaux red2 distincts du refus de prérequis, aucun rejeu du train.

Correctif uniquement useAnchor (signature et consommateurs inchangés) :
recherche immédiate, observer DOM tant que l'id manque, childList/id ;
déconnexion dès qu'il arrive, generation protège callbacks périmés ;
une seule cible et une seule expiration possédées ; hashchange/popstate et
reprise d'effet après changement de chemin/query ; cleanup annule timer,
observer, listeners et marque visuelle. Durée2500ms inchangée, pas de polling.
Le témoin qualifie aussi la navigation interne sans hashchange ; son capteur
de timers laisse désormais tous les timers non concernés intacts. Aucun
contenu HTTP ni marque data-lit ne sont fabriqués par l'instrumentation.

## Qualification finale sans dépôt

Source66efd990ed14e230e374a9b189070d57d445e54e figée ; preuve documentaire
sur branche séparée. Trois nouveaux témoins3/0/0 + historique fil1/0/0 +
historique raccourci1/0/0, cinq fonctions distinctes sans ignoré. Recherche
absente53,10ms < libération1338,80 < montage1358,20 <= lit1358,30 ; timer,
observer et listeners contrôlés par les scénarios de navigation/démontage.
Bundle contrôlé et features9/9, source propre ; SDK quatre SHA inchangés.
58 pièces PC/local + reçu conformes, SHA5257e0b559b7b28ec3cc04f6391da8478e87599d5dc7c02c79a668416b623323.
Détail et reprise : rapport03-12/03-correctif-ancre-arrivee.md.

Aucun train rejoué, aucun changement de file, aucun hôte/service partagé posé.
Pas de clôture avant intégration réelle ; les lots M1/S3/CP ne sont pas déclarés
requalifiés par ces témoins. Préserver le chantier ownership/TLS distinct
d'Archi à toute future repose. L1/Usage ne sont ni modifiés ni empilés ici.

## Occurrence enfant pièces jointes — 05:08:01

Train c2e05319eec90d5cd64f09ee6e516c484b198139 sur36ed0f29cc, journal
pusher-20261203-045114-923-ed-launch-pieces-2/navigateur.log551 :
116 succès/2 échecs/0 ignoré. Même attente dataset.lit=true absente, message
présent/page complète ; ancienne surbrillance, pas preuve de défaut des pièces.
L'autre assertion « the card goes once answered » true≠false est rattachée
au ticket carte Archi, commitc3c1f06f86 (pas fusionnée avec cette cause).
Le groupe rouge est conservé même si les isolés de la carte passent.

05:09:55 : pousseur garde ed-launch-pieces-2 en file, instable2/1 pour les
rondes portant les deux tests ; ce n'est pas un verdict auteur ni un rendu
définitif de l'enfant. 05:10:04 : nouvelle passe AUTOMATIQUE avec
ed-backend-reprise-docs-03dec, tête ed203f68a0 sur21f0fb918c. Suivi en cours,
pas de clôture enfant ni qualification de ses pièces par nos témoins d'ancre.

Archive child-verdict-followup : journal rouge complet et isolés disponibles
préservés. Attention : les trois répertoires de relance ont été réutilisés
par test dans deduction_reruns ; leurs bruts présents ne couvrent que la
carte (trois1/0/0), pas les relances ancre. L'agrégat officiel2/1 est conservé
séparément ; bruts ancre manquants non reconstitués. Ticket outillage dédié
2026-12-03-les-relances-de-plusieurs-temoins-ecrasent-les-journaux-precedents.
Aucun rejeu, dépôt ou changement de file manuel ; source ancre66 inchangée.


### Verdict officiel acquis — 05:28:57

Seconde passe automatique ed203f68a0 : 117 verts/1 rouge/0 ignoré,
seule assertion ancre encore rouge (navigateur.log:543). La carte passe dans
ce groupe ; le premier groupe 116/2/0 reste conservé. À 05:26:10 le pousseur
bissecte ; docs seules vertes, intégrées PR1228 à
b5352c2e50ea7752ed1f968028500274dc45b043. À 05:28:57 il rend
ed-launch-pieces-2 rouge, ancre rouge sur trois relances selon son verdict.
C'est une attribution de bissection du pousseur, pas une causalité des pièces
établie par observation. L'enfant n'est pas clos ni redéposé.

Archive finale distincte child-final-052857 : 13 fichiers, manifeste SHA,
copie PC/local réhachée sans écart. Les snapshots intermédiaires restent
conservés. Aucun rejeu manuel ni changement de file ; correction ancre66
et correction carte edab restent des pins qualifiés distincts, non déduits
de ces verdicts historiques.


### Occurrence Recherche — verdict officiel 06:18:14

Recherche transmet le rendu hors file de son lot : isolé 378b2755ab,
116 verts/1 rouge/0 ignoré. Même assertion historique hive_task_thread :
message présent, dataset.lit non observé pendant 20 secondes. Chronologie
DOM précise non capturée ici ; aucune causalité commune ni qualification
du correctif 66efd990ed déduite.

Selon le relevé transmis par Recherche, archive isolated-061814 : 16 fichiers,
tailles/SHA PC et local conformes, manifeste
baf8614a9d68705c97fd3ff7d4116d4943040de7f3a8d28f2e8d85994e0f3dfb.
Ces preuves sont référencées sur transmission du propriétaire ; pas de
nouveau réhachage indépendant ED. Le train 23e415, distinct, est 114/3/0 :
deux refus PRETE avant scénario (coordination CP/TTY) et un focus avant
montage (ticket Recherche). Son manifeste transmis est
c4212aa0973fb877666d8dea1c07c8d4c93b07d3bc2c538c1a0d9a9045a4eeb8.
Ces signatures ne sont pas assimilées à l'ancre.

Recherche attend une base corrigée compatible, sans redépôt identique.
Aucun run mandaté par ce rattachement, aucun vert auteur transféré, aucun
changement de file ; correction ancre et ses preuves antérieures conservées.


### Occurrence train lexical — 06:34:05

Transmission du propriétaire : train officiel
pusher-20261203-061821-143-emb-lexical-backend-02-12+1,
tête 8d1bc3cc69, navigateur 115/2/0. Signature ancre dans
navigateur.log:541-542 (trace également référencée à 573) :
hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction,
dataset.lit non vrai pendant 20 secondes, message le-fil:0,
réseau achevé, en vol [] et erreurs []. La seconde signature, carte
avancement attendant une entrée chat, reste distincte ; aucune causalité
lexical, TTY ou commune aux deux refus établie.

Archive PC transmise :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-063405 ;
complete-manifest, 19 fichiers, SHA
c344eea4e30f985c7773eb47af49fb120b3818a8d428beca2c53c241875ab502.
Conformité rapportée par le propriétaire, sans réhachage indépendant ED.
Les stdout communs dupliqués sont conservés sans prétention de bruts
indépendants par test (limite du ticket outillage 1df6c51cad).

Isolé automatique 6ce1aeae4a encore en cours au moment de la transmission :
pas de verdict anticipé, rejeu ou redépôt manuel. Source corrective
66efd990ed inchangée, aucun de ses verts attribué à ce train.


### Isolé lexical — résultat officiel 06:48:43

Transmission du propriétaire : passe isolée 6ce1aeae4a ROUGE, 115/2/0.
L'ancre échoue encore sur dataset.lit (navigateur.log:557-558).
L'autre refus, atelier_fichiers::the_context_gauge_says_what_weighs_on_hover
(log:508-509), précède son scénario : PRETE attend la conjonction
#send non disabled et #lien flux ouvert pendant 20 secondes. Ce n'est
pas un échec d'assertion de jauge et aucune cause commune n'est établie.
La carte avancement est verte à la ligne 480 dans cet isolé ; le rouge
carte du train précédent reste conservé, sans causalité transférée.

Archive instantanée transmise : 18 fichiers, PC
~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-064843/manifest.json,
SHA 5a1bd54f852488a1cc54501b75fbb676caf6ddda8c7262284a84b5504e727e08,
scope validation-xzfkgw39. Pas de réhachage indépendant ED déclaré.
La classification finale de file n'était pas encore observée à la
transmission : aucun rendu déduit du seul résultat de passe, aucun
rejeu ou redépôt manuel. Source corrective et qualification antérieures
inchangées ; aucune clôture ni attribution au lot lexical.


### Train lexical — occurrence officielle 07:05:52

Transmission EMB : train 0ebdc5515d, navigateur 115/2/0.
Même témoin historique hive_task_thread, log:581-582 : dataset.lit du
message 369bf5f6f434/le-fil:0 non observé pendant 20 secondes ; en vol []
et erreurs []. Le refus relais/cible_effective (log:532-533) est un PRETE
avant relais, transmis à CP/TTY ; aucune cause commune établie.

Archive PC transmise : 18 fichiers,
~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-070552/manifest.json,
SHA e5de6d360417bf191a082171b68e2c03d0ac1f2bca14b32c5c01be4daada1c34,
scope validation-got1qa2j. Référence sur transmission du propriétaire,
sans réhachage indépendant ED. Isolé automatique 6c4090abde démarré à
07:05:56, encore en cours à la transmission : aucun verdict anticipé.
Source corrective 66 absente de ce train, aucun de ses verts transféré,
aucun test, redépôt manuel ou changement de file pour ce rattachement.


### Clôture du suivi de passe EMB — 07:20:35

Transmission EMB : isolé 6c4090abde ROUGE 115/2/0, puis lot rendu par le
pousseur au second rouge, même tête, sans rejeu manuel ; absent de queue
et de landed selon ce relevé. Les deux échecs de cet isolé sont différents :
arbre/PRETE six_onglets (log:507), conversation inconnue avant focus
(log:531). Ancre et relais ne figurent pas dans ses échecs. Cela n'efface
pas l'occurrence ancre de 07:05 et ne qualifie pas le correctif 66, toujours
absent ; aucun de ses verts transféré.

Archive PC transmise :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-072035,
18 fichiers, SHA manifeste
47b820831d3823e70500ec9831e21d1818c3411d867af2ac0d22b940c7785341,
scope validation-20_5bis0. Pas de réhachage indépendant ED. CP, Recherche
et TTY avisés par EMB ; aucun nouveau rejeu, redépôt ou changement de file.
Le présent suivi de verdict est terminé, le ticket ancre reste ouvert.


### Isolé TTY — occurrence officielle 07:56:01

Transmission TTY mandatée par Lucie : isolé
d44ad82fb5d38ce70510b1b662932459574449bb, navigateur 116/1/0.
Seul rouge : témoin historique hive_task_thread, log:541-542,
dataset.lit non vrai pendant 22 secondes / 20 secondes de calme,
message humain visible, enVol [] et erreurs []. Aucune causalité TTY
ou Usage établie.

Archive séparée PC et locale transmise :
archives/tty-question-restart-isolated-20261203-075601,
27 fichiers, 1982488 octets, zéro écart selon TTY ; manifeste
5512e7cd2c32d3bd055975e1c731e35f832c62a9059d10b3f34ed4d6edfed7ff,
scope validation-2gygrbdr entière. Aucun réhachage indépendant ED déclaré.
Rapport : docs/tty/03-12-2026/03-preuves-du-train-navigateur-question-usage.md,
branche tty-restart-browser-proof-03dec, pin 09a3ca8831.

Disposition officielle transmise : maintenu en file à 07:57:29,
instable 1/2 ; nouveau train 44d075984d avec Usage. Pas de verdict
anticipé pour ce train, aucun run ou redépôt manuel. A2 inchangé ;
aucun vert du correctif ancre transféré, ticket toujours ouvert.


### Seconde ronde TTY/Usage — 08:13:45 et rendu 08:30:12

Transmission TTY : train officiel
44d075984d8b9f5f19c135afd63f5189fbce549e, 119/1/0 à 08:13:45.
Unique rouge : ancre dataset.lit non observée pendant 20 secondes,
navigateur.log:544-545. Trois témoins Usage verts aux lignes 460-462 ;
aucune causalité TTY/Usage établie.

Isolé 4b066cee62 à 08:30:12, 116/1/0, signature différente :
worktrees::tests::un_worktree_attache_parait_sous_depots_sans_recharger_la_page,
PRETE avant actions (log:504-505), transmis à CP. L'ancre n'est pas dans
ses échecs ; cela ne prouve pas sa correction et n'efface pas le train.
Disposition officielle rapportée : TTY rendu au second rouge, même tête,
absent de queue et landed, returned:35647.

Rapport TTY 3d61481c59. Archive ensemble PC/local transmise :
archives/tty-question-restart-round2-20261203-081345/root,
57 fichiers / 5428373 octets, zéro écart selon TTY ; manifeste
14acb5f4cc20e77b04c85e877782562918b45012256724288180ab439b12d735,
isolé validation-tye9bsaq. Pas de réhachage indépendant ED déclaré.
Aucun run, redépôt, reprise L1 ou changement A2 mandaté par ce suivi ;
qualification du correctif ancre distincte, ticket toujours ouvert.
