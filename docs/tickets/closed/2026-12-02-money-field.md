# Money : un type de champ exact

- **État** : corrigé — PR 1218 intégrée le 3 décembre 2026 à 02:34:19 (lot `money-field-20261202`, master `7264d3abc8`)
- **Famille** : produit
- **Gravité** : planification — montants exacts déclarés dans le catalogue
- **Atteignable en service** : non pour ce type, refusé à la déclaration avant ce lot
- **Touche rag3weaver** : oui, IR, configuration, catalogue, dialecte et schéma JSON
- **Pour** : optimiseur G
- **Signalé par** : Lucie, reprise du 2 décembre ; rapport 01, « Ce qui n'est pas commencé »

Reprise du 2 décembre, après intégration de money-core (PR 1159, a021b3b0).
Contrat : rapport `01-rapport-de-la-session.md`, « Ce qui n'est pas commencé », premier lot.

Avant ce lot, le catalogue refusait `money`. Le lot ajoute le type sémantique,
sa représentation Struct currency STRING / minor INT64, la déclaration de
devise et d'échelle (exposant ISO par défaut, au plus 9), la normalisation,
le schéma JSON et le défaut NULL. L'échelle ne fait jamais partie de la valeur.
Les lecteurs et conversions d'entités peuplées restent les lots suivants.

Témoin initial : `money_field`, aller-retour natif d'un montant supérieur à
2^53 puis somme par devise, sans flottant. Source figée avant passage rouge.

Le target conseillé `target-G/ods-writer` existe sur luciepc mais n'a pas de
`.arbre-du-target` : la garde refuse ce cache non vide sans provenance.
Il est conservé sans modification. Un target propre distinct sera utilisé.
Les nettoyages et opérations réservés à Lucie restent en attente.

La première commande attendait poste ; elle a été annulée avant exécution,
car `autotests=false` exige la déclaration explicite du témoin dans Cargo.toml.
Ce correctif de harnais précède toute compilation, ce n'est pas un rouge produit.

## Rouge relevé avant correction

Tête 1f82dcd478af8d59d713788e44058452e43dbff0, journal luciepc
`~/.cache/rag3weaver-build/money-field-20261202/red-1f82dcd478.log` :
0 passed, 3 failed, 0 ignored. Les trois assertions échouent à la
désérialisation : `unknown variant money`. Aucun accès natif n'a donc été
atteint. La cause est l'absence de Money dans FieldType, pas un refus du moteur.

## Implémentation

Type Money normalisé sans calcul, minor INT64 strict et code devise ; stockage
Struct partagé avec les chemins structurés. Déclaration currency/scale conservée
sur les deux formes de configuration. Exposant ISO résolu depuis la table Money,
scale au plus 9, devise différente refusée avant écriture. Changement de scale ou
de devise refusé par l'évolution et le catalogue, sans conversion implicite.
JSON Schema : champ objet `format: money`, currency et scale déclarés ; les champs
monétaires imbriqués ne sont pas annoncés comme pris en charge.

## Première passe du correctif

`green-c2eb9aff80.log` : 4 passed, 2 failed, 0 ignored. Aller-retour natif
exact et somme par devise verts ; normalisation et ISO verts. Les deux échecs
restants sont des fixtures incomplètes : signaux par défaut avec aucun champ
de contenu, puis catalogue sans aucun contenu déclaré. Les fixtures ajoutent
un champ clé de contenu et déclarent signals vide, sans affaiblir ces gardes.

## Qualification épinglée et fin attendue

Le premier appel à e2e_code_sync a été refusé avant les tests : `courant`
pointait encore sur fc64aca6f3, trop ancien pour les sources 2589c50f6b.
Pas de moteur rebâti, pas de changement de courant. Les contrôles ont ensuite
été rejoués avec le pin exact du pousseur :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.

Sur 00061726d1 : Money 6/6, Money core 8/8, JSON Schema 8/8,
évolution 2/2, configuration 38/38, e2e_code_sync 27/27 ; aucun ignoré.
Sur 476186d658 : Money 6/6, avec prix absent relu NULL et propriété Money de
relation (écriture, devise refusée, changement d'échelle refusé).
Journaux et SHA dans le rapport `02-reprise-money-field.md`.

Reste pour l'atterrissage : attestation check_features de la tête exacte
propre, dépôt au pousseur, puis reçu landed/PR fusionnée et contrôle d'ancêtre.
La fermeture de ce ticket suivra ces reçus. Aucun service ni base de Lucie touché.

Le témoin étendu au défaut natif NULL est vert 6/6 sur 476186d658, puis
sur 6575b094df. Check_features 9/9 sur 6575b094df, arbre propre, pin 2589.
Premier enqueue refusé avant dépôt : `money` désigne aussi un module.
La recette prend le nom exact du témoin natif et requiert une nouvelle
attestation après correction des docs ; pas de modification produit ni rejeu
aveugle. Le pousseur est en pause sur son lot de recopie, sans intervention G.

## Fermeture (5 décembre 2026, G)

Le lot a atterri par le pousseur (PR 1218). À la fermeture, le témoin `tests/money_field.rs` est remonté dans le
binaire unique des e2e (`tests/e2e_money_field.rs`, monté par `tests/e2e/generer.py`), et sa cible `[[test]]` à part
est retirée de `Cargo.toml` (règle du 11 octobre 2026 : une suite neuve n'ajoute pas de binaire). Le README dit
qu'un champ `Money` porte une seule devise : il n'existe pas de champ multidevise. La lecture des textes localisés
(`money-reader`) et les conversions d'un champ peuplé (`money-evolution`) restent les lots suivants.
