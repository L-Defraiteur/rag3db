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

## Composition ciblée message puis mémoire —5décembre

Suite autorisée : réemploi du contrat échange45672ba9c1/rapportArchi19
(7c1aac3b37) et de la qualification imports033686b424. WT mémoire distinct,
aucun chemin partagé d'Archi modifié. Vraies tâches de fixture explicitement
associées, même racine synthétique, déclaration locale task_exchanges.json.
Pas de rejeu des lots isolés/TTY. A écrit fiche/source, découvre B et lui
envoie seulement le nom de fiche ; B doit lire par imports, nouvelle tâche D
sans historique aussi, C sans import reste refusé. Présence ne vaut pas droit.
Témoin prépublié dans chat/tests/project_memory_exchange.rs avant jeu ;
premier invariant manquant conservé sans correction produit ni contournement.
Aucun Sairen, mémoire personnelle, fournisseur ou service partagé/tablette.

Relecture statique avant compilation53cef : le reçu de présence du message
est conservé comme booléen, pour ne pas déplacer la mailbox JSON encore
empruntée. Correction de harnais seulement, aucun essai encore exécuté.

c9c836d500 : inventaire1test compilé ; jeu interrompu AVANT Running unittests.
Relecture de l'admission : le graphe builtin at_turn_start.json déclare un
scout small blocking. Sans surcharge privée off, le contrat zéro fournisseur
n'est pas garanti. STOP du seul driver racine, nettoyage confineur attendu ;
journaux conservés. Correction de fixture avant tout nouveau jeu : recopier
le graphe de début de tour dans la config temporaire et déclarer scout off,
comme le montage Archi qualifié. Aucun graphe produit ou droit global changé.

b58669 :0/1/0 en0.01s, arrêt avant tâches : répertoire memory privé non
créé avant manifeste_jouable (symlink graphs exige parent existant). Cause
harnais vérifiée dans gabarits.rs107-117 ; créer ce répertoire synthétique
avant montage. Aucun invariant message/mémoire exécuté, aucun défaut produit
inféré. Portéevf1oha7_ ROUGE101/restes[]/nettoyé ; premier STOPtw7o8ak9
ROUGE143/descendants stoppés/restes[]/nettoyé, conservé sans le repeindre.

Composition6980627760 acquise :1/0/0 en3.93s, portéewctmtbus VERT0/restes[]/
nettoyée. A écrit fiche/source et envoie un nom sans réponse via référence
list_project_peers ; B lit get_fiche/select_sources avec ses imports. D tâche
neuve sans historique retrouve ces deux résultats ; C sans import est refusé
malgré le nom connu. Aucun ACL par présence inféré, pas de TTY rejoué.
Rapport05-12-2026/01-message-puis-memoire-sourcee.md.24pièces PC manifest
0e23a5a7920f1d12f79dacef377f71999d3a999831b17df4c5e441834e66e7c5.
Montage incomplet nodes/previous_step : avertissement carry-over/repli Rust
consigné, porteur mémoire si une suite doit qualifier le crochet ; aucun
succès de ce crochet déclaré ici. Rappel automatique privé toujours ouvert.


## 5 décembre — raccord TTY/projet vers lecture mémoire autorisée qualifié

Source13d9aafbe6f789b7a00356dce917b064e2f687cd/basefc6abb7bb9,
branchecodex/tty-project-memory-05dec ; rapport docs/tty/05-12-2026/08-tty-projet-et-memoire-sourcee.md.
UNE passe1/0/0,7.98s : A prépare par imports réels, nouvelle tâche D depuisTTY
sans projet préassigné, choix humain corrélé→graphe→Borealis en tâche/registre,
puis vrais get_fiche/select_sources rendent fiche+Source avec révisionGit réelle.
ClésA/Ddistinctes, premiercontexteD sans réponse/consigneA, aucune histoireAinjectée.
Imports4 explicites hérités du manifeste autorisé, pas accordés par projet/présence ;
pas ACLprojet ou lectureseule prétendue. Client/runtime inchangés, isolés non rejoués,
carry-over fallback Rust du banc conservé NONqualifié. Preuves/manifest au rapport,
serveur fermé et gardeVERT/restes[]nettoyétrue. Pas de Sairen/fournisseur/déploiement.
