# M1 sur Money intégré : reprise et qualification

Le retour M1 du3décembre à02:01:39 était un conflit à la repose, sur
`ir/src/value.rs`, `src/catalog.rs` et `src/schema.rs`, dans le train Money.
L'ancien pin `cec03535f0` et ses preuves restent conservés ; ils ne sont pas
réattribués à la composition. Aucun secret ou matériel réel de Lucie employé.

## Base accordée avec G

G a confirmé Money source `a29913e91c87ef7ea6668f29943c551653121c17`,
figée sur money-field. Son premier rouge était le témoin UI de prise de focus,
isolé vertx3 ; son suivi reste à G. Aucun rejeu manuel de Money n'a été lancé.

Une préparation privée a composé les sources a299 et cec sur
`cx-memoire-secret-money-r2`/`76208ca764`. Les marqueurs et stages1/2/3 ont été
archivés avant résolution. Cette reconstruction par patches nets n'est pas
faussement présentée comme le journal original du pousseur. Elle rencontre aussi
config et le ticket, en plus des trois chemins produit du refus initial.

Money a ensuite atterri par PR1218 à02:34:19 dans
`7264d3abc804105c52251d928c4c79bd6fe737ee` : seconde passe automatique
3555/0/147, navigateur116/0/0. Fresh fetch, ligne landed et ascendance vérifiés.
Le nouveau lot M1 part de ce master exact, branche
`cx-memoire-secret-money-r3`, commit produit qualifié
`a1c0015b2e37a4619b08e0a469cf94121ccb4783`. Le seul delta M1 est porté ;
les commits Money ne sont pas dupliqués, et aucun train en cours n'est pris
comme base consommable. Les ajouts master et Codeparsers sont préservés.

## Composition des contrats

- Money et Secret restent deux variants distincts. money_fields, le normaliseur
  Money et contains_secret coexistent ; Money garde sa Struct native, son entier
  signé exact et la devise/échelle déclarées sur le champ.
- Les validations Money précèdent chiffrement et mutations. create, ingest,
  update, lots et liens conservent leurs contrôles ; les redéclarations refusent
  toujours un changement de devise/échelle sans conversion explicite.
- config.validate conserve validate_secrets et money_spec ; le défaut NULL reste
  celui de Money et de Secret, sans repli en zéro ou chaîne vide.
- Sans clé, le Secret refuse d'écrire. AAD, clé enveloppée, non-divulgation,
  poignée/last4 et refus de configurations non protégées restent ceux de M1.

Onze fichiers/fonctions Money sont comparés octet pour octet à la base intégrée :
money.rs, derived_kb, entity_evolution, les six tests money_field ; money_fields
et normalize IR, money_spec/normalize config, validate_money_record/fields et
entity_config_to_entity_def. Résultats et SHA sont dans l'archive.

M1 traite un Secret chaîne, avec une brique Envelope sur octets. Le nouveau juge
prouve Money + Secret dans une même entité ; aucun constructeur Secret<T> ou
Secret<Money> n'est prétendu, aucune conversion Money en JSON texte.

## Qualification auteur sur a1c001

Source publiée et propre, lib épinglée2589c50f6b, poste CPU32G, high désactivé,
quota4CPU, j8, target privé de la session conservé :

| ensemble exécuté | succès / échecs / ignorés |
|---|---|
| e2e_secret_fields, vrais put/get déclarés | 3 / 0 / 0 |
| money_field natif | 6 / 0 / 0 |
| e2e_code_sync | 27 / 0 / 0 |
| e2e_fichiers_entite | 3 / 0 / 0 |
| secret_fields::tests CPU sans features | 7 / 0 / 0 |
| money::tests CPU sans features | 8 / 0 / 0 |

Le juge nouveau est publié avant sa première exécution. Il garde un entier
au-delà de2^53, la devise et l'échelle6 du champ, vérifie la Struct physique,
NULL, les refus flottant/devise/scale dans la valeur, les lots ingest/update
refusés avant mutation, Money vérifié avant chargement de clé et le refus sans
clé sans remplacer montant ni chiffré. Il scanne les fichiers privés après
fermeture. Les deux tests qui manipulent l'environnement de clé se sérialisent
par une garde de fixture ; uniquement des fichiers temporaires synthétiques0600.

Les filets du lanceur sont séparés des juges métier, aucun ignoré n'est compté
comme vert. Les rouges fonctionnels originaux Money et M1 restent sur leurs
sources ; ce vert de composition ne les remplace pas.

## Preuves, attestation et reprise

[Manifeste](03-composition-money-secret-manifeste.md) :50fichiers identiques
local/luciepc, SHA brut
`be96a2a5b28d727e2b3bcfeb38f96d6689e47fb66c349b931a9449f2b503d2af`.
Racines : `~/.cache/rag3weaver-build/cx-preuves-memoire-secret-money-conflit-03dec/`
et, pour la qualification à luciepc,
`~/.cache/rag3weaver-build/cx-memoire-secret-money-r3-03dec/`.

L'attestation check_features doit porter sur la tête documentaire exacte après
ce rapport ; son journal `check-features.log` fait foi. Avant redépôt, vérifier
source propre, Money toujours ancêtre, reçu de la matrice complète, puis fournir
le journal à l'enqueue M1. Aucun ancien GO, vert ou dépôt ne vaut pour cette tête.
Le ticket reste ouvert jusqu'à atterrissage et t0w3r reçoit le pin réellement
consommable avec son état exact. Résolution hôte M2, migrations, rotation, audit
complet et gestes de Lucie restent séparés.

WT local : `~/git_workspaces/memoire/03-12-2026-secret-money-r3`.
WT de qualification PC : `~/git_workspaces/memoire/03-12-2026-secret-money-r2`,
HEAD détachée de la source r3 (ce chemin a été préparé par Git seulement avant
l'atterrissage Money). Target PC : `~/.cache/rag3weaver-build/target-96-4ad3`.
Relire queue/log/landed avant toute nouvelle commande ; préserver les lots
et diagnostiquer tout rouge avant rejeu.
