# Une brique PDF pour les graphes : Typst ou HTML puis Chromium

30 novembre 2026, à luciepc. Demande de Lucie : une brique générique de rag3weaver qui produit un PDF, dont un agent se
sert dans un graphe (un livre de recettes à thème sur demande, un rapport, un devis). Nous livrons la brique ; l'agent
compose l'application. Lucie demande aussi : « ce n'est pas HTML puis conversion en PDF ? ». Les deux voies sont
mesurées ici côte à côte, sans code dans le dépôt : un projet jetable hors du dépôt
(`~/.cache/rag3weaver-build/etude-typst`, son propre target), le même livre dans les deux voies.

## Le banc

Un livre de 20 recettes à partir d'un `data.json` : un titre, puis par recette un nom, une image PNG de 1 200 × 800
(20 images, 15 Mo), 8 ingrédients et 8 étapes. Les deux voies donnent 41 pages A4 (chaque recette tient sur deux).

## Les mesures

| | **Typst 0.15.1** (bibliothèque Rust) | **HTML + CSS d'impression, puis Chromium sans tête** |
|---|---|---|
| Rendu des 41 pages | **71 ms** au premier appel (mise en page 31 ms, PDF 40 ms), **19 ms** au second (cache `comemo`) | **1,3 s** par rendu (`chrome-headless-shell 147 --print-to-pdf`, processus lancé à chaque fois) |
| PDF | 15,5 Mo (les images) | 15,3 Mo |
| Sommaire avec numéros de page | **oui** : `#outline()` donne « Recette 1 … 4 », « Recette 2 … 6 » | **non** : Chromium ignore `target-counter()` ; le sommaire sort sans numéros |
| Numéro en bas de page | oui (`set page(numbering: "1")`) | oui (`@page { @bottom-center { content: counter(page) } }`) |
| Sauts de page, en-têtes | `pagebreak()`, `page(header: …)` ; en-tête courant d'après le titre de section possible | `break-before: page` ; pas d'en-tête courant d'après le contenu (`string-set` n'est pas pris en charge, à notre connaissance ; non mesuré ici) |
| Poids embarqué | bibliothèque liée au binaire ; **binaire d'étude 54 Mo** (Typst, PDF, polices chargées d'un dossier) | **navigateur de 257 Mo** (`chrome-headless-shell`), ou celui du système (Chromium 418 Mo à luciepc) |
| Bâti à froid | **1 min 29 s** (`-j 8`, release, 296 crates, target 1,1 Gio) ; 17 de ces crates sont déjà dans rag3weaver | rien à bâtir ; un binaire à trouver ou à télécharger |
| Déterminisme, réseau | même entrée, même PDF ; le monde Typst ne sert que des fichiers locaux, **aucun paquet, aucun réseau** | dépend de la version du navigateur ; il faut couper le réseau d'une page qui en demanderait |
| Pour un agent | un langage que les modèles connaissent moins bien que HTML | HTML et CSS, que les modèles écrivent très bien |

## Les licences

**Typst** : `typst`, `typst-layout`, `typst-pdf` sont sous Apache-2.0. Sur ses 296 dépendances, toutes sont sous
Apache, MIT ou BSD, à trois familles près, toutes permissives :

- **Unicode-3.0** : la pile ICU4X (`icu_*`, `zerovec`, `yoke`, `tinystr`, `litemap`, `writeable`, `zerotrie`,
  `potential_utf`), pour la césure et le tri ;
- **Zlib** : `foldhash`, `slotmap`, `zlib-rs` ;
- **MPL-2.0** : `option-ext`, tiré par `dirs` **seulement si l'on prend `typst-kit`** (feature `scan-fonts`). La brique
  s'en passe : elle charge ses polices d'un dossier déclaré par `Font::iter` de Typst, en quelques lignes.

