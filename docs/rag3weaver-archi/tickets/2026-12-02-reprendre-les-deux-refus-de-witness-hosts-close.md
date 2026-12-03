# Reprendre les deux refus de witness-hosts-close-2

- **État** : en cours, diagnostic des preuves avant tout rejeu
- **Famille** : produit
- **Gravité** : blocage de la qualification de la fermeture des bases des témoins
- **Atteignable en service** : non pour la fuite de fixtures ; la carte d'accord concerne l'IDE
- **Touche rag3weaver** : oui, daemon_host et sa qualification
- **Pour** : archi
- **Signalé par** : Lucie à la reprise du 2 décembre ; rapport archi du même jour, sections Reprendre et Tickets

## Preuves lues

Source 8deb1083db7e65d65fb5b5f5cbb5e8043a2a526b, non déposée au pousseur.
Sur luciepc, sous ~/.cache/rag3weaver-build/ :

- archi-whcp-run.out SHA256 834d98d5a866a552bec58173c28fafb4e4c982c024f5f9f080dc21d5380031d5 ;
- witness-hosts-close-2-nav.log SHA256 46ed8546414a0060b109fbb69b141d76df3a8e44fec96a7ed34f4d794adc753d ;
- cf-witness-hosts-close-2.log SHA256 71fa041ff8988d9f5a0c24b8652c0c17d963e99cbe81630a8f6c3649e5f84b84.

La lib compte 3484 réussites, 143 ignorés (ces derniers ne valent pas verts).
Les quatre suites e2e comptent 27/7/36/30 réussites. Le navigateur compte
111 réussites et un échec : the_page_of_a_task_follows_its_teammate_and_answers_its_approval,
assertion « the card goes once answered », true au lieu de false, ligne2948.
La commande a été exécutée et sa conclusion affichée avant cette assertion ;
l'absence de carte n'a pas été observée. Cause non attribuée : ordre des publications,
état UI ou défaut du contrat restent à distinguer. Ne pas convertir cela en flake sans preuve.

check_features passe sans-feature puis daemon, refuse rag3db-native,daemon.
Le lanceur ne fixe pas CHECK_FEATURES_LOGS ; check_features redirige alors Cargo
vers /dev/null. L'erreur détaillée n'est donc pas dans ce journal. Aucun diagnostic
certain de compilation ne peut se déduire du seul nom du jeu refusé.

## Reprise et critères de fin

Préserver ces journaux ; obtenir une erreur détaillée sur la source exacte avec
le seul check Cargo du jeu refusé, sous poste cpu, -j8 maximum, lib épinglée et
target privé. Ce diagnostic n'est pas un rejeu complet de qualification.
Ensuite témoin rouge poussé avant correction, vert sur SHA fixé ; pour la carte,
étudier le flux et les états avant de modifier attente ou assertion.
Garder la fermeture des bases et ses anciens rouges ; ne pas fermer ce ticket
avant les deux refus expliqués et corrigés/qualifiés, puis l'atterrissage vérifié.
Le lot tool-output-handles-2 attend ce correctif. Les opérations de Lucie restent en attente.

## Rouge détaillé avant correctif de portée

Le diagnostic ciblé sur9d483e9497f2d57c75251ad84c8f1584f08ee400 (code8deb)
finit DIAGNOSTIC_RC101 : méthode closes_with_its_witness inutilisée dans
rag3db-native,daemon sans code, warnings=deny. Journal conservé sur les deux hôtes,
SHA256 f275d3b58e3674bdceaab7997ccb6c89625e4bc48934bd29488428b56f0e2043 ;
local ~/.cache/rag3weaver-build/archi-witness-close-02dec-proofs/native-daemon-red.log.

Correctif de portée préparé après ce rouge : champ, initialisation, registre TLS,
Drop et constructeur de fixture prennent le même cfg(all(test,unix,feature="code"))
que leur seul utilisateur chat_qui_code::hote. watched_by_its_witness reste une
entrée sans effet ailleurs ; fermeture production inchangée, aucun allow(dead_code).
Témoin de compilation : la même commande native/daemon ; témoin de comportement :
a_witness_host_closes_its_bases_when_its_witness_ends, déjà vu rouge avant8deb.
Le refus navigateur reste ouvert et distinct, aucune qualification anticipée.

## Témoin discriminant navigateur préparé

Nouveau témoin séparé a_late_mailbox_reply_never_reopens_a_closed_approval :
retenir une vraie réponse HTTP mailbox acquise avec la carte ouverte ; laisser
une réponse plus récente fermer la carte après sa réponse ; délivrer l'ancienne
et vérifier qu'elle ne réouvre pas la carte. Pas de mailbox inventée, aucun sleep
ajouté ; le témoin ferme son serveur avant son assertion finale. Ce scénario
reproduit une course possible de TaskThread ; il n'attribue pas rétroactivement
la cause du vieux rouge, dont les réponses HTTP n'ont pas été enregistrées.
Produit UI inchangé. Le témoin est publié avant sa première exécution.

## Première exécution navigateur : recette refusée avant le scénario

