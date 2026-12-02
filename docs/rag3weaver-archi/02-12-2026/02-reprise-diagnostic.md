# Reprise archi — diagnostic avant rejeu

Lecture sur origin/master de la passation03 du 2 décembre, du rapport archi01
(sections Reprendre et Tickets), de docs/README et de la procédure push.
L'autorisation de reprise du 2 décembre remplace l'arrêt historique du 17 novembre.

Premier travail : ticket
`docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md`.
Les preuves et limites sont consignées dans ce ticket. Aucun test ou build rejoué
pour ce diagnostic initial. Le processus archi de l'ancienne passe n'apparaît plus
au relevé ciblé de ses lignes de commande ; son WT est propre et détaché à8deb.
Aucun arrêt ou nettoyage effectué.

## Dépendances et pousseur

queue/log/landed lus à luciepc. Aucun witness-hosts-close-2 déposé/atterri : le
script a explicitement refusé le dépôt. B1 est atterri : source d0c7ceba12b1848944b5c0e167f27fe91d0e192b,
commit40349ae6e695e0ff10b091af70c97faf25060839 vérifié ancêtre d'origin/master.
check-features-nect4r est actuellement repris en train ; ne pas toucher sa file
ou son target. tool-output-handles-2 dépend de la fermeture des bases ; B2 sera
repris après la priorité actuelle. Aucun ancien GO, END ou coupon réactivé.

## Reprendre

WT privé tablette : /home/lucied/git_workspaces/archi/02-12-2026-witness-diagnostic,
branche cx-archi-witness-close-diagnostic-02dec-r1, base origin/witness-hosts-close-2.
L'arbre principal de Lucie et ses fichiers non suivis sont préservés.
Prochain pas : diagnostic Cargo ciblé avec journal conservé sur luciepc, dans un
WT/target privé, sous poste cpu et lib-des-passes épinglée ; puis analyse du flux
carte/answer. Aucun rejeu complet avant diagnostic, aucun service réel requis.

## Diagnostic ciblé admis dans la file du poste

WT privé créé aussi à luciepc au même suffixe, détaché au SHA documentaire
9d483e9497f2d57c75251ad84c8f1584f08ee400 (code strictement8deb), sous-module
initialisé à82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Target exclusif : ~/.cache/rag3weaver-build/archi-witness-close-02dec-target.
Lib épinglée : rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
Commande : poste cpu -- timeout20m python3 -B scripts/cargo_garde.py check -j8
--tests --no-default-features --features rag3db-native,daemon ; POSTE_MEM_MAX=32G.
Journal exclusif : ~/.cache/rag3weaver-build/archi-witness-close-02dec-native-daemon-diagnostic.log.
Au relevé de20h29, poste PID3346797 attend depuis20h27m52, après PID3346173 ;
aucune compilation encore commencée. L'attente ne vaut ni vert ni rouge.
La commande garde son rc dans la ligne DIAGNOSTIC_RC du journal, sans dépôt,
rejeu ou correctif automatique. Les autres consommateurs du poste sont préservés.

Piste navigateur, non démontrée : TaskThread charge le fil et l'état mailbox/waiting
par deux lectures HTTP distinctes. La conclusion rendue n'atteste donc pas à elle
seule la dernière projection de la carte. Garder l'assertion et distinguer course
entre réponses/état hôte/contrat de publication avant toute correction.
