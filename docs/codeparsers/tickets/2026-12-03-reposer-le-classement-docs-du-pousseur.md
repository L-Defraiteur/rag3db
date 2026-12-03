# Reposer le classement docs du pousseur

- **État** : en cours, refus conservé ; reprise et qualification isolée avant dépôt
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
