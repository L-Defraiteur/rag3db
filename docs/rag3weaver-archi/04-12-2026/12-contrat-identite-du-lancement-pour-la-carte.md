# Carte d'index : identité observée au lancement, revue de raccord

## Périmètre relu — aucune exécution

Revue PC en lecture seule du produit : ED
`4d3a50ab887c1c65dbb6a523e8dc97e3e2dcfa24`, rapport20 ; Recherche
`51a09843cea6fdc7b8b9c1fd53351887a6ab2154`, section « Réemploi du reçu par ED ».
Produit Recherche relu `b5b19ed34010463ec3f2e33cb89c98433aef7280` ;
source témoin visuel ED `9c9da952b320ed2e292e2ceb4c635ed18e863a6f` ;
raccord Archi `99aed72be969a57b5b531111c3da63b4075a05e4`, docs f75ae425c1.

Aucun de b5b19→9c9da,99aed→9c9da,99aed→b5b19 n'est une relation d'ascendance.
Base commune b5b19/99aed : `d5beef3300d43ff3155ad9dcd2a75409dd3e7bda`.
Aucune composition, import de produit, build, essai ou opération de file.
Ce rapport est une décision de contrat/frontières, pas une API implémentée.

## Constat source et sémantique

Recherche `target_receipt(hote,manifest,root,id)` produit
label/root/context.target/git et état index. git.branch et git.commit sont
observés localement lors de CET appel, sans fetch. Aujourd'hui attach_with
compose la carte avant d'appeler ce producteur ; progress/list l'appellent
encore séparément et carte_si_avance relit aussi la branche. Une seule
invocation de l'outil peut donc afficher des observations de moments différents.

Archi `lancer_sur` est le point commun à lancement explicite et reprise
`a_l_ouverture` : il appelle index puis extrait le journal accepté. Le suiveur
ne reçoit actuellement que worktree/depot/branche. Le reçu IndexCompletion
99aed contient le verdict/destinataires en mémoire, pas d'origine persistée.
Le marqueur interne `state_dir_of(manifest)/premier-index` garde seulement le
chemin du journal et peut être retiré à la fin ; il n'est pas un instantané.

**Ne pas confondre trois faits :**

1. target_receipt.git.commit : HEAD observé lors de la capture.
2. `_catalog_meta` indexed_tree par cellule/couche : métadonnée persistée de
   publication, obtenue par indexed_tree_of APRÈS run_index réussi. Elle garde
   commit court/branche/dirty_blobs/untracked_blobs/at_ms ; elle est réutilisable
   pour la fraîcheur/publiée, pas comme capture du lancement.
3. Commit effectivement indexé : exige preuve d'une source/révision figée
   correspondant aux octets ingérés. L'index de worktree lit une FileSource
   vivante et reprend les fichiers modifiés pendant leur passage. Le HEAD lu
   à la fin, même propre alors, ne démontre pas à lui seul cette propriété.

IndexNode::index_and_publish et les fonctions indexed_tree_of/note_indexed_tree
ont été recoupés sur b5b19 et99aed ; même code pertinent. Aucun besoin d'un
second Git côté carte. Une lecture du producteur n'est pas non plus une
transaction Git : ses commandes remote/branch/HEAD sont successives. Ne pas
annoncer une cohérence atomique face à un checkout simultané sans contrôle.

## Accord borné de raccord

**Accord de frontière :** réutiliser le producteur canonique Recherche, sans
recopie Git/public_remote et sans nouveau registre client. Le champ optionnel
de carte retenu pour la suite est **index_origin**. Forme de contrat à implémenter :

```json
{
  "kind": "index_progress",
  "index_origin": {
    "version": 1,
    "execution_id": "identifiant opaque de cette exécution de journal",
    "observed_at_ms": 0,
    "target": {
      "label": "libellé canonique observé",
      "root": "/racine/canonique/autorisée",
      "context": {"target": {"kind": "backend", "id": "référence backend"}},
      "git": {"remote": null, "branch": "branche observée", "commit": "HEAD observé"}
    }
  }
}
```

Exemple de forme seulement :0 est un exemple de timestamp, pas une valeur à
produire quand inconnu. index_origin est null/absent si la capture est absente ;
git=null hors Git, remote/branch/commit nullable comme le reçu canonique. Ne
pas ajouter un indexed_commit déduit de git.commit. Le sous-objet target est
la projection exacte du reçu canonique, sans son champ index mutable.
Ni execution_id ni context.target ne créent de capacité/autorisation.

### Capture unique et publication

- Capture candidate **dans lancer_sur avant b.call(index)**, après détermination
  de la vraie cible/source autorisée. Elle doit utiliser la même racine que la
  FileSource choisie ; en cas de vue/source différente non attestée, origine
  inconnue, pas reconstruction depuis manifeste/cwd/common-dir.
- Ce point est requis aussi pour a_l_ouverture, qui peut lancer l'index AVANT
  le retour d'attach_with. Une capture placée seulement après with_backend ou
  dans attach_with ne couvre pas ce chemin.
- Associer la capture au journal/exécution seulement si l'appel accepte le
  lancement. Refus/absence de journal : pas de faux instantané d'index lancé.
  Si un index tourne déjà, ne pas capturer le nouveau HEAD pour cet ancien
  index : relire son origine.
