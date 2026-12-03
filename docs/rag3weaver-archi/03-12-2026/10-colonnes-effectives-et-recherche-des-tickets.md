# Colonnes effectives et recherche commune sur les tickets

## Reprendre

[Suivi existant](../tickets/2026-12-03-filtrer-les-tickets-par-acteur-et-occurrence-datee.md) ouvert. Source figée `66543032dff640a0a4a8bb8c44a0477e4aef746a`, branche `cx-archi-ticket-board-search-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-ticket-board-search`. Base master `9783e30b58` + code création `664f5b998c` et docs `2a8ecac702`, fusion automatique sans conflit produit. Ni source391 de lecture, ni source664 de dates n'est modifiée ou requalifiée implicitement. Documents/preuves sur branche distincte `cx-archi-ticket-board-search-preuves-03dec-r1`.

## État et colonne sont deux données

`list_tickets` renvoie les définitions `board.columns:[{id,title}]` depuis le **même host.board() que l'IDE**, à chaque appel, avec source/warning et révision de la projection. Pas de table de colonnes recopiée dans les outils. L'UI existante parcourt columns.map ; aucun nom ni nombre supplémentaire n'est fixé par ce raccord.

L'appartenance est lue parmi les cartes réellement présentes dans cette réponse, sur le seul repo canonique égal à la racine capturée. Les cartes d'autres projets ne sortent pas de la projection. Chaque ticket a `column:{id,title}` ou `column:null` si sa carte est absente. Un ticket clos n'est pas sur le board ouvert mais reste accessible par state closed/all puis read_ticket. Un ouvert peut aussi être hors tableau. Si aucun contexte board n'est fourni, aucune appartenance n'est inventée et un filtre de colonne est refusé ; une définition ambiguë/invalide est refusée.

Filtre supplémentaire : `column:"id découvert"`, ou `column:null` pour hors tableau. IDs et libellés, ordre et nombre sont ceux de la déclaration effective. Un ID inconnu demande une nouvelle découverte ; aucun alias todo/doing/closed supposé. State open/closed/all reste indépendant.

**Deux identifiants distincts** : les IDs de colonnes sont exactement ceux de l'IDE. L'ID d'accès d'un ticket reste la poignée scoped391 (hash racine:path), pas le joli card.id IDE (basename:path, susceptible de collision entre deux racines). Aucun UUID durable métier n'est créé. La parité d'occurrence se compare par repo canonique/path et colonne, pas par assimilation de ces deux sortes d'identifiants.

## Recherche hybride — réemploi confirmé avec CP

`query` de list_tickets garde son sens de sous-chaîne de métadonnées ; il n'est pas rebaptisé hybride. La nouvelle entrée **search_tickets** utilise la même sélection et les capacités existantes : Backend::tool_output_searcher → OutputSearch/HybridOutputSearch → search_in_files. CP a relu et confirmé ce réemploi. Aucun OutputKeep obligatoire, aucun moteur/index persistant parallèle.

Exemple d'appel :

```json
{
  "query": "traitement lent après une reprise",
  "state": "open",
  "column": "id découvert dans board.columns",
  "filters": [{"kind":"creation","from":"2026-12-02","to":"2026-12-03"}],
  "limit": 1,
  "offset": 0,
  "deadline_ms": 2000
}
```

Ordre effectif : autorité racine → sources courantes → état/colonne/predicats supportés → corpus texte admissible → blocs communs → BM25/sparse/fusion → offset/limit. **Jamais top-k global puis retrait des tickets interdits.** La question hybride ne subit pas au préalable le contains de list_tickets, sinon une reformulation ne pourrait rien trouver.

Le modèle sparse est celui déjà publié par le backend ; la couverture et la dégradation lexicale sont celles du moteur commun, exposées dans search. Sans signal sparse, il annonce BM25 seul ; ne pas présenter cette voie comme deux signaux effectivement acquis. Les témoins utilisent un sparse factice, sans provider réel, et vérifient le moteur réel.

La pagination est celle des **passages**, pas des tickets distincts. `search.total/returned/next_offset` garde ce contrat ; `unit:"passages"` et `distinct_tickets_returned` l'explicitent. `tickets` contient les métadonnées des seuls IDs trouvés, sans doublons, dans l'ordre de leur premier passage. Les tickets dont un filtre est inconnu ne sont pas classés : unknown_tickets/coverage et unsearched_unknown_tickets restent distincts des résultats de la question.

