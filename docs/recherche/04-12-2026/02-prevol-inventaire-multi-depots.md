# Prévol RO du projet multi-dépôts — 4 décembre

Ticket orchestration `2026-12-04-travailler-a-deux-agents-depuis-une-racine-multi-depots.md`,
contrat49968245e8 et correction de périmètre Lucie relayée par C7.
Branche Recherche `recherche/attached-repository-routing-04dec-r1`, source
cc36b06e88 avant ce rapport ; produit d433b7aa9c/SCPed118b2c7f conservés.

## Périmètre et topologie réellement observés

Source opérationnelle **SOURCE_TABLETTE**, parent hors Git, chemin conservé
seulement dans les preuves privées PC. Exception autorisée : métadonnées des
Git de cette racine en lecture seule sur lucie-tablette. Script d'audit et
analyse/proofs sur luciepc ; script transmis en flux, aucun fichier d'audit
persisté sur tablette. Aucun contenu métier extrait/publié. Git avec
GIT_OPTIONAL_LOCKS=0, GIT_NO_LAZY_FETCH=1, protocol.allow=never ; aucun fetch,
checkout, status lisant les fichiers, branche modifiée, modèle ou index lancé.

La copie professionnelle PC n'est PAS la source : découverte préliminaire
avant correction conservée mais exclue. Les 40 enfants de cette copie ne
sont pas les chiffres ci-dessous. Premier balayage tablette exploratoire :
63 occurrences avant cap20000dossiers ; conservé et EXCLU du total final.
Méthode finale par frontières Git : tous enfants directs, conteneurs hors
Git bornés, sous-modules déclarés ; pas de parcours complet de chaque corpus.

Stockage source/tablette : btrfs, environ **205.61Gio disponibles**. Cache et
répertoire de données d'index par défaut observés sur PC : même filesystem
btrfs, environ **172.77Gio disponibles** (une seule réserve, pas deux).
Calcul d'inventaire Git sur tablette, traitement des métadonnées/preuves sur
PC. Le transport des sources vers le futur moteur et la localisation exacte
du TTY/hôte/modèle de SON parcours ne sont pas attestés par cet audit. Les
services présents sur PC ne prouvent pas qu'un TTY particulier les utilise.
Aucun doublon du parcours ChatGPT/server : TTY en est le seul porteur.

## Inventaire opérationnel borné : occurrences et dépôts distincts

| Mesure tablette | Observé |
| --- | ---: |
| Occurrences Git directes recensées | 267 |
| Répertoires Git communs distincts | 18 |
| Marqueurs .git dossiers / fichiers pointeurs | 18 / 249 |
| Chemins rapportés par worktree list, dédupliqués | 272 |
| Dont hors de la racine autorisée, non inspectés | 5 |
| Groupes de même distant public + HEAD observé | 15 groupes de 2 |
| Paires répertoire Git commun / HEAD distinctes | 252 |
| Collisions de basename dans ce relevé | 0 |
| Gitlinks de sous-modules aux HEAD observés | 0 |
| Liens symboliques suivis | 0 |

Le partage d'un Git commun distingue contenu/dépôt et occurrence. Deux
worktrees restent deux racines/cibles même si dépôt et SHA sont identiques.
Les quinze doublons sont des candidats de déduplication dépôt/révision, pas
quinze références de tâche à fusionner ni des autorisations transférables.
Le relevé montre267liens suivis au sens Git(mode120000), un par occurrence ;
leurs cibles ne sont pas lues depuis les blobs. Dix-huit liens supplémentaires
observés dans les conteneurs restent non suivis. Aucun lien n'accorde accès
à un autre périmètre. « suivis Git » ne signifie pas traversés par l'audit.

Limites explicites :1894conteneurs parcourus, profondeur5 hors frontières,
49branches de conteneurs arrêtées par profondeur et2 exclusions techniques.
Dépôts imbriqués indépendants à l'intérieur d'un dépôt non recherchés
exhaustivement ; bare sans marqueur.git non qualifiés. Zéro gitlink dans les
HEAD lus ne prouve pas absence dans une future release. Aucun fichier non
suivi/propreté métier inspecté. Aucun changement de HEAD/index/config/refs
packées/FETCH_HEAD observé aux empreintes avant/après les lectures par
occurrence ; ce n'est pas une transaction globale ni une preuve contre un
travail concurrent ultérieur. Toutes les requêtes Git de dépôts ont rc0
(sauf branche détachée attendue si présente), pas d'erreur d'inventaire enfant.

## Révisions : aucun repli sur une vieille référence

Onze dépôts logiques ont une référence release connue localement, sept
n'en ont pas. Cela correspond à250occurrences avec ref et17sans. **Zéro
fraîcheur attestée** : aucune opération réseau de Recherche. Pour server,
remote configuré et ref locale observés, mais fraîcheur toujours inconnue.

Pour chaque future indexation, TTY vérifie le remote configuré choisi, fait
un fetch explicite de release et conserve rc/date/SHA du résultat reçu. Il
ne choisit la révision que si fetch réussi et commit exact obtenu. Réseau
refusé, branche absente ou réponse invalide : état explicite et STOP de cette
cible, sans HEAD courant ni ancien origin/release de secours. Préserver le
checkout de Lucie ; vue/worktree distinct si nécessaire, selon autorisation
TTY. Un HEAD observé ou indexed_tree ne démontre pas des octets effectivement
indexés : révision/source réelle et oracle doivent être reliés séparément.

## Comparaison au registre que pourrait voir le parent

