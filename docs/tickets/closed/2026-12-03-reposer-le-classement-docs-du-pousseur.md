# Reposer le classement docs du pousseur

- **État** : corrigé, PR1209 intégrée405963224c et recopie vérifiée le3décembre2026 à01:41:04
- **Famille** : produit
- **Gravité** : blocage des lots de documentation à formats mixtes
- **Atteignable en service** : oui, admission et repose du pousseur
- **Touche rag3weaver** : oui, outillage poste de livraison
- **Pour** : codeparsers, reprise confiée par Lucie
- **Signalé par** : Lucie, refus du03/12/2026 à00:53:07

## Sources et rouge

Lot pusher-root-docs-r1, branche héritée cx-pusher-root-docs-r1,
tête4126d26c8cf5d073d021cc07006aaf549f7be59e, à préserver.
Refus : conflit tools/poste/test_pusher.sh lors de la repose sur c4f1da484a.
Témoins d'origine e0d9dac9ec061da3f644ee33d87781d5164b0ee5 puis
21f57866eb71b50dca11247b2e64a2cc046058eb ; correctif4126d26c8c.
Conserver les témoins, leur rouge fonctionnel et le conflit avant correction.
Preuves : ~/.cache/codeparsers-notes/pusher-root-docs-reprise-20261203/.

## Contrat et reprise

Tout lot exclusivement sous docs/** est docs, quel que soit son format.
Préserver aussi Markdown ailleurs, les gardes et la lecture des deux côtés
pour les déplacements : enlever du code hors docs reste du code.
Conserver les tests de rangement ajoutés depuis, notamment la politique
rangement.txt suivie dans le Git du décor (pas de secours par ressource ambiante).
Nouvelle branche cx-codeparsers-pusher-root-docs-03dec-r2 et worktree propre
depuis master ; arbre de Lucie et source héritée intacts.

## Qualification et fin

Copie isolée du script comme déployé, sans rangement.txt adjacent ni cache
ambiant ; témoins d'origine rouges puis tête corrigée verte sous poste CPU,
32G, timeout, sur SHA figés. Conserver journaux, codes et empreintes.
Vérifier formats mixtes, garde, mouvements dans les deux sens et hors docs,
plus toute la suite de rangement. Déposer par procédure seulement après vert.
Déploiement et recopie restent au pousseur. Prévenir orchestration au dépôt
puis au verdict ; maquettes07599a6ef9 attendent recopie confirmée.
Fermer après atterrissage et recopie réellement vérifiés.


## Diagnostic et rouge sur la reprise

Le conflit reproduit ne porte que sur le décor initial : master ajoute la
copie de rangement.txt depuis Git, le lot enrichit la ligne lib.rs avec les
noms Main.dc.html/canvas.json/icon.png. Les deux sont composés, sans retirer
la table ni aucun des cas de rangement76. Archive apply.log, apply.rc,
unmerged.txt et conflicted-test_pusher.sh conservée hors worktree.

Témoins reposés et complétés sur df7626d738 : copie Git exportée à luciepc,
script seul dans cache/pusher.sh sans sidecar, HOME et TMPDIR privés,
environnement vidé (env -i), poste CPU32G, timeout12min.
Rouge fonctionnel rc1 : « le lot est scripts, pas docs » puis
« les maquettes HTML, JSON et image sous docs/ doivent entrer dans la voie docs ».
Ce rouge est conservé dans red-<SHA>/test.log et test.rc ; pas un échec d'installation.
Les témoins ajoutent les refus de déplacement docs vers produit et de lot
mêlant docs et code, avec confirmation par la vraie garde du code.
Le correctif d'origine de kind_of et push_plain est repris sans affaiblir
les contrôles ; --no-renames conserve les deux côtés des mouvements.


## Qualification verte de la copie isolée

Tête Rust/scripts testée : ed89575e87627f0620f9336563d0b2c7fe9c4022 (arbre commité).
178 témoins verts,0 rouge,rc0, sous poste CPU32G et timeout12min.
Même commande et même isolation que le rouge : archive Git du SHA,
script seul dans cache/pusher.sh sans rangement.txt adjacent, HOME et TMPDIR
privés, environnement env-i. La seule politique de rangement est celle suivie
dans le Git de l'origine jetable ; aucun cache ni ressource ambiante de Lucie.
Les trois derniers cas vérifient refus hors racine, retrait après atterrissage
du worktree propre/target, conservation du worktree sale et son journal.

Preuves PC : green-ed89575e87627f0620f9336563d0b2c7fe9c4022/head.txt,script.sha256,test.log,test.rc,
et red-<SHA>/ pour le rouge. Les originaux transmis par orchestration sont
conservés sous original-qualification/ sur les deux postes : red.log et red2.log
ont l'empreinte7352dd71bbc09b44915207806c20846b7957a14c8a12c10d9f8fd0c08d5b38ec ;
green.log e8605a973c5817ef4a30586ab323f432e7c133862d3c351671ecd99ff4aae136.
Le refus de production est conservé dans refusal.log ; source.patch,
original-witnesses.txt et les états du conflit restent archivés, avec empreintes.

Le commit qui consigne ce résultat ne change que ce ticket : mêmes octets des
scripts qualifiés. Déploiement toujours réservé au pousseur. Ne pas déposer
les maquettes07599a6ef9 avant sa recopie confirmée ; orchestration porte ce lot.


## Clôture après déploiement effectif

PR1209 intégrée :405963224c831a31efa6d8539dd5f1eaedcd6a78, ancêtre
origin/master vérifié. Le pousseur a rejoué tools/poste/test_pusher.sh vert,
poussé à01:32:20 puis recopié à01:41:04 avec témoin vert.
Les copies PC/tablette et FD255 du MainPID2234721 ont l'empreinte complète
46ad89137ba979cefc7670d599972d206e0c33fa9a25c3c1a9fa35b3f0e63b17,
identique à la copie isolée qualifiée178/178. Constat de Lucie confirmé par
les lignes de recopie du journal ; aucun déploiement manuel effectué ici.
Les maquettes sont ensuite entrées comme docs et ont atterri
f592a566da/PR1210, arbres exacts confirmés par orchestration ; ascendance vérifiée.

Le ticket voisin reste ouvert :
[les données du crate reconnues par leur nom](../../optimiseur/tickets/2026-11-21-un-fichier-de-donnees-nomme-comme-un-script-fait-passer-un-lot-pour-du-code.md).
Seul ce ticket de reprise de docs/** est fermé ; les archives du refus, des
rouges originaux et de la qualification isolée sont conservées sur les deux postes.