Surcc7f97cf0cfadc8c3d3c119a343bfaa6fa4a7123, jeu
rag3db-native,code,daemon,navigateur : compilation réussie, un test échoue en0.96s
à l'installation de la fixture (atelier_fichiers.rs:868), avant toute page.
Cause explicite : token-count absent pour le découpage granite-278m. Code Cargo101,
confineur1 ; preuve validation-d7bzafbv. Ce résultat n'est PAS le rouge recherché.
Journal SHA256 0a11d4d938e590d28b8a62f136275790f8e5db9ca935690e5d108a2adb61e53c,
copié à la tablette avec contexte+rc avant toute correction produit.

Recette corrigée : ajouter token-count, aucune activation d'embarqueur.
Le harnais est précisé avant la nouvelle tentative : retenir toutes les lectures
mailbox démarrées dans le même lot de notifications, pas arbitrairement la première
(TaskReview lit aussi cette route). Attendre que leurs corps soient acquis avant
la fermeture ; délivrer ensuite toutes ces anciennes réponses. Produit inchangé.
Le premier refus et les anciennes preuves ne sont pas repeints.

## Rouge fonctionnel navigateur vu avant le correctif UI

Source661ed4e8f2982ff7c55007af31a91701e6607aab, recette avec token-count :
UN test, 0 succès/1 échec/0 ignoré,4.94s. L'hôte n'a plus de question ouverte,
une réponse récente a fermé la carte, puis les réponses anciennes la réouvrent :
{"active":true,"cards":[{"id":"aee208886e6a/doc:0","state":"open"}],"newer":2}.
Assertion finale vraie au lieu de fausse ; pas une erreur de harnais. Journal
SHA256 bbd93e67b692ae9d547669396cebdf9fd8ff7d2d194eea53ca92340ebbdbb04e
conservé et réhashé sur les deux hôtes avant le correctif UI ; portée
validation-vjw8ajdz. Le refus précédent sans token-count reste distinct.

Correctif préparé après ce rouge : génération de lecture locale dans TaskThread,
comme l'époque de lecture du chat. Réponse et erreur dépassées ignorées ; fin de
vie/changement de tâche invalident les anciennes lectures. Aucun filtrage de carte,
aucune attente allongée, témoin inchangé ; reconnexion d'ED conservée.
Le vieux rouge n'a pas enregistré l'ordre de ses réponses : sa cause historique
exacte n'est donc pas affirmée. Le défaut reproduit explique un chemin réel vers
le même symptôme ; le témoin d'origine doit aussi être rejoué sur le SHA final.

## Qualification0d0 : fermeture verte, ancien bundle encore servi

Sur0d0db1c3f04cfab59216ea3bda868da6c724c5a4 : trois exacts,1 succès
(fermeture des bases),2 échecs (navigateurs),0 ignoré,13.15s.
Journal SHA256 9e4242041343f5245aa785493c28bbcb349ee4f23ce742fc588a332e2ed09fa9
copié avant nouveau changement ; portée validation-q561msge. Le témoin FD est
vert, mais le lot n'est pas qualifié ni déposé.

Cause de ces deux échecs après modification TSX : le bundle commité n'avait pas
été régénéré. build.rs embarque templates/ide/app, pas ui/ide/src directement.
ide_bundle.sh --check, dépendances du lock installées hors ligne, confirme ROUGE
app.js seul. Ce refus est conservé dans archi-witness-close-02dec-0d0d-bundle-check.log.
Régénération par le constructeur canonique, puis contrôle octet pour octet avant
nouvelle qualification ; aucune assertion affaiblie, aucun rouge effacé.

## Trois témoins verts sur le bundle effectivement embarqué

ff37c8a5d6e2109e7054adf42ad8eb6c583246f0 :3/0/0 exacts,12.89s,
fermetureFD + ancienne réponse retenue + scénario navigateur d'origine.
Portée validation-bdrsrwgh VERT0/restes[]/nettoyétrue. Journal
SHA256 a9e5c61c063a112972febbeea9cad94152712de1ae3d7ff0d63da12d06391fe4
réhashé deux hôtes. Rapport03 détaille les essais et limites.
Ticket toujours ouvert : attestation finale puis passe/atterrissage et vrai
signal de déblocage à Codeparsers attendus. Aucun vert local ne les remplace.

## Retour du pousseur le 3 décembre : conflit documentaire

Pris à02:00:56, rendu rouge à02:00:58 : la repose sur6c66ec06ef refuse
README.md ; queue/landed/log recoupés, aucun atterrissage. Reprise prioritaire
sur branche neuve cx-archi-witness-close-03dec-r4 depuis master frais.
Les deux apports README sont conservés : échéance déclarée des questions de graphe
et refus des lectures mailbox dépassées, rattaché au paragraphe des accords.
Les nouveautés entrantes sont conservées. Bundle régénéré canoniquement depuis
les sources réunies, sans reprendre le vieux bundle par-dessus master.
Les modifications Rust et TaskThread du lot sont conservées ; les apports master
(préférences, rendez-vous, langues et glob) ne sont pas retirés.
Qualification à produire sur cette tête : trois exacts FD+navigateur, bundle
--check et check_features ; journaux neufs archi-witness-close-03dec-* hors target.
Redéposer sous le même identifiant pour le rang de retour géré par le pousseur ;
aucune mutation manuelle de file. CP reste bloqué jusqu'à landed+ascendance.
