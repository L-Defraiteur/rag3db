# Fermeture des hôtes de témoins et carte d'accord : deux défauts distincts

## Résultat qualifié par l'auteur

Source `ff37c8a5d6e2109e7054adf42ad8eb6c583246f0`, branche
`cx-archi-witness-close-02dec-r2` : trois témoins exacts, **3 succès, 0 échec,
0 ignoré**,12.89s, sous poste cpu et confineur32G. Portée
`validation-bdrsrwgh` : verdict VERT/code0/restes[]/nettoyétrue.

1. `daemon_host::teammate_tests::witness_hosts_close_their_bases::a_witness_host_closes_its_bases_when_its_witness_ends` ;
2. `daemon_host::ide_card_tests::late_mailbox_reply::a_late_mailbox_reply_never_reopens_a_closed_approval` ;
3. `daemon_host::teammate_tests::the_page_of_a_task_follows_its_teammate_and_answers_its_approval`.

Jeu : `rag3db-native,code,daemon,navigateur,token-count`, sans features par défaut ;
`RUST_TEST_THREADS=1`, Cargo-j8. Aucun modèle réel, service partagé ou opération
réservée à Lucie. Le troisième témoin garde ses assertions originales.

Ce résultat n'est pas une passe complète ni un atterrissage. Le contrôle final
check_features doit porter sur la tête documentaire de ce rapport, propre,
avant dépôt `witness-hosts-close-2` ; la passe complète revient au pousseur.
L'attestation8/8 antérieure surd0bc n'est pas réattribuée à une autre tête.

## Correction de configuration

`chat_qui_code::hote` n'existe que sous tests/Unix/code. Son registre de fermeture,
son champ, son initialisation et son constructeur avaient seulement cfg(test) :
sous native/daemon sans code, le constructeur devenait inutilisé et warnings=deny
refusait le paquet. Le même cfg est désormais porté par toute cette fixture ;
aucun allow ni usage factice. La fermeture ajoutée par8deb et l'arrêt de la boucle
sur shutdown sont conservés.

Rouge détaillé9d483/code8deb : rc101, SHA journal
`f275d3b58e3674bdceaab7997ccb6c89625e4bc48934bd29488428b56f0e2043`.
Après correctiond0bc : check_features8/8, arbre propre ; journal
`d90f74d062de2c44b37ed73400365e009f367987fb360555c9e0e09603a6cf28`.
Les premiers rouges du témoin de fermeture (e0b342 avant8deb) restent conservés.

## Diagnostic navigateur

La lecture mailbox/waiting et celle du fil sont deux HTTP distincts. Un nouveau
témoin retient de vraies réponses acquises avant l'accord, laisse une lecture
récente fermer la carte, puis délivre les anciennes. Sur661ed4, la carte réouvre
alors que l'hôte n'a plus de question : active=true, state=open, newer=2 ; un échec
sur l'assertion finale,4.94s. Journal
`bbd93e67b692ae9d547669396cebdf9fd8ff7d2d194eea53ca92340ebbdbb04e`.

TaskThread garde désormais une génération de lecture, comme l'époque du chat :
seule la lecture courante peut remplacer sa projection ou son erreur. Sa fin de
vie invalide les réponses en vol. La reconnexion d'ED (PR1171) reste présente.
Le bundle canonique est régénéré et contrôlé octet pour octet ; app.js
SHA256 `8813c9beef4c6e5362960411259a298611697f808f4a5dbe7e4dfeb1628ccd76`.
app.css et flux-worker.js restent inchangés.

Le rouge historique du navigateur n'avait pas enregistré l'ordre des réponses :
on n'affirme pas sa causalité exacte. Le nouveau témoin prouve un défaut réel
vers le même symptôme ; lui et le scénario historique passent sur le correctif.

## Les essais refusés restent rouges

- cc7f, recette sans token-count : installation de fixture refusée avant la page,
  un échec0.96s ; pas un rouge fonctionnel UI. Journal
  `0a11d4d938e590d28b8a62f136275790f8e5db9ca935690e5d108a2adb61e53c`.
  Recette corrigée après lecture de l'erreur, harnais précisé avant nouvel essai.
- 0d0d : TSX corrigé mais bundle non régénéré,1 succès FD/2 échecs navigateur,
 13.15s. Journal `9e4242041343f5245aa785493c28bbcb349ee4f23ce742fc588a332e2ed09fa9`.
  ide_bundle --check confirme le désaccord app.js seul avant sa régénération.

Journal des trois verts :
`a9e5c61c063a112972febbeea9cad94152712de1ae3d7ff0d63da12d06391fe4`,
réhashé identique PC/tablette. Journaux sous ~/.cache/rag3weaver-build/
archi-witness-close-02dec-* à luciepc ; copies tablette sous
`~/.cache/rag3weaver-build/archi-witness-close-02dec-proofs/`.
Aucun ancien rouge supprimé ni converti en vert.

## Reprendre et déblocage de Codeparsers

WT privé sur les deux hôtes :
`~/git_workspaces/archi/02-12-2026-witness-diagnostic` ; branche r2 ci-dessus.
Target unique PC : `~/.cache/rag3weaver-build/archi-witness-close-02dec-target`.
Lib épinglée des témoins :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.

Branche neuve après repose sur master ; range-diff de la première reprise :
5patches identiques et un déplacement de contexte dans nouveautés seulement.
Pas de force push, aucun arbre principal changé, aucun target/verrou d'autrui
repris. Les anciennes branches et le WT g0 restent préservés.

Ticket ouvert :
`docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md`.
Après check_features final, déposer au pousseur avec témoin FD/lib et suites
supplémentaires e2e_demon_hote,e2e_tty. Relire tout refus avant un nouveau dépôt.
Codeparsers est averti mais reste bloqué : vrai déblocage seulement après ligne
landed du lot et commit vérifié ancêtre d'origin/master fraîchement fetché,
puis lui transmettre le commit intégré et le verdict du pousseur. Fermer le ticket
par un lot docs après cet atterrissage ; pas de clôture anticipée.
