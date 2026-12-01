# Un conflit à la garde rend tout le train

- **État** : fermé le 1er décembre 2026 par le lot `pusher-guard-returns-only-the-conflict`. Voir « Fermeture ».
- **Famille** : moteur
- **Gravité** : des lots verts rendus pour le conflit d'un autre, une passe entière perdue, et leur auteur cherche un
  défaut qui n'est pas le sien.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Pour** : codeparsers
- **Signalé par** : le rendu du train `c7-vision-intentions+1`, le 1er décembre 2026 à 18 h 38.

## Le constat

À 18 h 22, le train `c7-vision-intentions+1` prend deux lots : `c7-vision-intentions` (docs, une vision) et
`creux-waits-for-ready` (Rust). Pendant sa passe, la voie des docs pousse quatre lots de visions
(`c7-vision-scenario-jobs` 18:23, `c7-vision-secrets` 18:26, `c7-vision-secrets-fuites` 18:28,
`c7-vision-secrets-fenetres` 18:29, master 4ebcc237e2). La passe du train est verte à 18:37 ; la garde rebase le train
sur 4ebcc237e2, et le rebase bute sur le lot de docs du train. Les deux lots sont rendus « ARRÊT : le rebase … bute », et
`describe-highlights-budget`, empilé sur le lot Rust, est rendu « parent rouge ». Le lot Rust se reposait sans conflit
(rebasé seul sur 4ebcc237e2, vérifié le soir même) : il a été rendu pour le conflit d'un autre.

## Ce qui est attendu

1. **Un train qui bute à la garde ne rend que les lots en conflit**, en les nommant avec leurs fichiers ; les autres sont
   rejoués, seuls ou ensemble, sans être rendus, et leur descendance n'est pas rendue « parent rouge ».
2. **La voie des docs ne prend pas un lot de docs qui touche un fichier qu'un train en cours modifie aussi** : elle
   attend la fin du train.

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh`, le cas de ce soir : un train d'un lot de docs et d'un lot Rust ; pendant la passe, des
lots de docs poussés par la voie des docs, dont un qui touche le fichier du lot de docs du train. Attendu : la voie des
docs n'a pas pris ce lot pendant la passe ; et, si master a tout de même bougé sur ce fichier, seul le lot de docs du
train est rendu, nommé avec son fichier, et le lot Rust atterrit.

## Fait à part : les rejeux d'un lot seul (1er décembre 2026)

Le même soir, à 19 h 45, `describe-highlights-budget`, seul dans son train, est rendu sur un témoin navigateur instable
(`daemon_host::hive_since_tests::since_your_last_visit_reads_the_hosts_journal_and_its_report`), vert ×3 seul à 18 h 38
par la déduction d'un autre train. La déduction rejouée ne valait que pour un train d'au moins deux lots.

Lot `pusher-lone-lot-reruns` (`tools/poste/pusher.sh`, `lone_reruns`) : un lot seul rouge en code sur des tests qui ne sont
pas son témoin les voit rejoués trois fois sur son arbre. Rouges ×3 : il est rendu, le test nommé. Verts ×3 ou mêlés : il
reste en file pour une seconde passe, et un test mêlé entre dans `unstable.tsv`. Un second rouge de la même tête est rendu
sans rejeu (`second-pass.tsv`). Témoin : cas 66 de `tools/poste/test_pusher.sh`, rouge d'abord, puis banc vert (157).

Les deux points de ce ticket sont faits plus bas.

## Fermeture (1er décembre 2026)

`tools/poste/pusher.sh` :

1. **`guard_conflicts`** : quand la garde rend « le rebase … bute », chaque lot du train est fusionné seul sur le master
   neuf, avec les règles de la repose (l'union de `docs/nouveautes.md`, le pilote des déclarations de tests). Un lot en
   conflit est rendu, ses fichiers nommés (« le rebase sur master … bute sur ce lot : <fichiers> ») ; les autres restent
   en file, « le conflit à la garde est d'un autre lot du train : rejoué au pas suivant ». Si aucun lot ne bute seul
   (le conflit n'est que du train entier), tous sont rendus, comme avant.
2. **`docs_overlap`** : la voie des docs ne prend pas un lot de docs qui touche un fichier que les lots du train en
   cours (`taken.tsv`) modifient ; elle le dit au journal (« attend la fin du train », avec les fichiers), et le lot
   attend le pas suivant.

**Témoin** (`tools/poste/test_pusher.sh`, cas 67, le soir du 1er décembre) : un train d'un lot de docs et d'un lot Rust ;
un lot de docs sur le même fichier déposé pendant la passe n'est pas poussé par la voie des docs ; puis, master changé
sur le fichier du lot de docs pendant la passe, seul ce lot est rendu, nommé avec son fichier, et le lot Rust atterrit
au pas suivant. Rouge d'abord (le lot de docs poussé pendant la passe, les deux lots rendus), puis banc vert.

