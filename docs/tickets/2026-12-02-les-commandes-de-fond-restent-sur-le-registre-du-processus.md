# Les commandes de fond restent sur le registre du processus

- **État** : ouvert (2 décembre 2026, écrit par tty)
- **Pour** : tty, avec le registre des runs de l'hôte
- **Famille** : produit
- **Gravité** : basse. En service, l'hôte tient le registre du processus : rien n'y change. Un hôte de test isolé
  (`with_background`) ne voit ni n'annule, à son arrêt, les commandes de fond lancées par ses graphes, et leur compte par
  tâche lit le registre du processus.
- **Atteignable en service** : non, un seul hôte par processus
- **Touche rag3weaver** : oui (`dataflow::run_nodes`, `daemon_host::teammate`)

## Ce que c'est

Depuis le lot `host-owns-its-registry` (2 décembre 2026), un backend ouvert par l'hôte donne à ses graphes le registre
de l'hôte (service `background`) : questions, écoutes, lancements en fond et leurs enfants. Les commandes de fond de
`run_nodes.rs` n'en passent pas par là : `suivie()` (ligne 148), `poignee()` (ligne 161) et l'inscription de la commande
(ligne 481) prennent `background::registry()`, celui du processus, faute d'un `NodeContext` partout. Le compte des
commandes d'une tâche (`teammate.rs`, `running`) lit là où elles écrivent, et reste cohérent avec elles.

## Ce qu'il faut

1. Inscrire la commande, et la retrouver, par le registre du contexte (`registry_of_ctx`) partout où un `NodeContext`
   est là, et passer ce registre à `suivie` et `poignee`.
2. Le compte d'une tâche lu dans le registre de l'hôte.
3. Un témoin : un hôte isolé lance une commande de fond par un graphe ; son arrêt l'annule, et l'arrêt d'un autre hôte
   ne la touche pas.

## Critères de fin

Le témoin du point 3, rouge puis vert.
