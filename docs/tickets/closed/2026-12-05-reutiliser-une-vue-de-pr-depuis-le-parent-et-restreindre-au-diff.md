# Réutiliser une vue de PR depuis le parent, puis chercher dans son diff

- **État** : fermé le 5 décembre 2026 : la découverte et la lecture par la vue sont qualifiées ; la recherche limitée au diff part dans son propre ticket
- **Famille** : produit
- **Gravité** : bloquant pour relire une branche déjà préparée par un autre agent depuis le projet.
- **Atteignable en service** : oui, deux sessions distinctes autorisées d'un même projet.
- **Touche rag3weaver** : oui (catalogue des vues, contexte de lecture, recherche et diff).
- **Pour** : recherche ; architecture pour l'exposition au modèle/catalogue commun.
- **Signalé par** : Lucie, reprise du 5 décembre relayée par C7.

## Sources et frontières avant témoin

Parent existant : arbre-principal/tickets/2026-11-16-les-vues-des-worktrees-des-sessions.md.
Cadrages : recherche/16-11-2026/01-la-vue-des-outils.md ; arbre-principal/
20-11-2026/02-les-outils-des-vues.md ; rag3weaver-archi/20-11-2026/
01-le-sous-agent-a-vues.md. Défauts historiques distincts : TTY21nov sur
open/use/read et Recherche21nov sur la montre de couche. Ne pas les rejouer
ni les dire corrigés à partir de cette reprise.

Les primitives vues/read view, host.views/use_view/open_view et diff de vue
existent. Les quatre outils de vues sont ajoutés par le CLIENT MCP dans
daemon_client::outils_des_vues, pas déclarés automatiquement au modèle natif.
Le diff de vue existant vise le non-poussé ; ce n'est pas automatiquement le
diff d'une PR aux deux SHAs choisis. Une vue donne l'état complet visible,
pas seulement les lignes modifiées. Toute restriction doit se composer avec
l'autorisation et la visibilité, sans filtre post-top-k qui masquerait des
résultats pertinents ; une occurrence du même terme hors diff est le contrôle.

## Un seul témoin, arrêt au premier maillon

Fixture locale sans GitHub/service/fournisseur : deux commits base/tête,
marqueur commun sur ligne inchangée et nouvelle ligne de PR. A a une vraie
vue/worktree déjà créée et publiée par les primitives. B est une tâche
native distincte issue du parent sans index de code ; appartenance projet,
ensemble de vues et droits lecture donnés par le propriétaire comme PRÉREQUIS,
pas comme preuve de découverte. Le modèle scripté ne reçoit ni layer ni chemin
A dans sa demande. Contrôle hôte views de B capturé séparément, sans injection
de son résultat dans le tour du modèle. Capturer les vrais outils offerts.
Premier juge : primitive de découverte de vue réutilisable depuis le catalogue
natif (views existant) ; si absente, STOP, aucune lecture/recherche ou création
supplémentaire de worktree PR. Aucun faux outil ajouté au catalogue.

Suite NON qualifiée si premier juge rouge : retrouver la référence, la réutiliser
après droits effectifs, recherche indexed sous cette vue, restriction explicite
base/tête aux lignes modifiées, occurrence hors diff exclue. Pas d'API ou
schéma de masque inventé pour faire passer le témoin. GET/views du contrôleur
et catalogue du modèle sont deux chemins distincts. Absence d'un outil natif
ne prouve pas l'absence des API HTTP/MCP ni l'impossibilité de tout contournement.

Pour relais C7/Archi : Recherche garde ce témoin et l'oracle vue/diff ; Archi
est à coordonner pour le catalogue natif commun et l'ensemble des vues de
l'enfant. Aucun patch de catalogue, autorisation, couche ou runtime ici.

## Premier passage du 5 décembre : arrêt compilation