Chaque passage conserve ID scoped, path, lignes d'origine (1-based inclusives), texte, score et `source_hash` BLAKE3 du fichier complet. Le lecteur canonique fournit le hash du même texte que ses champs ; la recherche relit et vérifie cette version, lie chaque passage au texte/lignes réellement sélectionnés, puis revalide **toute la sélection** après classement, déclaration board et versions comprises. Mutation détectée : ticket_sources_changed, pas de passage périmé sous un hash neuf, pas de boucle de rejeu interne. `read_ticket` relit la version courante et rend son hash ; un ancien reçu ne force pas une lecture historique.

## Périmètre et rôles

Les trois chemins qui composent OutilsDuChat (chat, Etanche et adaptateur enfant) reçoivent le contexte hôte avant catalogue/intersection. La politique ED tools Option, rôles, appels publics et dry-run n'est pas changée. La source ne contient pas la route9605 vers backend créé : une future union doit conserver explicitement l'autorité projet ORIGINE, pas la déduire d'une cible créée.

Création au jour et inconnus : même contrat que le premier incrément. **Acteurs, commentaires/interventions, contacts mentionnés, créateur, assignés actuels/passés restent non implémentés** faute de faits typés/identités/historique canoniques. Une demande de ces filtres renvoie unsupported_filter AVANT le moteur, sans repli vers une recherche plus large. Le ticket garde le contrat ED personne/date dans la même occurrence, les sources et coverage à construire. Aucun registre ou auteur métier n'est inféré de la prose, de Pour, de Signalé par, de Git ou de mtime.

## Qualification exacte et limites

- 204dc7d5b4 : compilation du harnais refusée, type Mutex ambigu ; refus conservé, pas rouge fonctionnel.
- e0b5d3a992 : **rouge 0/2/0, 1,38 s**, vrai chat : board.columns absent et search_tickets unexposed. Portée validation-bkyzknul ROUGE101/restes[]/nettoyé.
- fc242d500d : **2/0/0, 2,06 s**, vrai chat : colonnes 2→5, renommage ID conservé/reclassement/ordre, clos hors board ouvrable, ouvert hors tableau ; recherche exacte uniquement dans le corps et relecture après mutation.
- **Source665 finale : 46/0/0, 28,66 s** : 5 nouveaux, 12 outils tickets, 4 board, 2 lecteur, 12 politique ED et 11 moteur commun/intégration backend. Reformulation sans recouvrement lexical avec faux sparse ; oracle global dont le meilleur est réellement étranger ; audit de corpus réduit au seul ticket admissible avant limit1 ; refus acteur indisponible sans nouvel appel au moteur ; mutation pendant classement sans ancien passage publié.
- **7/0/0 sans code, 0,01 s**, puis **F9 exact 9/9**, arbre propre. Portées validation-2wvdnv2f et validation-qzehw0uq VERT0/restes[]/nettoyétrue. 47 témoins distincts / 53 invocations CPU sur ces deux profils, pas 53 nouveaux juges.
- Rustfmt parse, diffcheck et 957 en-têtes tickets verts. UI tree identique à master978 : `4da705f4b58f8dff62f9e2da2fc3892b3ccd3c15`. Gabarits/locks/gitlinks/C++ sans delta.

Pas de navigateur, film, nouvelle qualification enfant de ces extensions ni lib entière revendiqués. Banc garde ses fixtures et la future parité API/DOM/A-B ; sa démo initiale d81+391 et sa composition live sont des lots séparés. Les verts enfant391 de Banc ne sont pas prêtés aux colonnes/recherche. Aucun provider réel ni changement de file/dépôt/master/service partagé.

## Preuves

Archive immuable `~/.cache/rag3weaver-build/archi-ticket-board-search-proofs-v1`, PC/tablette : **43 pièces / 729149 octets**, plus manifeste SHA256 `620fad0d5377487a00daa5559ee7aac9bb07d3024eb630806605ae892cb56370`, réhash zéro écart. Sources/diffs, recettes source-pinnées, refus conservés, journaux CPU et F9/détails, cinq verdicts, identité UI et relevés queue/log/landed. Poste CPU/32G, j8, délais et confineur communs sur luciepc ; SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
