# Référence ouvrable non établie dans le retour Markdown

## Résultat de la vérification hors ligne

Suite limitée du rapport10, sur les reçus immuables de `9e19a3336e`.
**Blocage conservé, aucun nouveau parcours natif, modèle ou changement du double.**
La condition d'une référence publiquement ouvrable n'est pas établie.
Le vérificateur de pièces/contrat termine rc0 : cela vérifie le constat du
blocage, pas une ouverture de fiche réussie.

Seuls `scripted-actual-evidence.json` et `search-extension.json` ont fourni les
données de cette analyse ; aucun stock, attendu, fiche métier ou table interne
consulté pour obtenir un identifiant. Les 22 entrées du manifeste du rapport10
sont revérifiées taille/SHA, sans modification.

## Ce que le résultat et le contrat permettent vraiment

Le corps du vrai tour d'outil `catalogue-search-3` rend deux en-têtes :
`d6e44a3d` et `9723b4d0`, chacun huit caractères, puis `version=...` et l'extrait.
Aucun champ `ref`/référence VO, aucun UUID complet, lien de fiche ou argument
public d'ouverture n'est fourni. Le `target.id` des métadonnées identifie le
**backend**, pas l'annonce. On ne peut pas le réutiliser comme ID de fiche.

L'opération réellement offerte `atelier-vo/fiche_vo` accepte `filter` et `view`.
Sa description autorise notamment `ref` et `version` avec égalité. **Un filtre
sur version est donc un critère public valide**, mais le contrat ne garantit
pas que deux annonces ne partagent pas cette version. Ouvrir la première ligne
qui satisfait ce critère ne prouverait pas qu'il s'agit de la première annonce
classée. Aucune duplication réelle de ces deux versions n'est prétendue ici :
c'est la garantie d'identité qui manque, pas un contre-exemple stock inventé.

Les trois opérations offertes sont catalogue_vo, fiche_vo et search_vo. Aucun
contrat de résolution de l'identifiant court n'y apparaît, ni paramètre court-ID
dans la fiche. Le type générique du champ `filter.field.key` n'est pas une
preuve qu'un préfixe d'UUID serait une identité complète et reconnue. Aucun UUID
complété à partir du stock, aucun ID deviné, aucune égalité sur métadonnée
interne non documentée tenté.

Le parse JSON du double du rapport10 est bien trop étroit pour le Markdown.
Le remplacer par une lecture des lignes `version=` corrigerait le format mais
pas la garantie d'identité. Une recherche secondaire du catalogue sur cette
version serait un autre parcours de résolution ; elle n'a pas été ajoutée pour
escamoter la condition « référence ouvrable présente ». Aucun filtre secondaire,
rejeu ou ouverture spéculative n'est réalisé.

## Contrat manquant et bornes

Il faut que le résultat lie publiquement chaque annonce à son identité ouvrable,
ou qu'une règle publique déjà offerte résolve exactement cet identifiant affiché.
Ce constat ne demande pas une interface parallèle à ED et aucune session n'a
été contactée. Aucune modification produit, du gabarit ou du rendu n'est comprise
dans cette passe limitée au harnais. Le suivi reste au ticket parent existant.

Le BM25 réel du rapport10 et ses deux candidats sont conservés, avec ses
avertissements : similarité lexicale0,59 sous0,88, séparateurs et mot court.
Recherche→fiche reste NONQUALIFIÉ. Filtre/fiches historiques restent distincts,
comme les verdicts rouges, l'API native, le frontend visiteur non prouvé et les
films antérieurs. Aucun oracle n'est fourni à un agent, aucun paiement, pose,
dépôt, nouvelle interface ou déploiement.

## Preuves

Dossier privé PC :
`/home/lucied/.cache/rag3weaver-build/banc-markdown-opening-reference-20261204`.
`verdict.json` garde le tour réel entier, le contrat effectif, ses champs et les
absences constatées ; `check.py`/`check.log`/`rc` reproduisent l'analyse sans
runtime ; `proof-manifest.json` indexe les quatre fichiers.
Worktree inchangé de code :
`/home/lucied/git_workspaces/banc/04-12-2026-catalogue-invocation`, branche
`codex/banc-catalogue-invocation-04dec`. Pas d'autre branche ni runner.
