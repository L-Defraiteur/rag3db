# Partage mémoire par imports — témoin natif du4décembre

## Verdict

Source033686b424a67e6817e3e33f7c6c5075f6494bcd, base master
d5beef3300d43ff3155ad9dcd2a75409dd3e7bda. Un témoin natif exécuté :
two_project_tasks_share_sourced_memory_and_a_third_has_no_reader,
1passé/0échec/0ignoré en7.63s ;3556autres tests filtrés, NON JOUÉS.
Inventaire préalable :1test exact. CallbackLlm/MockLlm, aucun fournisseur.
Aucun gabarit global ou ACL modifié ; uniquement le témoin et son ticket.

A/B : deux vraies tâches du même parent avec set_task_project(shared),
agent_key distincts. Backend memory synthétique désigné par chemin absolu ;
imports explicites de quatre outils nécessaires au parcours : put_fiche,
put_source,get_fiche,select_sources. Ces quatre capacités sont offertes à
A et B ; le témoin ne prouve pas que B a des droits de lecture seule.
Le vrai chat_turn transmet opts.tools au modèle double et reçoit ses appels.
A écrit fiche et Source via cette boîte ; result.uuid et validation.accepted
sont vérifiés. La fiche désigne le chemin source et cible/révision/plage
synthétiques ; ce n'est pas une relation Fiche→Apport→Source qualifiée.

L'hôte est détruit puis recréé : registre des tâches et chats relus depuis
leurs dossiers privés. La clé B est préservée. B reçoit sa propre boîte,
relit la fiche et sélectionne sa Source par chemin ; le contenu source est
vérifié. Aucun historique de conversation de A transmis à B. La trace conserve
l'auteur agent:synthetic-a sur la fiche lue par B ; les données sont sur disque.

C : vraie tâche d'un autre parent et projet other, sans import mémoire.
Le callback constate get_fiche absent de opts.tools ; il tente néanmoins
get_fiche avec le nom identité connu synthetic-project-fiche. Refus réel :
{"error":"unexposed tool get_fiche"}, aucun contenu fiche dans le résultat.
Ce test n'est ni un ACL de projet ni une énumération de tous les chemins
d'accès : il prouve la frontière de cette boîte d'outils sans import.
Un C explicitement autorisé par import n'a pas été testé et ne peut pas être
déclaré interdit par son seul projet. Les lignes portent _project=default :
set_task_project n'a pas été démontré comme partition de données mémoire.

## Portée et dépendances

Le blocage du gabarit code sans import, vu dans055d3b6157, se résout dans
cette fixture par le mécanisme d'import DÉJÀ existant. Pas de nouvelle mémoire.
Le ticket historique de rappel privé agent reste ouvert et distinct d'un
partage projet explicitement autorisé. Aucun rappel automatique, identité
stable après nouvelle tâche, révocation, recall sémantique ou TTY natif
n'est qualifié. Aucun modèle d'embedding appelé : backend plein texte seul,
vecteurs en dette explicitement annoncés dans les journaux.

Archi porte séparément résolution racine/projet et présence. Le contrat
encore requis est l'association d'une session à une mémoire autorisée et
l'exposition de ses imports après résolution. Un pair visible n'est pas un
destinataire qui a reçu un message, ni un lecteur autorisé de sa mémoire.
Pas de mailbox réelle ou de transport intersessions testé ici. Aucun code,
profil ou mémoire personnelle/professionnelle consulté.

## Recette et refus conservés

Témoin poussé avant essais. Sur luciepc, target de session unique conservé,
garde commune réelle, lib existante du magasin2589c50f, features
--no-default-features --features daemon,code,rag3db-native ; cargo locked/offline,
j8, poste cpu, Max32G/high0/CPU400%, timeout1200 pour chaque commande bornée.
Le dernier driver fait --list puis exige le nom exact avant le jeu exact.
Pas de rebuild C++, aucune installation de service. Tous les jobs sont terminés.

Les erreurs de recette/harnais restent conservées, jamais qualifiées comme
rouges produit : deux sorties0test (features manquantes), --list sans lib
exportée refusé, unused variable sous -D warnings, juge ok racine incorrect,
nom get_source inexistant (la primitive existante est select_sources).
Les diagnostics ont précédé les corrections de harnais, publiées avant jeu.
Pas d'invariant produit A/B/C observé rouge et réparé ; cette fixture est une
qualification du raccord existant, pas la preuve rouge/vert d'un correctif.
Aucune relance après le vert final, aucune passe globale ni dépôt pousseur.

## Reprendre et preuves

WT PC : /home/lucied/git_workspaces/memoire/04-12-2026-memoire-projet-droits.
Branche : cx-memoire-projet-droits-04dec-r1 ; source test033686b424a67e6817e3e33f7c6c5075f6494bcd.
Ticket : docs/memoire/tickets/2026-11-21-l-equipier-ecrit-sa-memoire-mais-ne-la-relit-jamais.md.
Preuves PC : /home/lucied/.cache/rag3weaver-build/cx-memoire-projet-droits-04dec-r1/.
26fichiers avec scripts, journaux, inventaires, sources et retours, SHA256SUMS
6f43e2409f6857fc3b14a0e4859279b4e3941deda4aadc7969b3d0c6de54b48b.
Le journal final premier-invariant-v4.log et natif-v4-source.txt portent le
verdict et la source ; natif-v4-rc.txt=0. Aucun transfert vers tablette.
Ne pas relancer une passe identique : coordonner le contrat de partage explicite
avec la résolution/présence d'Archi, puis traiter le rappel privé séparément.