Source `5ac1c30c03176d94b55b39923bc4f12c15e02e9d` : Cargo101,
E0283 dans le harnais ligne20 (`with_tool_calls`, conversions `.into()`
ambiguës). **Bloquant pour qualification**, aucun défaut produit établi.
Aucun test/runtime de fixture exécuté ; tous les maillons fonctionnels restent
non observés. Pas de correction ni rejeu après ce premier rouge.
Rapport : `docs/recherche/05-12-2026/02-vue-pr-partagee-premier-maillon.md`.
Preuves privées PC :
`/home/lucied/.cache/rag3weaver-build/recherche/pr-view-sharing-20261205-15`.
C7 peut relayer à Archi le point de catalogue commun décrit au rapport ;
aucune exposition native effective n'est encore attestée par ce passage.

## Reprise ciblée autorisée, source cd5b5b667e

Les seules conversions ambiguës ont été retirées. Compilation réussie ;
une invocation : **0/1/0, 0,54 s**. **Bloquant harnais** avant vue A :
`code_tree::copy` refuse `fixture-source/templates` faute de répertoire parent.
Aucun catalogue B observé, aucune qualification de partage/diff, aucune
attribution produit ou Archi. Arrêt sans correction/rejeu. Traces et ELF
copié dans `pr-view-sharing-20261205-15/reprise/` sur PC, premier rouge gardé.
Détails au rapport `02-vue-pr-partagee-premier-maillon.md`.

## Reprise parent de copie, source 97a5bdb57b

Un seul ajout de dossier jetable après lecture des chemins. Compilation verte,
une invocation **0/1/0, 0,60 s** : `attach_worktree` refuse le manifeste fixture,
« invalid type: sequence, expected a map ». `watches=[]` de la fixture ne
correspond pas à l'objet livré. **Bloquant harnais**, avant vue A ; catalogue
B/réutilisation/diff non observés. Arrêt sans correction/rejeu ni sollicitation
Archi. Bruts/ELF PC `pr-view-sharing-20261205-15/reprise-parent/`, anciens rouges
gardés. Rapport02 complété.

## Validation complète, source 03c7579291 : arrêt avant attache

`watches={}` ; surcharges embeddings/models/watches/network recoupées avec les
types. Ajout du chargeur `PreparedBackend::load` avant parcours. Une invocation
**0/1/0, 0,26 s** : racine relative `workspace` absente dans le gabarit source.
**Bloquant harnais** : contrôle placé avant la réécriture légitime de racine par
`add_files`. Pas de correction/rejeu. Action utile : charger le manifeste
ENREGISTRÉ après add_files, avant attach, sans racine artificielle ni mutation
produit. A/B/réutilisation/diff non atteints ; aucun raccord Archi constaté.
Traces/ELF PC `pr-view-sharing-20261205-15/reprise-manifest/`, anciens rouges gardés.

## Premier maillon produit observé, source a033435bec

Validation du manifeste enregistré et racine canonique réussies. Une passe
**0/1/0, 4,70 s** : A créée/attente écriture vraie/HEAD conforme ; contrôle
hôte B liste A, mais vrai catalogue du tour B sans `views`. **Bloquant pour
la découverte par la primitive canonique depuis le modèle natif.** Les API
HTTP/MCP existent ; absence de tout contournement non démontrée. Worktrees
avant/après égaux, aucune recherche B ; réutilisation et filtre diff non joués.
Raccord C7→Archi décrit au rapport02 : `daemon_client::outils_des_vues`524,
ajout client1128, composition native `daemon_host/chat.rs`1035 et API hôte1935.
Aucun changement produit ni sollicitation directe interfil.

Le même brut signale APRÈS panic des fermetures FTS incomplètes et une relance
après accord sur manifeste temporaire disparu. Défauts de fin de fixture à
diagnostiquer séparément, pas de quiescence/fermeture propre revendiquée ni de
cause fine prouvée. Premier refus catalogue conservé sans rejeu. Preuves/ELF
PC `pr-view-sharing-20261205-15/reprise-registered/`, anciens rouges gardés.

## Relais Archi — catalogue atteint, référence absente — 5 décembre

