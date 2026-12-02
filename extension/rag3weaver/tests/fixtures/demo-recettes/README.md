# What I have at home: the fixture of the recipes demo

The witness `backend_demo_recipes_tests` matches a fridge's list (`frigo.json`) against seven recipes (`recettes.json`)
by the fridges' rules of the demos (the contract of `demo-data/README.md`), written in the declared script
`backend/scripts/frigo.rhai`, with the demos' synonyms' table (`demo-data/ingredient-synonyms.json`) and the cupboard
(`backend/tables/placard.json`, never missing). `attendu.json` holds the ranking **computed by the demos' own script**
(`demo-data/scripts/recipes_fridges.py`, `rank`) on this fixture: the declared script, written apart, must give the same.

**The recipes are invented** for the witness, in the shape of the demos' structured recipes (`title`,
`ingredient_lines`, plus `steps`): those of Wikilivres and Wikibooks are under CC BY-SA 4.0, whose share-alike is a
decision still to take for this folder. No third-party data here.
