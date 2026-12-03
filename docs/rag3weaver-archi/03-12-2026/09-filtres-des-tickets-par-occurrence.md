# Filtres de tickets : création déclarée et histoire non inventée

## Reprendre

[Ticket lié au board](../tickets/2026-12-03-filtrer-les-tickets-par-acteur-et-occurrence-datee.md) ouvert, capacités restantes cochées séparément. Source qualifiée `664f5b998c` sur `cx-archi-ticket-filters-03dec-r1`, WT `~/git_workspaces/archi/03-12-2026-ticket-filters`. Base `391aa573efacf094cc6c687de81c4cf67cad2797` inchangée, pas de requalification prêtée au lot initial ni de modification de sa branche. Preuves/docs sur branche distincte `cx-archi-ticket-filters-preuves-03dec-r1`.

## Contrat livré — incrément 1 seulement

Avec la feature code, qui fournit déjà le lecteur documentaire canonique :

```json
{
  "state": "all",
  "query": "terme recherché dans les métadonnées",
  "filters": [
    {"kind": "creation", "from": "2026-12-02", "to": "2026-12-03"}
  ]
}
```

Chaque clause est qualifiée par son kind, AND entre clauses ; toutes les contraintes d'une clause portent ici sur l'unique assertion de création déclarée. Bornes from/to calendaires ISO au jour, inclusives, au moins une requise. State et query s'appliquent comme avant, puis les filtres à ces candidats. Les périodes non qualifiées, inversées, invalides, null ou des instants à la place de jours sont refusées. Lecture seule : aucun root/project/path fourni par le modèle, aucune écriture ni fabrication d'ID/histoire.

La source de date est exclusivement l'en-tête canonique Ouvert le. `Readers::load` lit la déclaration documents/readers.json par son mécanisme existant, copie utilisateur comprise ; une erreur de chargement refuse le filtre. La lecture typée est suivie d'un contrôle de précision au jour et de validité calendaire. Pas d'UTC inventé pour une date de calendrier, pas de mtime, auteur Git, nom de fichier ou date trouvée dans la prose comme repli.

La réponse filtrée fournit :

- `tickets` : correspondances prouvées ;
- `unknown_tickets` : candidats dont la date est absente, illisible ou trop imprécise ;
- `filter_evidence` sur chaque ligne retenue/inconnue : clause, résultat match/unknown, source path/field/raw, date normalisée/précision day lorsque reconnue ;
- `filter_coverage` : candidates/matched/unknown/excluded. Une exclusion est une date reconnue hors borne, pas une absence d'histoire ;
- `misfiled` : signalement du lecteur canonique conservé.

Sans filters, ou avec [], le JSON initial reste identique et n'exige pas de lecteur de dates. Les builds sans code gardent la lecture initiale ; leur catalogue n'annonce pas les filtres et un appel manuel les refuse `unsupported_filter_feature`. Acteurs, commentaires, mentions et affectations demandés dans ce premier incrément : refus explicite `unsupported_filter`, jamais repli approximatif vers query/Pour/Signalé par.

## Sources et frontières avec ED

Inventaire borné de 956 tickets suivis au SHA des témoins : 803 sans Ouvert le, 152 valeurs libres, un seul ISO complet. Ce n'est pas une preuve d'absence de date métier ; c'est l'état des champs lisibles, et les formes non reconnues restent inconnues. Pour est un label courant de porteur/session, Signalé par l'origine d'un signalement, pas un créateur authentifié. Aucun historique canonique ticket→acteur/occurrence trouvé dans les lecteurs existants.

ED confirme les primitives utilisables : agent_key persisté pour les agents ; IDs/dates des messages et runs. Mais un message n'est pas un commentaire de ticket sans lien typé explicite ; rôle/nom d'affichage, Directory.Owner, by.kind/client ou MemoryTurn.author ne désignent pas automatiquement un créateur de ticket/personne. Aucune identité humaine durable ni projection d'événements métier ticket n'a été livrée ici.

Contrat proposé, **non implémenté** : identité ticket déclarée distincte de la poignée scopedpath391 ; occurrence source repo/vue/révision/path ; liens typés avec rôle creator/commenter/mentioned/assignee, actorRef, date source/précision et event_id. Réutiliser des reçus/messages typés de gestes confirmés, pas un nouveau journal ni une reconstruction opportuniste au READ. Coverage doit annoncer types/sources/plage/gaps/acteur-date inconnus. Doublons d'ID ambigus refusés, aucune génération/migration au scan.

Pour « Alice a parlé sur la période », une occurrence commentaire doit porter **Alice ET la date dans la période**. Alice D1 + Bob D2 ne suffit pas pour Alice D2. Deux clauses de rôles différents peuvent matcher deux occurrences du même ticket ; aucune jointure avec un autre ticket. Mention d'Alice par Bob ≠ intervention d'Alice. Ces clauses et leurs témoins futurs restent au ticket, pas revendiqués par le filtre de création.

## Rouge puis vert et limites de qualification

- Témoins publiés `af368ebc35` : 7 PASS / 5 FAIL / 0 ignored, 0,01 s, portée `validation-hbthrpbf` ROUGE101/restes[]/nettoyé. L'API initiale refusait filters ; vrai rouge fonctionnel, avant correctif.
- `edc9401297` : compilation refusée, ordre kind/value de Readers::read inversé ; corrigé avant reprise.
- `8bc734ef74` : 18 CPU verts, puis F9 rouge native+daemon sans code (Readers absent). Frontière de capacité corrigée, lecture initiale préservée et témoin sans code ajouté.
- `1a64dfb66a` : 18+7 CPU verts, puis F9 jeu large rouge (Readers::shipped était cfg(test)). Raccord à l'API production Readers::load, pas duplication ni extension forcée des features.
- **Source finale `664f5b998c` : 18/0/0 code, 13,15 s ; 7/0/0 sans code, 0,01 s ; F9 exact 9/9, arbre propre.** Portée `validation-yr3aqfqe` VERT/code0/restes[]/nettoyétrue. 19 témoins distincts / 25 invocations CPU sur ces deux profils. Rustfmt parse, diffcheck et 956 en-têtes tickets verts.

Pas de lib entière ni navigateur/film nouvellement qualifié, pas de test acteur/personne positif sans source canonique. Banc garde ses fixtures/parcours et reçoit cette interface/tête pour une composition distincte ; aucun de ses verts racine391 n'est transféré aux filtres. Démo initiale non bloquée par cette extension ; sa reprise enfant sur master d81+391 est un autre lot, sans ces filtres. Pas d'opération de file ni dépôt.

## Preuves

Archive immuable `~/.cache/rag3weaver-build/archi-ticket-filters-proofs-v1`, deux hôtes : 53 pièces / 570095 octets plus manifeste SHA256 `6381d4e718a96f5acb9012243fb81ef18491ac776bbe267a598e944c03b07aa4`, réhash zéro écart. Recettes/logs source-pinnés, refus conservés, détails F9, six verdicts, sources/diff et relevé queue/log/landed. Poste CPU/32G, j8, délais/confineur communs sur luciepc ; SDK épinglé `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`. Aucun modèle réel ni service partagé.
