# Rhai annonce la lecture des résultats mais refuse leur port

- **État** : ouvert — refus observé, propriétaire dataflow à coordonner
- **Famille** : produit
- **Gravité** : composition de graphes refusée avant exécution
- **Atteignable en service** : oui, declare et rechargement de graphes
- **Touche rag3weaver** : oui
- **Pour** : propriétaire dataflow ED/Archi à coordonner

## Preuve et portée

TTY concession70b9eb4ae3, union9605, validation-haxmeebx :0/1/0 en20,97s.
DDL et ingestion14annonces réussies. Publication refuse exactement
s.results(Results) → r.value(Map). Le graphe joint SelectRecordsNode et
RhaiNode(script='input.value.filter(|hit| hit.data.energie == input.filter.must[0].field.value[0].value)',inputs='filter',filter=$filter).

src/dataflow/rhai_node.rs annonce les résultats de recherche rendus JSON,
et execute accepte effectivement Vec<UnifiedResult>. Mais schema.inputs
annonce Map ; graph_tool::check_port_types refuse Results→Map avant exécution.
Pas de réussite runtime revendiquée pour ce raccord. Une primitive déjà existante
peut convenir ; ne pas élargir tous les ports sans contrat et preuve négative.

## Reprendre

Log/source/rc/full et copie validation dans journaux-tty/2026-12-03-concession/
union-build-publish.* sur luciepc. Ticket concession principal reste distinct.
Pas de patch TTY runtime, pas de nouveau routage ou adaptateur. Le catalogue
peut progresser sans ce raccord, par SelectRecordsNode seul.

Fin : un témoin exact de composition réellement exécuté, cohérence catalogue/
validateur/runtime et refus d’un type réellement incompatible conservé.


## Coordination ED

ED confirme RO : deux validateurs refusent ce raccord (graph.connect et
graph_tool::check_port_types), tandis que execute accepte Vec<UnifiedResult>.
Pas de patch joué ni de vert transféré depuis SelectRecordsNode seul. Une
future correction doit couvrir les deux validateurs, l’exécution avec
input.filter et input.value, et le refus d’un véritable type incompatible ;
pas d’élargissement global Any ou Map↔Results. ED/dataflow et Archi coordonnés.
