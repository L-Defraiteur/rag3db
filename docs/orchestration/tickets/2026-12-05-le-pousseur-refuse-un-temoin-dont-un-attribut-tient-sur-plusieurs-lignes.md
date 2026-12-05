# Le pousseur refuse un témoin dont un attribut tient sur plusieurs lignes

- **État** : ouvert le 5 décembre 2026.
- **Gravité** : un lot tout vert refusé au dépôt, après sa passe complète. Tout témoin navigateur écrit comme le veut
  rustfmt (un `#[cfg_attr(` sur plusieurs lignes sous le `#[test]`) est refusé de la même façon.
- **Atteignable en service** : non (le poste de travail seulement).
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`, fonction `witness_check`).
- **Famille** : moteur
- **Pour** : codeparsers, désigné par l'orchestration le 5 décembre 2026.
- **Signalé par** : archi, au dépôt du lot `card-ack`, le 5 décembre 2026.

## Le constat

Le lot `card-ack`, tête `bbf0305852`, a une passe toute verte (lib, navigateur, quatre suites e2e,
`CHECK_FEATURES VERT 9/9`). Son dépôt est pourtant refusé :

> refusé : « an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read » est une fonction de la tête du lot,
> mais pas un test (#[test]) : extension/rag3weaver/src/daemon_host/ide_card_tests/answer_ack.rs

Le témoin est un test. Son en-tête :

```rust
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read() {
```

`witness_check` lit les attributs en remontant depuis `fn`, et ne garde que les lignes qui commencent par `#[`, `//`,
`)]` ou `"`. Il garde donc `)]`, mais s'arrête à `ignore = "…",` puis à `not(feature = "navigateur"),`, qui ne
commencent par aucun de ces motifs. Il ne voit jamais le `#[test]`.

## Ce qu'il faut

Remonter un attribut entier : depuis un `)]`, garder toutes les lignes jusqu'au `#[` qui l'ouvre, quelle que soit leur
forme, puis continuer à remonter. La reconnaissance d'un témoin navigateur (`feature = "navigateur"` dans les
attributs) doit voir ces mêmes lignes.

## Comment le vérifier

Le test du pousseur, sur un arbre de fixture qui contient ce témoin avec son attribut sur quatre lignes : il est rouge
avant le correctif (« pas un test »), puis il est accepté, et classé navigateur. Ensuite, le dépôt de `card-ack` tel
quel, tête `bbf0305852`.

## Le même angle mort, une seconde fois

Le correctif de `witness_check` (21c7870b68) a laissé passer le dépôt de `card-ack`, mais le pousseur l'a rendu rouge
ensuite : « pas vu ok à l'étape des témoins navigateur ». L'étape était verte, 120 sur 120, et **ce témoin n'y avait
pas été joué**. `extension/rag3weaver/scripts/temoins_navigateur.sh` cherchait la marque par
`grep 'feature = "navigateur"), ignore'`, sur une seule ligne. Le correctif, dans `card-ack-2`, lit l'attribut entier,
de `#[cfg_attr(` à `)]`, avec son témoin `scripts/test_temoins_navigateur.sh`, rouge puis vert. Ce ticket se ferme
quand `card-ack-2` atterrit.

**La règle, pour la prochaine fois : tout script qui lit un attribut Rust le lit en entier**, de son `#[` à son `]`,
sur autant de lignes qu'il en faut, et jamais par un motif d'une ligne.
