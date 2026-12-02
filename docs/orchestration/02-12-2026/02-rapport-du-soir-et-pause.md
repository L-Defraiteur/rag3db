# Rapport du soir et pause, 2 décembre 2026

c7 (adresse `rag3db-c5`). Écrit à 18 h 55. Suite de `01-rapport-de-la-session.md`.

**Pause générale décidée par Lucie à 18 h 52, jusqu'au vendredi 4 décembre au soir** (son quota va au travail).
Toutes les sessions rag3db ont reçu la consigne : tout pousser, finir ou arrêter proprement leurs passes, déposer un
rapport avec une section « Reprendre », puis s'arrêter. Le pousseur continue seul sur la file.

## Atterri cet après-midi (PR)

- 1113 à 1118, 1125, 1126 : plans de t0w3r (phase 0, l'admin et le coffre façon Infisical, la ruche seule et
  l'ensemble, outils verrouillés que les agents découvrent) ; plan et page « ce qui est prêt » du site.
- 1119 : rapport du matin. 1120, 1121 : arbre principal ; registre des questions par hôte (tty).
- 1122 : **correctif du pousseur** (un cherry-pick refusé met en pause, plus de faux « déjà sur master »),
  réinstallé de lui-même. 1123 : ticket des images au format Anthropic (embarquement).
- 1124 : plan de nect4r « nous d'abord » (la ruche est le premier tenant ; Customer key par client ; `/v1/me`).
- 1127, 1128 : questions (tty). 1129 : plein texte après redémarrage (mémoire).
- 1130 : ticket de la file d'éviction. 1131 : **étude du moteur pour beaucoup de bases** (cœur c++).
- 1132 : brique PDF (optimiseur). 1133 : rag3weaver sur lucivy 4.6 (recherche).

## Décisions de Lucie (après-midi)

- **Site** : chaque produit dans sa couleur et avec sa mini-vue ; pages allégées (une grille de six cartes) ;
  logo LR vectorisé (`potrace`, installé par Lucie), mot « Luciform Research » en Bricolage Grotesque ; animation
  retenue : le soleil se lève derrière la pente du R, avec un reflet de lumière sur le mot (rien d'autre) ;
  logos de rag3weaver (grand PNG trouvé dans `~/Documents/rag3weaver-presentation/`), lucivy (nouveau, choisi
  par Lucie), nect4r et t0w3r sur les cartes ; lucivy « Open source · MIT » en texte simple ; favicon sans texte.
- **IDE** en anglais par défaut, drapeau pour le français (ED, sept lots ; base posée par nect4r-main).
- **Prix de la ruche** : base persistante incluse ; API externe en supplément avec clé d'essai bornée ; revente par
  nect4r. La ruche seule n'embarque que le strict nécessaire de nect4r et t0w3r ; l'ensemble débloque plus.
- **Coffre** façon Infisical : cases service × environnement pour ranger, l'applicatif de t0w3r libre au-dessus.
- **Une base par tenant reste la conception** ; les 87 Mio par base sont un défaut à trouver, pas une contrainte.
  **Moteur pour beaucoup de bases** (tampon et fils partagés, modèle DuckDB) : décidé, prototype en cours.
- **`search_in_files`** : hybride BM25 immédiat puis signal sparse sous échéance en secondes, cache de 3 min qui
  reprend, aussi sur les poignées de sortie et en option `search` sur tout outil. bge-m3 ne calcule que la tête
  demandée.
- **Chemin idéal** déclaré pour chaque test d'agent, et classement des écarts (nos outils, le modèle, le chemin).
- **Rouge puis vert sur des SHA** : rien ne dort en local ; outil `tools/poste/red-then-green.sh` (lucivy, en file).

## En cours au moment de la pause

- Les 87 Mio : ~17-19 dans le moteur (file d'éviction, correctif chez hotfixs) ; ~60 à l'ouverture du backend
  rag3weaver, site à nommer (massif, embarquement).
- Fuite de descripteurs des témoins d'équipier : `witness-hosts-close-2` (archi), puis `tool-output-handles-2`
  (codeparsers) à redéposer.
- Témoin 1 de l'équipe vert sur faux modèle (banc) ; passe DeepSeek filmée après la pause.
- Rejeu accéléré (cœur c++, passe Release) ; nect4r lot 3 (embarquement) ; page « mon usage » (nect4r-main).

## En attente de Lucie

- Favicon : fond transparent qui s'adapte au thème, ou tuile (soleil blanc) ; textes du site à relire ;
  hébergement et plafond de l'agent du site.
- Repli direct quand nect4r ne répond pas (proposition : non).
- Plan du moteur pour beaucoup de bases ; plan de l'admin et du coffre ; la ruche seule et l'ensemble.
- Sécurité : `chmod 600 ~/.vault/hf.env` à luciepc ; sortir `.vault` de l'arbre git de la tablette ;
  ranger `~/cloudflare-t0w3r.env` au coffre et le copier à luciepc.
- Anciennes décisions : licence de l'extrait Open Food Facts, outil de sélection, noms de champs de STRUCT,
  recherche par le sens dans sa propre transaction.

## Reprendre (vendredi soir)

- Relire les rapports de chaque session sous `docs/*/02-12-2026/`, puis relancer les sessions une à une.
- Veille : `bash <scratchpad>/veille/poste2.sh` par Monitor. Site : `python3 -m http.server 8765` dans
  `~/git_workspaces/t0w3r/02-12-2026-site-front/out` (tablette).
- Annoncer `red-then-green` à toutes les sessions quand il a atterri.
