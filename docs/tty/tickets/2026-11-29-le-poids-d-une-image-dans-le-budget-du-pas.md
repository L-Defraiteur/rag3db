# Le poids d'une image dans le budget du pas

- **État** : ouvert le 29 novembre 2026 par la session tty, après le chantier des images (`llm-image-parts`, `teammate-request-images`, `tty-paste-image`, `teammate-read-image`).
- **Famille** : produit
- **Gravité** : mesure manquante — une image jointe compte dans le contexte de chaque appel du tour, et le budget du pas ne la voit pas.
- **Atteignable en service** : oui, dès qu'une demande joint une image à un modèle qui voit.
- **Touche rag3weaver** : oui (`src/llm.rs`, `src/openai_llm.rs`, les bornes du pas de `daemon_host/teammate.rs`).

## Ce que c'est

Une image jointe à une demande entre dans le tour de l'utilisatrice (`Turn.images`) et y reste : elle repart, en partie
`image_url`, à chaque appel du modèle pendant le tour, comme les autres messages. Le budget du pas
(`teammate.step_context_tokens`, `step_context_share`) se lit dans les jetons que le fournisseur rend
(`prompt_tokens`), qui comptent l'image ; mais rien ne dit, avant l'appel, ce qu'une image coûtera, ni ne la nomme dans
le compte du contexte que voit l'utilisatrice.

## Ce qui est attendu

1. Le coût d'une image, en jetons, déclaré par modèle dans le catalogue (`templates/models/catalog.json`) quand le
   fournisseur le publie (Gemini : un forfait par tuile), et lu au fournisseur après l'appel sinon.
2. Le compte du contexte du pas (et `/context` au terminal) dit la part des images.
3. Une image déjà décrite par `read_image` peut ne plus repartir en partie image : la décision, et sa règle, à poser
   avec archi (table déclarée, pas en dur).

## Le témoin

Par un faux fournisseur qui rend des `prompt_tokens` : un tour avec une image, puis deux appels ; le compte du contexte
du pas dit la part de l'image, et la règle choisie au point 3 est tenue.
