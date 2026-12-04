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

## Premier exercice et premier invariant manquant

Témoin prépublié6c6df5abeca0e7f5df03ee629e8309919c1933ad.
Tête exécutée **c39159adaad8b612e33b1b649feb46e223dfa446** : seul historique
du ticket ED restauré depuis4d3a50 après la prépublication du témoin.
Aucun changement de code entre6c6 et c391. Les deux commits sont poussés.

Un seul exact sous posteCPU32G/j8, SDK2589c50f, targetArchi unique,
timeout1200/confineur1100 : **0/1/0,rc101,4,65s**.
Filtre `daemon_host::worktrees::tests::index_origin_tests::a_started_index_keeps_its_origin_after_branch_change_and_host_reopen`.
Confineur `validation-k23y39wv` : ROUGE101/restes[]/nettoyé=true.

Séquence réellement atteinte et conservée AVANT l'assertion :

- GitTempDir15petits.rs, brancheorigin-a, HEAD
  `ba48c7ed57e64ebe07da55af2b60761fd51d1db2`.
- Vrai attach_worktree accepté ; reçu texte canonique Recherche sousA,
  root `/tmp/.tmptJOthV/rag3db-essai`, backend `7d79c8889047`.
  Carte kind/manifest/repo/sujets/titre seulement : **pas d'index_origin**.
- Vrai index retenu dans son embedder local, puis checkout origin-b et
  commitvideB `9e7556dffdbc8b0f18821f96276b940803a77803` : mêmes octets sources.
- Vrai show_progress pendant CET index : titre `rag3db-essai · origin-b`,
  identité texte git.branchB/commitB, aucune origine d'exécution structurée.
- Barrière libérée, RepoIndexedid64 à1796413822484 : ok=true,15fichiers,
 15symboles, brancheorigin-a portée par le suiveur, durée3285ms.
- Fermeture réelle du backend ok=true/closed=true. Premier hôte et handles
  détruits ; nouvel hôte sur mêmes données, backend réellement rouvert.
- show_progress du nouvel hôte : brancheB/HEADB dans le texte, aucune carte
  active et aucune mention « identité de lancement non conservée ».
  Ce libellé absent est une observation brute ; le protocole complet de
  compatibilité d'un reçu ancien n'est pas qualifié par cette passe.

**Premier invariant rouge : la NOUVELLE exécution acceptée ne transporte pas
de capture index_origin.** L'execution_id, origineA stable pendantB et sa
persistance après réouverture sont des assertions suivantes NON ATTEINTES.
Le brut constate néanmoins le changement de titre et les réponses réelles
sousB ; ne pas présenter ces observations comme des juges ultérieurs verts.
La présence de brancheA dans le verdict du suiveur ne constitue ni le reçu
canonique complet, ni un instantané persistant accessible à show_progress.
HEADobservéA/HEADobservéB ne prouvent pas le commit des octets ingérés ; les
contenus sources sont ici volontairement identiques pour isoler l'identité.

## Preuves et arrêt

Preuves exclusives sur PC, sans copie tablette :
`/home/lucied/.cache/rag3weaver-build/archi-index-origin-20261204/`.

- `run-c391.sh` : pilote figé/HEAD vérifié avant Cargo.
- `run-c391.log`, SHA256
  `26e4dc9eb95a357e75456f72a3c2a11390862a378ce95a5d834be75b824533ef`.
- `evidence-c391.json`, SHA256
  `01b8f5c77729d6ac3af292503f42e1914b409a9aede4276e212795e2d087467d`.
  Stage final `fresh_host_show_progress_under_b`, reçusA/B/réouverture et
  verdict/flux sauvegardés avant le premier échec.
- `source-c391.json` : pins et chemins du diff ; aucune union99aed/UI.
- reçus locaux `~/.cache/rag3weaver-build/validations/validation-k23y39wv/`.

Aucun runtime corrigé, aucun rejeu, UI, union, modèle réel, donnée utilisateur,
file ou fusion. Arrêt au premier rouge ; Recherche garde son extraction
canonique, aucun vertSCP ou ancien vertArchi transféré à ce témoin.
Première suite utile : implémenter la capture unique corrélée/persistée côté
Archi sur un parent explicitement compatible avec la projection Recherche,
puis reprendre ce même invariant sur une nouvelle tête publiée.

Manifeste local8pièces `manifest-c391.json`, SHA256
`cf9e3bb30d6f0473347f28e5f79a015c3c0825817bdb249cfc5a41c9b15ee943`.
Autorités privées restent locales ; aucune pièce vidéo/target n'est publiée.
