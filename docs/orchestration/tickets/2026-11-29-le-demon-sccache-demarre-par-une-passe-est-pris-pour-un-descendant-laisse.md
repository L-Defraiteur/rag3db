# Le démon sccache démarré par une passe est pris pour un descendant laissé

- **État** : ouvert (29 novembre 2026, orchestration).
- **Gravité** : défaut — un lot vert rendu « deux rouges d'environnement », et ses enfants en cascade.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le confineur des validations et le bâti des passes, `tools/poste/`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur et le confineur).
- **Signalé par** : c7, sur le diagnostic de tty.

## Le constat

Le 29 novembre à 17 h 42 puis 17 h 45, le train `listen-node-any-each+1` est rendu « deux rouges d'environnement » ;
`listen-async-nodes` et `ask-node` suivent, « parent rouge ». Le témoin
`dataflow::listen_node::tests::in_mode_any_the_first_end_comes_out_on_a_port_of_the_union_of_types` passe, mais le
confineur rend « ROUGE (descendants laissés après la commande) ». Preuves à luciepc,
`~/.cache/rag3weaver-build/validations/validation-mlch5yxz` :

- `verdict.json` : un seul processus laissé, `/usr/bin/sccache` (pid 891081) ;
- `recette.json` : la commande `run_e2e.sh --features openai-llm,anthropic-llm --lib <témoin>` a dû recompiler ; le
  serveur `sccache` que cargo démarre alors à la première compilation survit à la commande, par construction ;
- le témoin lui-même ne lance aucun processus.

## Ce qui est attendu

Le démon de cache de compilation n'est pas un descendant du témoin. Deux voies, à choisir :

- le serveur `sccache` est démarré **avant** la commande confinée (`sccache --start-server` hors du confineur), pour
  que la compilation s'y attache sans en lancer un ;
- ou le confineur reconnaît ce démon par son chemin et sa ligne de commande déclarés dans une table, et ne le compte pas
  comme laissé (il le dit à part dans le verdict).

## Le témoin à écrire, rouge d'abord

Une commande confinée qui compile avec `RUSTC_WRAPPER=sccache` sans serveur démarré : le verdict est vert, et ne nomme
aucun descendant laissé.