Les données HTML et MathML de `typst-assets` sont sous CC0, BSD-3 et licence W3C Document : une mention à porter dans un
NOTICE. **Les polices embarquées de Typst sont à écarter** (feature `embedded-fonts`) : elles comprennent New Computer
Modern, sous licence GUST, dont **NewCM10-Regular sous GPL avec exception de polices**. La brique livre ses propres
polices **sous OFL**, dans un dossier à part (Libertinus pour l'étude ; une sans-serif OFL à choisir).

**Chromium** : BSD-3, avec une longue liste de composants tiers. Le binaire se télécharge (Chrome for Testing) ou se
trouve sur la machine : il n'entre pas dans notre dépôt.

## La recommandation

**Typst pour le PDF.** Il est rapide (environ 20 fois plus que le lancement d'un navigateur), déterministe, sans
navigateur ni réseau, et il sait ce que l'impression demande : sommaire avec numéros de page, en-têtes, sauts de page.
Ses licences se tiennent dans la règle, sans `typst-kit` ni les polices embarquées. Son défaut, la connaissance plus
faible du langage par les modèles, se compense par la forme de la brique : **l'agent remplit surtout des données JSON**
dans un gabarit livré ; il n'écrit un gabarit que pour une application neuve, avec un gabarit d'exemple et un court
guide dans son invite.

**L'aperçu web** peut venir du même gabarit : Typst rend aussi en SVG (`typst-svg`, Apache-2.0) ou en image
(`typst-render`). L'IDE montre une page sans navigateur à embarquer.

**HTML puis Chromium** reste une voie de repli, si un jour l'agent doit mettre en page du HTML qu'il a déjà. Mais pas
pour un livre : sans numéros de page au sommaire, et avec un navigateur de 257 Mo à livrer.

wkhtmltopdf (LGPL, abandonné) et WeasyPrint (Python, hors de notre pile) sont écartés. `printpdf` et `genpdf` (Rust,
MIT) sont trop bas niveau pour qu'un agent compose un livre.

## La forme du nœud

**`RenderPdfNode`**, voisin de `ReadDocumentNode` dans `dataflow/document_nodes`, sous une feature **`pdf`**
(`dep:typst`, `dep:typst-layout`, `dep:typst-pdf`, sans `typst-kit`).

- **Entrée** : un port `data` (valeur JSON). Le monde le sert au gabarit comme un fichier virtuel `data.json` : le
  gabarit le lit par `json("data.json")`.
- **Configuration** :
  - `template` : un gabarit `.typ` **déclaré dans le backend** (`templates/pdf/<nom>.typ`), que la copie de
    l'utilisatrice remplace, comme les autres gabarits ;
  - `output` : le chemin du PDF, **sous la frontière d'accès déclarée** (`file_access`, comme `ReadDocumentNode`) ;
  - `fonts` : le dossier des polices, par défaut les polices OFL livrées ;
  - `max_pages` : une borne, par défaut 500.
- **Images** : par chemin, sous la même frontière. Une image d'une URL est **déjà téléchargée** par un nœud amont ;
  le monde n'a pas de réseau, **refuse tout paquet** (`@preview/…`) et tout chemin hors de la racine.
- **Sortie** : un port `pdf` = `{path, bytes, pages}`.
- **Jeu à vide** : `DryRun::Effect("write")`. À vide, le nœud **compile en mémoire et n'écrit rien**, et il dit la
  taille et le nombre de pages qu'il aurait produits.
- **Erreurs lisibles** :
  - Typst donne un message et un intervalle dans la source, que le nœud traduit en **`gabarit.typ:ligne:colonne`** ;
  - une donnée manquante ressort ainsi : « le dictionnaire n'a pas la clé `servings` », à la ligne du gabarit qui la lit ;
  - une image absente ressort comme « fichier introuvable : img/r3.png », un paquet demandé comme refusé.
- **Exécution** : la compilation tourne sur un fil bloquant, avec un délai borné. Le cache de Typst rend les rendus
  suivants du même gabarit quasi gratuits (19 ms).

## Le découpage en lots

1. **`pdf-world`** : la feature `pdf`, le monde (fichiers sous une racine, `data.json` virtuel, polices d'un dossier,
   paquets et réseau refusés), et une fonction `render(template, data, fonts) -> (pdf, pages)`. Témoins, rouges d'abord :
   - deux enregistrements donnent un PDF qui commence par `%PDF` et a le bon nombre de pages ;
   - une clé manquante est dite à sa ligne du gabarit ;
   - un `#import "@preview/…"` est refusé ;
   - une image hors de la racine est refusée.
2. **`render-pdf-node`** : `RenderPdfNode`, sa fabrique, son `dry_run` (`Effect("write")`) et sa frontière d'accès.
   Témoins :
   - un graphe déclaré écrit le PDF sous la racine ;
   - à vide, il n'écrit rien et dit pages et taille ;
   - une sortie hors de la frontière est refusée ;
   - le témoin d'inventaire des natures à vide reste vert.
3. **`pdf-fonts`** : les polices OFL livrées (une serif, une sans-serif, une mono) et le NOTICE (OFL, W3C, Unicode).
   Témoin : le rendu ne cherche aucune police hors du dossier déclaré.
4. **`pdf-recipe-book`** : un gabarit d'exemple (`templates/pdf/recipe_book.typ`) et un graphe d'exemple qui fait un livre
   à thème à partir de données. Témoin : le graphe joué de bout en bout par l'hôte, avec un faux modèle pour les données.
5. **Plus tard, si l'IDE le veut** : un aperçu SVG du même gabarit (`typst-svg`).

Aucun appel de modèle payant n'a servi à cette étude.
