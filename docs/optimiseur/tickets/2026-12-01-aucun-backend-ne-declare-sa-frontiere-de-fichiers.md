# Aucun backend ne déclare sa frontière de fichiers : les nœuds de documents refusent tout en service

- **État** : ouvert (1er décembre 2026, écrit par G)
- **Pour** : G (optimiseur), avec le lot `document-views` ; la forme est à valider par c7
- **Famille** : produit (rag3weaver : le manifeste d'un backend, les services d'un graphe joué)
- **Gravité** : haute pour la brique documents. Aucun usage en service ne se plaint aujourd'hui, mais aucun ne peut
  marcher.
- **Atteignable en service** : oui, dès qu'un graphe d'un backend lit ou écrit un document
- **Touche rag3weaver** : oui (`src/backend.rs`, l'enregistrement des services d'un graphe ; `src/config.rs`, le
  manifeste)

## Ce que c'est

`ReadDocumentNode` (lire un tableur), `RenderPdfNode` (écrire un PDF) et `ReadFileNode` hors de la source lisent la
frontière d'accès dans le service `file_access` (`Arc<RootPolicy>`). En son absence, elles prennent
`RootPolicy::closed()`, qui refuse tout chemin.

**Aucun code hors des témoins n'enregistre ce service** : ni le backend quand il joue un graphe (`backend.rs`, les
`services.register` d'un graphe), ni l'hôte. Le manifeste n'a pas non plus de clé pour le déclarer. Seul le harnais des
témoins (`document_nodes/tests.rs`) le pose. Dans un backend réel, lire `catalogue.xlsx` ou écrire `livre.pdf` est donc
toujours refusé (« la lecture hors source n'est pas autorisée, aucune racine permise »).

## Ce qu'il faut

Une déclaration au manifeste, lue au chargement, enregistrée comme service pour chaque graphe joué. Les vues bornées
de documents (lot `document-views`) la lisent aussi. Forme proposée, à valider :

- `file_access` : une liste de racines (chemins absolus, ou relatifs au dossier du backend), ou `"*"`. Le défaut reste
  fermé, comme le veut `RootPolicy`.
- Un secret reste refusé partout (`secret_file`), quelle que soit la frontière.

Témoin : un backend dont le manifeste déclare une racine lit un xlsx sous elle par un graphe, et refuse un fichier hors
d'elle ; un backend sans la clé refuse tout, et le dit.
