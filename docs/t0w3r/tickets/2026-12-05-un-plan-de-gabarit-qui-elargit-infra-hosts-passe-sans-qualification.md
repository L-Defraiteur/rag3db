# Un plan de gabarit qui élargit infra.hosts passe sans qualification

- **État** : ouvert, le 5 décembre 2026
- **Famille** : produit
- **Gravité** : moyenne. `infra.hosts` dit quelles machines un nœud d'infra peut joindre ; l'élargir par un plan de gabarit
  ne devrait pas passer comme un changement anodin
- **Atteignable en service** : non aujourd'hui (aucun gabarit livré ne déclare `infra`) ; oui dès qu'un backend en déclare
- **Touche rag3weaver** : oui (`src/template_plan.rs`, `compatibility`)
- **Pour** : t0w3r-main (ou everything-declarative, propriétaire des plans de gabarit)
- **Signalé par** : t0w3r-main, au lot des hôtes accordés de `SystemdReadNode` (5 décembre 2026)

## Constat

Le lot `t0w3r/05-12-2026-allowed-hosts` ajoute au manifeste `infra.hosts`, que `SystemdReadNode` lit avant sa garde et
avant tout SSH. `compatibility` (`src/template_plan.rs`) refuse un plan qui change certaines clés (`storage`,
`workspace`, `search_graphs`, `graph_tool`…), mais pas `infra` : un gabarit qui ajoute une machine passerait sans être
qualifié.

## Suite et critère de fin

Un témoin, rouge d'abord : un plan qui ajoute un hôte à `infra.hosts` est refusé avec « change les machines qu'un nœud
d'infra peut joindre : à qualifier hors de ce plan » ; un plan qui en retire un passe. Puis la ligne dans
`compatibility`, à côté de `search_graphs` et `graph_tool`.
