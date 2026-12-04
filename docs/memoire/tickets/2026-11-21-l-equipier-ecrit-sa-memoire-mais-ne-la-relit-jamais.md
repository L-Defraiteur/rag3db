# L'équipier écrit sa mémoire longue, mais ne la relit jamais

- **État** : ouvert, le 21 novembre 2026.
- **Famille** : produit
- **Gravité** : ce qu'un équipier a appris à la clôture d'un plan ne lui revient pas à la tâche suivante ; sa mémoire
  longue est une sortie, pas encore une entrée.
- **Atteignable en service** : oui. Tout équipier d'une tâche dont le backend déclare `bilans.memoire`.
- **Touche rag3weaver** : oui. Le pas de l'équipier (`src/daemon_host/teammate.rs`), sa frontière, et les outils de
  lecture du gabarit memory.
- **Pour** : session mémoire (96), avec archi pour le pas de l'équipier.
- **Signalé par** : c7, le 21 novembre 2026, à la lecture de la page docs/memoire/21-11-2026/01-ce-que-cet-agent-sait.md.

## Ce qu'on voit

L'équipier écrit dans la mémoire déclarée par deux chemins :

- **ses tours** : `ranger_apres_le_tour` (`rangement.rs`), avec le run `<tâche>:<parent>`, donne `put_turn` puis
  `archive_slice` passé `slice_tokens` ;
- **à la clôture d'un plan** : `file_closed_plan` (`teammate.rs`) appelle `get_fiche`, puis `put_fiche`, `put_source`
  (`session: teammate-<tâche>`), `put_apport` (section `plan`, `L1`) et `relier_apport`.

Il ne la relit jamais. Aucun `recall_fiches`, `recall_apports` ni `whois` n'a lieu à une frontière de pas ni à
l'ouverture d'une tâche. La recherche de `recall`, `frontier` et `frontière` dans `teammate.rs` et `teammate_tools.rs`
ne trouve que la boîte aux lettres.

## Ce qu'on attend

À l'ouverture d'une tâche, ou à une frontière de pas, l'équipier reçoit ce que sa mémoire sait de sa demande : les
fiches et apports qui la touchent, bornés, au même titre que le contexte qu'il reçoit déjà. L'agent est sa clé stable
`agent:<clé>` (Lucie, 25 octobre 2026) : sa mémoire le suit d'une tâche à l'autre.

## Préalables

- **L'attribution** (feu vert de c7, 21 novembre 2026) : l'hôte pose `author = agent:<clé>` sur `put_turn`,
  `put_source` et `put_apport`. Sans elle, le rappel ne distingue pas ce que cet agent a appris.
- **La forme du rappel** est à décider avec archi : un nœud déclaré du pas (tout déclaratif), un outil que l'équipier
  appelle lui-même, ou les deux. Elle est aussi à borner en jetons, puisqu'elle s'ajoute au contexte de chaque pas.

## Témoin attendu (rouge d'abord)

Un équipier clôt un plan sur un sujet et range son L1. Une seconde tâche du même agent, sur le même sujet, reçoit ce L1
dans son contexte d'ouverture, et une tâche d'un autre agent ne le reçoit pas.

## Témoin natif isolé projets et droits —4décembre

Suite du diagnostic055d3b6157 : modèle CallbackLlm dans vrai chat_turn de
vraies tâches. A/B explicitement projet partagé, C autre projet. Imports
A/B minimaux vers memory synthétique ; C sans import. Le callback vérifie
opts.tools puis demande les outils réels : écrire fiche/source, relire par B
après fermeture/réouverture de l'hôte, tentative C avec identité connue.
Aucun gabarit global ni ACL modifié. Arrêt au premier invariant non satisfait,
pas de contournement par appel backend privilégié. Un refus par absence d'import
ne prouvera pas un ACL de projet ; importer explicitement constitue une autre
politique à décider. Témoin à publier avant jeu ; seul ce test natif sera tenté
sur PC sous poste/budget, aucun fournisseur ni mémoire personnelle.

7306143411 : première commande sans features,0test/1984filtrés, pas vert.
Diagnostic avant nouvelle tentative : chat/tests est sous cfg(test,code,
rag3db-native). Recette corrigée vers cargo_magasin avec ces deux features,
même target/poste/budget borné. Montage de réouverture relu : ajouter
relire_les_taches avant contrôle de l'identité B ; with_racine_des_taches
configure le chemin sans relire le registre. Aucun invariant produit testé
à cette première commande ; journal premier essai conservé.

Seconde recette9ca39 :0/2609filtrés, toujours non jouée. Diagnostic de
l'inventaire : lib.rs conditionne daemon_host à daemon ET rag3db-native ;
le contrat de features complet est daemon,code,rag3db-native. Les deux
sorties0test et l'échec de --list sans exportSDK sont conservés comme
refus de recette, pas comme rouges causaux ni verts. Aucun invariant
A/B/C n'a été exécuté. Exiger présence du nom dans --list avant jeu.

Premier inventaire daemon87c221 : compilation refusée par -D warnings,
variable manifest inutilisée dans le nouveau harnais ligne77. Aucun test
exécuté. Diagnostic avant diff : renommer uniquement en _manifest ; garder
journal daemon-inventaire.log, publier avant nouvel inventaire. Aucun
correctif produit ni affaiblissement des warnings.

Premier jeu réel82cc9ff49a :0/1/0 en4.04s, journal premier-invariant.log.
Diagnostic avant diff : le juge exigeait un ok racine absent du résultat
graphe réussi. La trace prouve validation.accepted=true, result.uuid et
data.author=agent:synthetic-a ; aucune erreur écriture observée. Corriger
le juge vers ce contrat réel, pas une ACL. Ajouter lecture get_source par B
et référence explicite au chemin source dans la fiche pour ne pas assimiler
l'existence d'une source indépendante à la vérification de provenance.
Ce rouge de harnais reste conservé ; B et C non encore atteints.

aea126 :0/1/0 en6.02s. A écrit fiche et source ; B identité distincte
relit effectivement la fiche après réouverture. Refus suivant : unexposed
tool get_source. Diagnostic : nom inventé par le harnais, pas absence de
primitive produit ; memory expose select_sources, filtre chemin, dont le
contrat et l'usage e2e_archiviste sont relus. Corriger l'import et l'appel
vers cet outil existant. Le refus C doit se juger sur error="unexposed tool
get_fiche", pas sur un ok=false inexistant. Aucun ACL/gabarit global changé.
Les deux rouges de harnais sont conservés sans attribution produit.

033686b424 : témoin natif1/0/0 en7.63s. Outils effectifs du callback,
écritures fiche/source A, réouverture et lecture fiche+source B avec sa propre
clé, refus unexposed tool pour C sans import malgré le nom connu. Rapport
04-12-2026/03-memoire-partagee-par-imports-fixture.md ;26pièces sur PC,
manifest6f43e2409f6857fc3b14a0e4859279b4e3941deda4aadc7969b3d0c6de54b48b.
Ce verdict ne ferme pas le rappel privé ni une ACL par projet : imports A/B
explicites, C sans import. Aucune découverte de pairs, livraison mailbox ou
résolution racine qualifiée ici. Aucun correctif produit, aucune nouvelle pile.
