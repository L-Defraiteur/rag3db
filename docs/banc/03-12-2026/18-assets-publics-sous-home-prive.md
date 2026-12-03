# Assets publics conservés sous HOME privé

## Refus causal et contrôle gratuit

Le premier réel699c0be587 conserve son défaut : ReindexFileNode puis
pieces/modeles.json échouent faute de tokenizer dans HOME privé. Le banc ne
réattribue pas le choix Python à cet incident et ne modifie ni film ni coût.

Témoin82c7e06a8c, nouveau processus/HOME vierge, variable tokenizer non transmise :
**0/1/0,0.00s**, tokenizer introuvable au chemin HOME privé attendu,
validation-vm_ipscc ROUGE. Les chemins publics avaient été résolus avant HOME,
mais volontairement pas exportés dans ce négatif. Aucun fournisseur ni hôte
modèle démarré pour acquérir ce refus.

## Correction de recette et index réel

Avant HOME, résoudre les deux fichiers publics du PC puis exporter explicitement :

```sh
export RAG3WEAVER_GRANITE_278M_TOKENIZER="$(realpath "$HOME/.cache/rag3weaver/granite-278m/tokenizer.json")"
export RAG3WEAVER_NAVIGATEUR=/home/lucied/.cache/ms-playwright/chromium_headless_shell-1217/chrome-headless-shell-linux64/chrome-headless-shell
# Vérifier -r tokenizer et -x navigateur AVANT env HOME=... .
# Le navigateur est ici le headless public effectivement choisi et résolu par realpath.
```

La recette de preuve probe.sh résout ces chemins avant son `env HOME=...`,
utilise un TMPDIR court et un HOME/XDG privé vierge, sans copier HOME ni asset.
Le chargement du tokenizer lit le seul asset public nommé ; aucun identifiant
SDK n'est lu, copié, affiché ni haché. Les variables paid et ADC sont retirées.
Le profil trois rôles est construit par le même prepare(false) que les autres
prévols du réel ; toute construction fournisseur est refusée et comptée.

Codebf9eb81839 : **1/0/0,5.30s,rc0**, validation-v2g_ueyj VERT0,
restes[],nettoyétrue. Le navigateur explicite est identique à celui résolu avant
HOME et ouvre about:blank. La montre réindexe réellement pieces/modeles.json ;
la table File porte une empreinte et Scope une occurrence actuelle. Le vrai
OutilsDuChat/read_file rend132lignes, dont MINI Cooper D Countryman, sans
avertissement index pas prêt. Aucun simple fs::read du juge substitué à l'outil.

Refus intermédiaire11a4edea92 conservé : tokenizer chargé et navigateur ouvert,
mais requête de preuve erronée sur la table de contenu partagé (file_path absent).
Correction du contrôle uniquement : lire les occurrences Scope actuelles,
RETURN _uuid, pas le contenu partagé. Le prévol ancre sa relecture sur une valeur
réellement présente dans la pièce ; aucune modification des données ou du runtime.

## Ce qui change pour l'agent et limites

Dans une future recette qui transmet ces assets, le lecteur dispose de l'état
indexé de la pièce et de sa portée Scope, au lieu du découpage refusé et de
l'avertissement index pas prêt. Aucun outil, instruction métier, taux, schéma ou
méthode n'est ajouté au prompt. Le choix du navigateur ne dépend plus du cache
privé : le headless public reste utilisé, sans repli accidentel vers Chromium
complet. Cela ne qualifie pas une nouvelle prise HD (aucun film modèle ici).

L'embarqueur reste absent, plein texte seul, vecteurs en dette ; la recherche
dense reste not available. Aucun nouveau service, GPU ou fournisseur. Ce contrôle
ne prouve ni découverte autonome des lecteurs documentaires, ni conception d'un
catalogue, délégation ou normalisation persistée. Il constitue une correction
d'infrastructure réelle distincte du correctif d'observation du rapport17 ;
aucun succès futur ni seconde dépense n'en est déduit. Les limites8192tokens,
Scope120s, budget mensuel/journalier et capture préalable restent inchangés.

## Preuves et reprise

PC : ~/.cache/rag3weaver-build/banc-concession-private-assets-20261203/.
red conserve le refus tokenizer ; green le refus de requête ; green-fixed
contient verdict.json, assets-before-home.json, tokenizer-resolution.json,
browser-resolution.json, indexed-models-read.json et la validation. Le manifeste
à liste explicite exclut HOME, TMP, caches et identifiants. probe.sh et son
prédécesseur sont conservés. Binaire de test compilé sous poste CPU/32G/-j4,
puis exécution confinée ; pas de fournisseur ni rejeu payé.

Worktree /home/lucied/git_workspaces/banc/03-12-2026-concession-ide,
branche banc/03-12-2026-concession-ide. Sourcequalifiée bf9eb81839.
Ticket : ../tickets/2026-12-03-le-home-prive-du-banc-oublie-le-tokenizer-granite.md.