Sourceccc77fc01f/codex/archi-native-views-05dec sur a2 uniquement, oracle751f prépublié. Une passe0/1/0,5.24s/validation-cth4wmn0 ROUGE/nettoyé : views maintenant offert et réellement appelé parB, session acceptée, retour backend seul. Contrôle host.views(sb,manifestA) et ensemble attribuéB contiennentA ; natifb.view_names est lié au Backend de tâche/atelier B, autre cible que le dépôtA. Premier manque=référence attendue absente, pas preuve perte de vue/droit/recherche. Worktreesavant/aprèsidentiques, ensemble/activeB observés inchangés. Arrêt avant reuse/recherche/masquediff ; aucun inventaire prompt, droits/sélection/masque/worktreeB modifiés. ErreursFTS4index/Drop/relanceaprèsaccordmanifesttempdisparu ànouveau aprèspanic, conservées séparément sans causalitéattribuée. Voir [rapportArchi20](../../rag3weaver-archi/05-12-2026/20-catalogue-natif-des-vues-et-cible.md). Prochaine liaison=contexte explicite du dépôt source canonique de la référence autorisée, pas premier backend ni droit inventé.

## Liaison de source recoupée après Archi20, lecture seule

**Bloquant** : la paire manifest/layer existe au reçu A, mais l'attribution
`donner_les_vues` à B ne transporte que session/chaînes/active. B appartient à
sb et non sa ; son parent_manifest est atelier. Projet=collection de sources,
pas liaison par vue. Pas d'association exacte utilisable trouvée sur ccc77,
sans inventaire global ni déduction du chemin/nom. Aucun patch ni rejeu.
Rapport Recherche05dec03 `03-source-canonique-de-la-vue-autorisee.md` ;
propriétaires Recherche identité/source, Archi attribution/persistance/façade.
Suite : convenir d'une référence qualifiée et vérifiée à l'attribution, sans
nouveau droit ni source devinée pour les anciens ensembles. Le rouge Archi et
ses fermetures restent intacts ; contenu et diff non qualifiés.

## Préparation du raccord attribué, avant diff commun

Recherche garde le lot jusqu'au verdict. Proposition bornée, NON implémentée :
réutiliser le reçu enregistré de la session propriétaire (manifest/layer),
le vérifier lors de l'attribution hôte à une tâche déjà autorisée pour cette
couche, puis conserver cette source qualifiée avec la tâche. Aucune référence
libre du modèle, aucun parcours des sessions/projets ou choix du premier backend.
À l'appel views, relire la tâche et vérifier la source exacte et la couche
vivante via le catalogue existant, sans réouverture d'un backend fermé.
Refus en absence de source ou ambiguïté ; ni sélection ni droits supplémentaires.
Les anciens ensembles restent lisibles comme données anciennes, sans source
devinée ; les vues locales réellement résolues gardent leur fonctionnement.

Oracle prévu : témoin existant d'appel B, référence A rendue, scope/active/WT
inchangés ; contrôle discriminant retirant seulement l'association source puis
répétant un appel réel, refus sans référence étrangère ni acquisition de droit.
Lecture de contenu/recherche et filtre diff restent séparés. Pas de nouvelle
exécution avant publication du diff et coordination des blocs communs.

Réservation à coordonner avec Archi : Tache/attribution dans taches.rs,
accès au reçu dans daemon_host.rs, résolution native dans native_views.rs.
La messagerie exige l'autorisation humaine explicite ; demande envoyée à Lucie,
aucun message interfil ni diff produit en attendant. Aucun test/build lancé.

## Raccord source publié, premier nouveau rouge arrêté

Réservation confirmée par C7/Archi ; témoin prépublié74aaa5, source exécutée
`2f2c9c698b5d03bea1e5ff4f59d4247fbfedd39c`. Map source optionnelle dans
Tache, attribution hôte depuis reçu propriétaire vérifié et couche déjà
accordée, relecture native sur source déjà ouverte. Anciennes vues locales
préservées, étrangères sans source refusées, pas de nouveau droit/active/masque.
API Rust hôte seulement, pas de raccord universel des callers revendiqué.

