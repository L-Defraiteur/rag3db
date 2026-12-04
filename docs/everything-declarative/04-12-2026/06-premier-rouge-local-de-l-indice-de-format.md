# Premier rouge local du contrat indice de format

Même [ticket de découverte](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
PC exclusivement. Source publiée avant passe : **5af16616b40c449d8f72dfc86421d8b08805b0c6**,
branche `codex/ed-format-hint-boundary-tests-04dec`.

## Portée exacte

C7 autorise la frontière locale format déjà vérifié + catalogue final → indice.
Les entrées de formats sont des fixtures, pas une détection ou une pièce réellement
reçue. Le seul Rust ajouté est un module `cfg(all(test, feature=code))` : six témoins
et une couture `hint` retournant explicitement None. Aucun appel de production,
injection modèle, réception, ReadFileNode, FileSource ou reconnaissance modifié.
Le rouge est donc celui d'un contrat local nouveau non implémenté, pas une observation
historique de réception défectueuse ou du parcours agent complet.

Les définitions viennent de `document_views::definitions()` et du constructeur réel
`backend_templates_tool_def()` ; les catalogues sont des fixtures explicites construites
à partir de ces schémas livrés. Le cas enfant préparé utilise le vrai `selected_tools`.
Ce n'est pas encore une capture d'Etanche/StepTools/Offered ni la preuve d'un schéma
avec backend créé. La validation JSON Schema seule ne garantit pas un chemin document
ou une autorité de backend : le futur contrat devra recevoir cette référence autorisée,
pas l'inventer ni la déduire d'un nom. Ce raccord demeure hors de ce rouge.

## Résultat et arrêt

Un seul exact joué :
`daemon_host::teammate_tools::format_hint_boundary_tests::a_parent_verified_attachment_has_a_short_action_from_the_offered_schema`.

- **0 passé / 1 échec / 0 ignoré**, rc101, assertion après compilation :
  `verified XLSX + final parent catalog must produce a bounded hint`.
- Cause locale établie : la couture publiée retourne None. Aucun assouplissement,
  implémentation ou rejeu après ce résultat.
- Superviseur **ROUGE/code101/restes[]/nettoyé**. Les cinq autres témoins ne sont pas
  joués : refus texte distinct, découverte ≠ lecteur appelable, enfant restreint/vide,
  inconnu/aucun droit, recomposition et révocation.
- Poste/common900s, plafond32G/swap0/j8, target session réutilisé par la garde réelle,
  **6 369 288 192octets** après passe. SDK2589 quatre pins avant/après conformes,
  aucun export supplémentaire dans la même portée, aucun changement de bibliothèque.
- Aucun fournisseur, service exposé, DB de scénario, UI, film, dépôt en file ni lot
  visiteur modifié. Pas de preuve d'adoption spontanée, de coût modèle ou de détection.

## Coordination et reprise

CP : lecture/code_tools/ReadFileNode, pas de contournement de FileSource, texte brut
exact conservé selon contrat. TTY : détection bornée sur octets, contrat à recevoir.
Archi : occurrence/source/réception. Son complément **5c3a6b6efde3fd35dbf90e75bfcfbf4613e81274**
précise que Composer accepte déjà d'autres fichiers mais TaskThread les envoie sous
images puis save refuse MIME : ce n'est pas une réception XLSX fonctionnelle et ce
constat corrige l'inventaire initial « images seulement » sans le transformer en droit.
ED : producteur de l'indice à partir de ces faits et de la façade finale, sans scout.

Avant implémentation : fixer le transport de la référence autorisée et de sa version
jusqu'au producteur ; conserver inconnus/hors droits, puis acquérir les verts locaux
et les contrôles d'action réels. Aucun nouveau hook de réception ou de read_file dans
ce lot isolé. Le premier rouge est conservé et le travail d'exécution est arrêté ici,
conformément à la consigne de coordination.

[Manifeste](format-hint-boundary-red-manifest.json) : **15fichiers**, SHA256
`de195af967cf4f003775c95bc3b8222fec9255ac979b51578f28cf3878e6fbfa`, preuves sous `/home/lucied/.cache/rag3weaver-build/journaux-ed/format-hint-boundary-20261204-red-v1`. Aucun transfert vers tablette.
Source WT : /home/lucied/git_workspaces/ed/04-12-2026-format-hint-boundary-tests.
