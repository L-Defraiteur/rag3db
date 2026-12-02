# Money : un type de champ exact

Reprise du 2 décembre, après intégration de money-core (PR 1159, a021b3b0).
Contrat : rapport `01-rapport-de-la-session.md`, « Ce qui n'est pas commencé », premier lot.

Le catalogue ne connaît pas encore `money`. Le lot ajoute le type sémantique,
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