Compilation verte ; une invocation **0/1/0, 5,15 s**. **Bloquant qualification** :
chat_turn B refuse un tour déjà actif avant génération (observations=[]).
Préparation A et attribution source ont passé, mais views natif/discriminant
non atteints, contenu/diff non joués. Les cartes de lecture B déclenchent des
relances réelles ; leur synchronisation dans le harnais reste à corriger,
sans neutraliser le produit. Le discriminant doit aussi corréler son résultat
au NOUVEL appel, pas au premier views de l'historique. Aucun correctif/rejeu.
Rapport Recherche05dec04 ; preuves PC `recherche/view-source-20261205-16`,
manifested17cf96962ba35e6ae2fec485248efe67e36ea4f8c4655214ea1c27167622cfb.
Erreurs secondaires de fermeture conservées séparément. Lot reste Recherche.

## Découverte et discriminant qualifiés, source d8dacab0fe

Harnais seul corrigé : attendre messages réels d'accord ET run=null, puis
apparier tool_call_id dans le tour courant. Produit2f2 inchangé. Une passe
**1/0/0, 5,41 s**, rc0. B appelle réellement views{} ; référence A et backend
rendus, aucun nom hors ensemble, active/portée/WT inchangés. Sans le champ
source qualifiée, le nouvel appel refuse explicitement la vue étrangère,
sans élargir les droits ni inventer un backend. Journaux antérieurs conservés.
Rapport05 `05-decouverte-de-vue-partagee-source-qualifiee.md`, preuvesPC
`recherche/view-source-synchronized-20261205-17`, manifeste
fab44255b8c0a5e7b943a999cffce1b43eeecb63392e583c3cb54823dde07c57.
Pas de signature secondaire FTS/Drop/relance dans ce brut ; pas de qualification
moteur/durabilité/quiescence. **Bloquant pour clôture globale** : contenu,
réutilisation en recherche et restriction aux lignes diff NON JOUÉS. API hôte
explicite seulement ; aucun vert universel ni intégration/dépôt déduit.

## Lecture par la vue et diff joués, source 2f7187773e

Rapport06 `06-lecture-par-la-vue-et-recherche-limitee-au-diff.md`. Porte des
vues d'un enfant corrigée pour la forme objet de `view` (`3e8c80d858`, témoin
unitaire vert). **Bloquant lecture** : le `read_file` de l'atelier offert à B
porte `view` dans son schéma mais le refuse (nœud non sûr sous instantané).
**Bloquant diff** : aucun outil ne restreint une recherche aux lignes changées
entre deux révisions ; témoin rouge sur son assertion (terme en lignes 7-8
changées et 2-3 hors diff). Les deux suites sont des choix de conception, non
inventés. Preuves PC `recherche/pr-view-read-*-20261205-*`.

## Lecture par la vue qualifiée, source 7f2e62fd13 ; ticket fermé

- `5e64e0237c` : le `read_file` de l'atelier est déclaré sûr sous une vue pour la seule action `read`. Une couche de
  branche ou un rang passé est refusé en le nommant, au lieu d'être lu sur le disque. Trois témoins, rouges vus sur
  `bdc8c65a8c`, verts ensuite.
- `34efd9afd5` : **une vue va au backend qui la porte** (`daemon_host/view_route.rs`, voie B de c7). Un appel sous
  `worktree:<chemin>` que le backend ne porte pas (l'atelier) est servi avec ce worktree pour racine, en lecture, et
  la vue ne lui est pas transmise : l'atelier cherchait la pile de la couche dans sa propre base (« Table _generation
  does not exist », rouge vu sur `5e64e0237c`). La règle vaut par l'hôte (`call_sans_delai`) et par les outils d'un
  enfant (`OutilsDuChat`).
- `7f2e62fd13` : le parseur de ligne numérotée du témoin lit le format « 00007| texte ».

B lit par la vue découverte la ligne 7 de `src/lib.rs` du worktree de A (`    let common_review_marker = 2;`), sans
worktree créé, sa sélection active inchangée. Filtres `view_route the_workshop_read_file shared_pr_view child` :
23 verts ; `check_features` VERT 9/9 sur `7f2e62fd13`.

**La recherche limitée au diff** n'existe pas : son témoin sort du lot et vit dans le ticket
`recherche/tickets/2026-12-05-la-recherche-limitee-au-diff-n-existe-pas.md`, qui en porte la forme convenue.
