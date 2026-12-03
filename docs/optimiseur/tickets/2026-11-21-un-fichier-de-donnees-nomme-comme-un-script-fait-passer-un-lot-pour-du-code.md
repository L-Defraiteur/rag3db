# Un fichier de données nommé comme un script fait passer un lot pour du code

- **État** : ouvert (21 novembre 2026, écrit par G à la demande de c7)
- **Pour** : G (optimiseur)
- **Famille** : produit (l'outillage des passes : la garde du push)
- **Gravité** : basse. Un lot de scripts ou de données passe pour du Rust : il exige une attestation check_features et
  une passe de vingt minutes pour rien.
- **Atteignable en service** : non, le pousseur et la garde seulement
- **Touche rag3weaver** : non (`tools/poste/push_garde.sh`)

## Ce que c'est

`push_garde.sh --code-apporte` compte comme code tout fichier du crate que « quelque chose appelle ». `appeles_dans`
le décide par le **seul nom de fichier** : si `basename` du fichier se trouve, en texte, dans un fichier des racines
jouées (ou d'un script déjà appelé), le fichier est appelé.

Le 21 novembre 2026, le lot pusher-french-identifiers range deux listes de mots sous
`extension/rag3weaver/data/wordlists/{fr,en}/`, chacune avec sa licence `LICENSE`. Le mot `LICENSE` figure dans les
racines jouées : les deux licences ont été comptées comme du code, et le pousseur a refusé le dépôt (« le lot est rust,
pas scripts »).

## Contournement

Les licences sont nommées `LICENSE.txt` (dit dans le README des listes). Tout fichier de données dont le nom est un mot
courant (`LICENSE`, `README`, `VERSION`, `index.json`…) peut le refaire.

## Ce qu'il faudrait

Chercher un appel par le chemin relatif du fichier, ou par son nom dans une forme d'appel (`bash …/nom`, `python3
…/nom`, `source`, `include_str!`, `"…/nom"`), plutôt que par le nom nu n'importe où dans le texte. Témoin : un
`data/x/LICENSE` ajouté n'apporte pas de code ; un script renommé que run_e2e.sh appelle en apporte toujours.


## Lot voisin : documentation racine (3 décembre 2026)

La reprise du lot `pusher-root-docs-r1`, refusé le3décembre à00:53:07 pour
conflit de repose, est suivie dans
[Reposer le classement docs du pousseur](../../codeparsers/tickets/2026-12-03-reposer-le-classement-docs-du-pousseur.md).
Ce ticket est porté par codeparsers ; sa tête déposée est
`dddac520f666ffe3df43ac77ae3832cdecdc5d71`, branche
`cx-codeparsers-pusher-root-docs-03dec-r2`.

Son contrat classe les lots exclusivement sous `docs/**` comme docs, y compris
HTML, JSON et image. Il conserve les gardes et les mouvements touchant du code
hors docs ; sa copie isolée compte178 témoins verts. Les journaux rouges initiaux
et leur empreinte sont conservés dans le ticket de reprise.
Ce traitement de la documentation racine ne corrige pas la reconnaissance par
nom des données à l'intérieur du crate décrite ici : le présent ticket reste
ouvert, avec son porteur et ses critères de fin inchangés.
