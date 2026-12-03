# Après un DROP, la table recréée ne réemploie pas les pages rendues

- **État** : ouvert (14 novembre 2026, cœur c++)
- **Famille** : moteur
- **Gravité** : place perdue (le fichier grossit au lieu de réemployer les pages libérées)
- **Atteignable en service** : oui. Toute table supprimée puis recréée, ce que fait toute
  migration de schéma.
- **Touche rag3weaver** : par le moteur (la taille des bases)
- **Signalé par** : cœur c++ — e2e_test entier, en passant le lot du pliage des listes littérales
- **Pour** : cœur c++

## Ce qu'on voit

`transaction~ddl~ddl_empty.DropNodeTableReclaim`
(`test/test_files/transaction/ddl/ddl_empty.test`, l. 572) est **rouge sur master**. Le cas suit
ces étapes :

1. COPY de `movies`, puis CHECKPOINT ;
2. il compte les pages du fichier (`file_info()`) ;
3. DROP de `movies`, puis CHECKPOINT ;
4. il recrée `movies` et refait le même COPY et le même CHECKPOINT ;
5. il demande si le fichier n'a pas grossi. La réponse est `False` au lieu de `True`.

Joué seul à luciepc le 14 novembre :

| Commit | Ce qu'il contient | Tours |
|---|---|---|
| `00a772c79` | master `1000f5a74` + des tests seuls | rouge 3/3, `False` |
| `0cda1d12c` | le même, plus le pliage des listes littérales | rouge 3/3, `False` |

Le rouge est donc antérieur au pliage, et indépendant de lui. Dans e2e_test entier, joué avec
`--gtest_filter='*'`, c'est le seul rouge sur 1 868 tests. Lancé sans filtre, e2e_test n'inscrit
aucun test : `PASSED 0 tests` n'est pas un vert.

## Ce qu'il faut pour le fermer

- Trouver depuis quand il rougit : une bissection entre le dernier e2e_test entier vert connu et
  master. Les suspects sont les lots qui touchent l'allocation des pages : le retrait des
  générations V2-2, `retireStorage`, et les pages d'un COPY journalisé écrites au point de reprise.
- Puis la cause, le correctif, et le cas vert.

## Reprise cache de balayage, 3 décembre2026

Même signature observée sans rejeu : source d443eade59/engine4fa, qualification e2e interrompue au premier rouge par fail_fast. DropNodeTableReclaim répond False au lieu deTrue pour le contrôle num_pages<=s.numPages (test_runner.cpp198). Fixture et comparateur identiques à la base8320445baf ; aucun nouveau lien causal avec le cache établi. Code1 sans timeout,1552cas passés avant/avec cette portée,1échec,315cas ensuite sautés et258désactivés. Aucun cas sauté n'est vert.

Bilan/provenance : docs/coeur-cpp/03-12-2026/01-reprise-sur-luciepc.md et e2e-result.json ; logs/XML complets uniquement à luciepc dans ~/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc-e2e. Scope32G/swap0, attente/reap0résidu, mémoire unité1,33Go/oom0, poste rendu510,719140s. Pas de relance, filtre retirant le cas, assouplissement d'attendu, nouveau correctif ou pose de moteur. Le lot cache reste non prêt ; cause/correctif ou périmètre de qualification à arbitrer séparément.