- Transporter le même objet vers le suiveur, la carte initiale et le reçu
  de cet index. Attache ne rappelle pas target_receipt pour fabriquer une
  seconde identité prétendument identique. Un reçu courant distinct reste
  possible, mais doit être nommé courant et non origine d'index.
- Progression et verdict portent la même execution_id pour corrélation.
  L'IDE actuel écoute seulement manifest ; cela ne suffit pas à distinguer
  deux exécutions successives sur la même racine. Une carte historique avec
  en-têteA ne doit pas recevoir les compteurs d'une nouvelle exécutionB.

### Réouverture et absence d'instantané

Le résultat ui journalisé garde sa propre copie d'index_origin : relire ce
tour ne lance ni Git ni index. Pour une NOUVELLE demande show_progress : lire
l'origine du journal/exécution suivie, en mémoire si valide, sinon métadonnée
interne persistée et corrélée à cette exécution. Le seul Hosted/Weak actuel
ne suffit pas à une reprise après redémarrage de l'hôte.

Accord de stockage minimal à réaliser par Archi : capsule d'origine attachée
au journal dans l'état interne existant du backend (state_dir_of), un dernier
reçu courant corrélé à execution_id/référence journal ; écriture atomique et
relecture sans ouverture de base/index. Garder le marqueur premier-index
plaintext existant compatible ; pas de conversion silencieuse de son format.
Pas de registre global, pas de copie Git de métadonnées dans la vue. Les
cartes historiques gardent leur copie même quand le reçu courant est remplacé.
Ce stockage n'existe pas dans les pins relus et n'est PAS livré par cette revue.

- Backend fermé/rouvert sans nouveau lancement : retrouver la même origine.
- Reprise qui crée un NOUVEAU journal : nouvelle exécution et nouvelle
  observation explicitement datée, pas une prétendue poursuite sous commitA.
  Le tour historique garde son ancienne origineA.
- Aucun instantané ancien, lecture invalide ou journal non corrélable :
  index_origin=null, « identité de lancement non conservée » ; phase/verdict
  peuvent rester visibles s'ils sont connus. Aucun repli sur HEADB pour
  étiqueter l'indexA. Ne pas remplacer un inconnu par git de target_receipt.

## Frontières et pin compatible

- **Recherche** : target_receipt/public_remote, racine canonique et libellé,
  inscription/résolution ; factorisation de la projection d'identité canonique
  si nécessaire sans relire l'état hôte pendant une ouverture. Elle garde le
  rouge SCP sans utilisateur du51a098.
- **Archi** : capture dans lancer_sur, lien journal/exécution/origine, persistance
  interne/relecture, transport dans les événements, destinataire et réveil
 99aed inchangés. Aucun second capteur dans carte_si_avance.
- **ED** : après disponibilité du producteur transporté, carte_si_avance ne
  fait qu'emprunter l'origine ; UiComposant/CarteAvancement affichent texte
  échappé et corrèlent execution_id. Préserver ACK/ancre ; bundle canonique
  depuis sources composées, pas copie isolée app.js. Témoins DOM chez ED.
- **TTY** : projection du même reçu, sans nouveau Git ou déduction de racine.

**Pin compatible : aucun pin composé implémenté et qualifié n'est attesté.**
Points sources à conserver : Rechercheb5b19, Archi99aed, témoinED9c9da +
rapports4d3a50/51a098. Leur composition future doit être explicite/gelée avec
le correctif SCP de Recherche ; aucun import, merge-test ou composition ici.
Un champ optionnel préserve les anciens reçus, mais ne rend pas les têtes
déjà compatibles ni ne transfère leurs verts.

## Classification pour relais C7

- **Bloquant pour la carte stable demandée** : capture/transport/persistance
  non implémentés aux pins relus ; show_progress après changement de branche
  ne peut aujourd'hui retrouver cette origine. ED peut se baser sur le contrat
  ci-dessus, pas qualifier une garantie absente par une seconde lecture Git.
- **Bloquant avant livraison de l'ensemble Recherche** : rouge SCP sans
  utilisateur documenté51a098, propriété Recherche, pas à contourner par ED.
- **Bloquant pour annoncer un commit effectivement indexé** : absence de
  preuve de source figée dans cette voie ; libellé HEAD observé au lancement
  autorisé, libellé commit indexé interdit sur la seule observation.
- **Non bloquant pour convenir du contrat** : racine hors Git, remote absent,
  HEAD détachée et anciens reçus sans origine sont représentables par null ;
  ce sont des cas à éprouver, pas des valeurs à inventer.
- **Non bloquant pour cette revue** : réserves watcher/pilotage et registre
  complet de handles restent distincts ; aucun contrôle de surveillance pris.

Aucun runtime, union, essai, file ou fournisseur modifié/lancé. Première action
utile au relais : valider le partage ci-dessus, faire livrer par le porteur
Archi la capture corrélée/persistée en coordination avec le producteur Recherche,
puis seulement composition ED et son témoin visuel. Pas de nouvel accord Lucie
implicitement demandé par ce rapport ; aucune autorisation produit inventée.
