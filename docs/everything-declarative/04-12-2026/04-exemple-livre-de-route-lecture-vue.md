# Exemple livré de route → lecture → vue locale

Même [ticket site](../tickets/2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md).
Source qualifiée **bad60a46b51702d2a7059923531d9781d048205b**, branche
`codex/ed-template-local-route-04dec`, base a7975e784d. Aucun dépôt en file.

## Lacune et contenu

Banc a conservé le vrai retour vide à `backend_templates(query=routes)`, rapport20,
138e4beda8. La recherche existante porte sur nom, manifeste et README des gabarits,
pas sur le code interne ni tous leurs fichiers. Le README livré du carnet contient
maintenant ce vocabulaire et les chemins explicites vers un fragment `routes` et une
vue HTML. Aucun moteur de découverte ni description d'outil modifié.

Chemin prévu pour Banc, à exercer lui-même avec son profil :

1. `backend_templates({"query":"routes"})` donne un candidat `notebook`.
2. `backend_templates({"template":"notebook","path":"README.md"})` explique
   la composition et ses limites.
3. Les chemins fournis par ce README sont `examples/local-read.routes.json` et
   `examples/note.html`, lisibles par le même outil. Aucun chemin de dépôt à deviner.

L'exemple lie `GET /note` à l'outil existant `get_note` et à `note.html`, et
`GET /note.json` au même outil sans vue. `record` est un objet d'identité JSON passé
en requête ; le binding `entity=Note` reste celui du manifeste. Le résultat est le
record stocké, affiché par la vue avec échappement HTML. Les exemples sont opt-in :
le manifeste livré ne gagne aucune route active. Il faut fusionner le fragment et
copier la vue dans une copie du carnet. Aucun vocabulaire concession ajouté.

## Rouge, diagnostic, vert

- Témoin publié **78e3cedda81ab60428dfb5f9526b3f38162116e4** avant correction.
- `red-v1` : arrêt avant compilation, sous-module absent du nouveau worktree. Refus
  conservé ; gitlink exact initialisé, sans changement du SHA.
- `red-v2` : vrai témoin CPU **0/1/0**, rc101, recherche `routes` vide. La recette
  vérifie ce rouge attendu puis sort0 : son superviseur VERT ne repeint pas le test.
- Correctif de contenu publié **bad60a46b51702d2a7059923531d9781d048205b**.
- `green-v1` : découverte **3/0/0**, puis filtre supplémentaire inexistant
  `routes::tests`, **0 test**, explicitement refusé par la recette. Scope ROUGE,
  restes[], nettoyé. Diagnostic conservé ; aucun défaut produit établi par ce filtre.
- `green-v2` : même SHA, **3/0/0**, scope VERT/code0/restes[]/nettoyé.
  Garde des tickets :960 valides. Diff propre. Target mesuré5 880 025 088octets.

Le nouveau juge lit les fichiers du vrai ensemble de gabarits embarqués, via
`builtin_templates::root` et `backend_templates_at`, l'implémentation utilisée par
`backend_templates`. Il vérifie la découverte, la lecture du contrat, le lien à
`get_note` et son graphe de lecture, puis les vraies primitives `Routes::load`,
`find`, `arguments` et `render` : paramètre JSON décodé, rendu échappé, route inconnue
refusée. Les deux autres juges protègent découverte dynamique et refus de chemins.

**Limites** : CPU sans features natives, sans base ni HTTP ; le record donné au
rendu est une fixture, pas une lecture DB revendiquée. Ce n'est pas le vrai tour
agent du profil Banc, ni la sonde visiteur, ni une preuve serveur/droits publics.
Aucun service, réseau publié, modèle, droit, moteur ou runtime changé. Le seul Rust
ajouté est un témoin. Aucune nouvelle passe complète/F9 revendiquée ; les chemins
modifiés ne demandent aucune suite supplémentaire selon `required_suites.sh`.
La réception du vrai catalogue et le parcours navigateur restent à Banc.

## Reprise et reçus

PC uniquement :
`/home/lucied/git_workspaces/ed/04-12-2026-template-local-route` (source figée) ;
preuves sous `/home/lucied/.cache/rag3weaver-build/journaux-ed/`, préfixe
`template-local-route-20261204-`, les quatre répertoires conservés.

[Manifeste](routes-locales-preuves-manifest.json) : **48fichiers**, SHA256
`8a89a0b40907258ed212fe21c4458304adf6a795173798705069377efc8bc89d`. Métadonnées/hashes des reçus, aucun transfert vers tablette.
Sources/primitives précédentes a797 conservées ; ce lot ne dépose ni leurs dépendances
ni un autre lot par effet de bord. Aucun changement de file, master ou service.
