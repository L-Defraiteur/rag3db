# What I have at home: the fixture of the recipes demo

The witness `backend_demo_recipes_tests` matches a fridge's list (`frigo.json`) against seven recipes (`recettes.json`)
by the fridges' rules, written in the declared script `backend/scripts/frigo.rhai`: a term folded and made singular word
by word, the synonyms' table of the demos (`demo-data/ingredient-synonyms.json`) giving the head form of its entry and its
Open Food Facts category, a recipe's line read against the vocabulary the longest expression first, the cupboard
(`backend/tables/placard.json`) never missing, the recipes ranked by missing ascending, used descending, title ascending.
`attendu.json` holds the ranking these rules give, and the traps it tests.

**The recipes are invented** for the witness, in the shape of the demos' structured recipes (`title`,
`ingredient_lines`, plus `steps`): those of Wikilivres and Wikibooks are under CC BY-SA 4.0, whose share-alike is a
decision still to take for this folder. No third-party data here.
