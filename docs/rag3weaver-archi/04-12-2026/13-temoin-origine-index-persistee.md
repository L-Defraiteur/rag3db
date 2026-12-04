# Origine persistée : témoin A/B et réouverture

Ticket existant :
`docs/orchestration/tickets/2026-12-04-montrer-au-modele-la-progression-publiee-de-l-index.md`.
Contrat proposé par Archi7edfec1f89 (rapport12) ; aucun de ses mécanismes
n'est réputé implémenté par ce témoin.

## Préparation

Branche codex/archi-index-origin-witness-04dec, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-index-origin-witness`.
Base12ed776a4946f140e0e304a456e94831dc74a337, produitRecherche
ed118b2c7f0c9b2dfe47f4f61cdbd2bbec6f7c11. Pas de composition99aed ni UI.
Déclaration cfgtest coordonnée et libre côtéRecherche ; son extraction du
producteur est encore en préparation, pas transférée.

Module neuf index_origin_tests.rs : attache réelle, index réel à barrière
locale,15sources identiques ; HEADA/brancheorigin-a puis brancheorigin-b et
commitvideB. Le changement de référence n'est PAS une preuve de changement
des octets ingérés. show_progress effectif sousB puis index achevé, fermeture
et nouvelhôte lisant mêmes données, réouverture et show_progress effectif.
Aucun appel LLM autorisé par la fixture ; pas de DOM revendiqué.

Captures incrémentales avant assertions : reçus initiaux et sousB, résultat
de fermeture, puis reçu du nouvelhôte et flux. Oracle de métadonnées externe
au produit seulement ; aucun Git ajouté dans carte_si_avance.

Le premier invariant de contrat est index_origin structuré sur le reçu d'une
NOUVELLE exécution, puis execution_id/root/brancheA/HEADobservéA, puis égalité
sousB et après réouverture. Si le premier manque, les suivants ne sont pas
qualifiés. L'absence ancienne ne doit pas être masquée : l'observation du
libellé « identité de lancement non conservée » est gardée séparément ; le
contrôle complet de compatibilité d'un reçu ancien reste distinct du juge de
capture d'une nouvelle exécution.

Prépublié avant exercice unique, arrêt au premier rouge. Aucun produit partagé,
UI, fusion, file, modèle réel, service utilisateur ou donnée Sairen.