Profil PC par défaut accessible : **3 inscriptions**, trois fichiers de base
présents, **0 projet déclaré** dans projects.json. Aucun chemin déclaré de
ces inscriptions ne correspond aux occurrences tablette recensées. Même si
un texte de chemin coïncidait entre machines, cela ne prouverait pas une même
source. Aucun inspecteur n'a ouvert ces bases ni consulté la copie métier PC.
État cherchable, révision indexée, index en cours/échec : **inconnus**, pas zéro.

**Bloquant pour attester réutilisation et catalogue du vrai parent :** le
profil du TTY jetable/personnel n'est pas relié à ce profil PC. Le registre
personnel tablette reste non inspecté, hors de l'exception métadonnées Git.
Un profil non accessible/identifié est inconnu, pas vide. Aucun inventaire
réel des outils offerts au modèle du parent n'est acquis par Recherche ici.

Source relue : Roots::registered_manifests sait retrouver les inscriptions
existantes ; projects.json décrit repos/backends du projet. En revanche
WorktreeHost::list itère les inscriptions du profil et peut reprendre un
index fermé : **ne pas l'appeler pour un prévol RO**. L'association de la
racine hors Git au projet connu ne doit donner aucun droit par son chemin.
Il faut le catalogue visible du projet/profil réellement choisi, pas le
stock global d'une machine supposé partagé entre agents.

Réemploi borné des preuves Recherche : f11d4c9a47, témoin parent non indexé,
deux cibles homonymes, références exactes et lectures après accords ; quatre
juges purs à3996612449 ; SCPed118b2c7f ; projectiond433b7aa9c. Ce sont des
preuves de branche sur fixtures, PAS du binaire installé ni du profil réel.
Préserver identités d'occurrence, libellés, droits, révision et paramètres
d'index ; dédupliquer une création au même dépôt/SHA ne fusionne ni chemins,
positions, cellules ou visibilité. Zéro index réutilisable/prêt attesté ici.

## Disque : constat et garde avant extension

Métadonnées des HEAD observés :995547blobs suivis, environ **13.925Gio**
logiques en comptant les267occurrences ; **13.182Gio** par paires Gitcommun/
HEAD distinctes. Cela compte des contenus communs plusieurs fois entre
révisions : ni octets uniques, ni volume alloué btrfs, ni future release fraîche.
Server seul :6285blobs, **85.727Mio** logiques au HEAD observé, pas une mesure
de son index ni de la révision à fetcher. Aucun corps de source lu pour cela.

**Bloquant pour autoriser une indexation de masse dimensionnée :** amplification
index/FTS, nombre de morceaux/vecteurs, dimension et modèle effectifs, cache,
WAL/temp/peak et quotas btrfs non mesurés. Les172.77Gio libres du PC ne
constituent pas un budget indépendant par lot, et ne justifient pas267bases.
Borne comptable des seuls vecteurs f32 :4*d*N octets, à ajouter aux autres
structures ; sans d et N observés elle n'est pas un devis de capacité.
Pas de purge ni de déplacement des ressources d'autres sessions.

## Lot incrémental proposé et oracle privé

1. **TTY garde son premier résultat server.** Remote/release frais/SHA exact,
   profil personnel/hôte/source autorisés, outils effectivement offerts,
   référence cible réutilisée si compatible. Mesurer disque avant/après,
   pic mémoire et coûts réels de ce seul index ; arrêter la cible sur échec.
2. **Lot Recherche suivant : découverte RO du projet et comparaison au registre
   réellement accessible depuis le parent.** Réemployer projects.json et les
   inscriptions canoniques, pas un nouveau registre global. Inventaire par
   occurrence avec dépôt/SHA connu, distant publiable, état prouvé ou inconnu,
   accès à demander et raisons d'incompatibilité. Aucun lancement implicite
   sur listing, aucun secret de transport, aucune confusion PC/tablette.
3. Après ce succès, étendre à **un dépôt logique complémentaire** choisi par
   le besoin de lecture de TTY. Réutiliser dépôt/SHA compatible sans démarrer
   un second index ; conserver les occurrences et espaces de visibilité.
   Extrapoler le disque seulement sur les mesures réelles et marge réservée
   par la coordination du poste, pas sur le nombre de dossiers.

Oracle de recherche aval : garder dans les preuves privées la définition des
outils réellement offerts, le catalogue visible et le reçu cible/révision.
Depuis le parent, chercher en mode indexed sur la référence retournée,
ouvrir les lignes du passage et suivre déclaration→traitement→test réel,
ou absence explicite de test. Vérifier la source à la révision fraîche
choisie ; ne pas accepter scan/fallback ou résultats d'un autre worktree.
Une deuxième demande et une session neuve doivent retrouver la même cible
compatible sans construction supplémentaire. Pour deux dépôts, mêmes juges
sur chacun, refus d'accès hors droits/projet. Les questions métier, extraits,
chemins et SHAs professionnels restent privés ; seul le verdict agrégé sort.
Mémoire/présence/messages à deux agents restent des oracles distincts, pas
déduits du succès de recherche ni un préalable à construire tous les index.

## Preuves et état

PC exclusivement :
`/home/lucied/.cache/rag3weaver-build/recherche/multi-repository-preflight-10`.
13f/6935677B, manifeste SHA256
`3f8813f3412bbb5ccdb2bdbe4f6832b888270625f259d212f8a5e85c456f4cae`,
réempreinté13/13. Cartographie et SHAs réels privés, scripts d'audit et limites
inclus. Manifestes marquent explicitement les découvertes PC/exploratoire
supersédées ; le total opérationnel vient seulement de l'inventaire tablette
par frontières. Pas de preuve copiée vers tablette, pas de contenu métier
ou chemin source sensible dans Git. Aucun test/build/F9/fusion/file, nouvelle
construction d'index, branche changée ou ressource nettoyée par Recherche.
