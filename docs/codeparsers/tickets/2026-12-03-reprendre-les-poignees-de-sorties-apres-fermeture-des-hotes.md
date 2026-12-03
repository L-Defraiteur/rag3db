# Reprendre les poignées de sorties après fermeture des hôtes

- **État** : en cours, dépendance FD intégrée ; reprise et qualification à réaliser
- **Famille** : produit
- **Gravité** : perte de sortie d'outil tronquée sans poignée relisible
- **Atteignable en service** : oui, sorties dépassant la borne de contexte
- **Touche rag3weaver** : oui, ToolOutputLimit, chat/équipier, OutputKeep et read_result
- **Pour** : codeparsers
- **Signalé par** : Lucie ; déblocage explicite Archi du3décembre2026 après PR1221

## Dépendance et sources

witness-hosts-close-2 : source9b8ded4be26d29cfb83190ee4a9b4309fa9195e4,
landed554dfab1a0d2500acb9fa72c886bc9b9645ecfcc, PR1221 ; ligne landed relue,
ascendance origin/master vérifiée, lot sorti de queue. Signal Archi reçu et
confirmé explicitement. Le rouge du train FD+site-accounts reste archivé,
non attribué ; son vert isolé ne l'efface pas.

Ancien lot tool-output-handles-2, branche codeparsers/tool-output-handles,
tête8cc3d8d365552536405fb5fee767b13ed513c0d7, à préserver. Rouge d'origine
e438124634 : commande10000 lignes tronquée sans poignée ; correctifeb251bf7e3,
puis marqueur final compatible UI6d85415c0a et fermeture du témoin8cc3d8d365.
Reprise sur branche/worktree neufs depuis master, sans écraser ses contrats.

## Portée et preuves attendues

Réutiliser OutputKeep et son namespace output:, stockage durable scoped,
read_result lisible après reprise, conservation sur coupure brute et spill,
marqueur de troncature reconnu par l'UI. Garder les gabarits, politiques et
contrats actuels ; ne pas créer un second stockage. Préserver les témoins
rouges et diagnostiquer tout nouveau rouge avant rejeu.
Bâtis/tests sous poste CPU à luciepc32G et timeout, target CP unique ;
qualification ciblée puis features sur tête exacte avant redépôt normal.
Fermer après intégration vérifiée ; le ticket hybride parent reste ouvert.
Le lot suivant output:/ToolOutputLimit.search et l'échantillon du Banc ne sont
pas inclus ici : ils attendent l'atterrissage de ces poignées.


## Repose préparée

Les changements Rust s'appliquent sans conflit sur554dfab1a0 ; seul
l'ajout en tête de docs/nouveautes.md chevauche les nouvelles entrées, toutes
conservées. Les contrats actuels chat/context_rewrite et le harnais de fermeture
Archi sont préservés. Le témoin10000 lignes conserve son shutdown explicite ;
le marqueur final `(output truncated)` reste compatible avec toolview.tsx.
README explicite les poignées, leur lecture par lignes et la rétention.
Preuves : ~/.cache/codeparsers-notes/tool-output-handles-reprise-20261203/
(source.patch,apply.log,apply.rc,unmerged.txt,conflicted/).

## Qualification de bd6ed25f0c

Sous poste CPU32G,8jobs, timeout35min à luciepc, target CP unique repris par
la garde officielle après vérification sans utilisateur du verrou Cargo :
86PASS/0FAIL/0ignored,215.43s (hors compilation). Filtres tool_output_handle,
chat::tests,bounded_results,context_rewrite, exécution séquentielle. La commande
10000 lignes relit bien la9000e ; la coupe brute, la réouverture du stockage,
le délestage avec/sans résumé et les chemins de chat sont verts.
Le module OutputKeep est identique à la source8cc3d8d365 (SHA256
25dd4840b4987d7450d4787f2be52bd0d71ff47a1c108066a607c5d1eae14073).

Témoin navigateur exact le_relais_du_chat_garde_sa_cible_quand_le_texte_est_tronque :
1PASS/0FAIL/0ignored,19.93s, navigateur exigé ; confinement VERT,
validation-uodbv4mw, film conservé. Budget600s et enveloppe15min sous poste32G.
Archives luciepc : ~/.cache/codeparsers-notes/tool-output-handles-reprise-20261203/
{targeted,browser}/{head.txt,test.log,test.rc}, browser/validation/ et browser/films/.
Le rouge d'origine et le rouge distinct du train FD restent conservés ;
aucun rejeu de ces défauts n'est prétendu ici. Les tickets historiques FD et
commandes de fond hérités restent distincts de cette qualification.

La tête suivant ce constat ne change que le ticket : mêmes octets Rust testés.
Étape restante avant dépôt : check_features sur cette tête propre exacte,
preuves final-features/ à lire avant toute reprise ; anciens verts non réutilisés.
