# Des appels facturés par Google ne sont pas dans le registre de dépense

- **État** : ouvert, le 29 novembre 2026
- **Famille** : produit
- **Gravité** : moyenne. Le plafond du mois et celui des tâches lisent le registre : ce qui n'y est pas n'est ni compté
  ni arrêté. L'écart est de 10 à 20 % de la facture.
- **Atteignable en service** : oui. Facture Vertex du 23 novembre 2026, comparée au registre de la tablette.
- **Touche rag3weaver** : oui (`usage_ledger.rs`, la signature des appels `Caller`, `openai_llm.rs` pour le corps des
  requêtes Vertex)
- **Pour** : archi
- **Signalé par** : ca, à la comparaison de la facture du 23 novembre

## Ce qui s'est passé

La facture Vertex du 23 novembre 2026 compte, pour Gemini 3.8 Flash, **7,75 M** jetons d'entrée et **37,06 M** jetons
servis par le cache. Le registre de la tablette compte **7,17 M** et **30,13 M**, soit 7 % et 19 % de moins.

L'écart de la sortie (0,87 M facturés, 0,43 M comptés) avait une autre cause : la réflexion de Gemini, hors de
`completion_tokens`. Elle est réglée par le lot `billed-output`. Celui de l'entrée et du cache, non : ce sont des
appels **faits hors du registre de la tablette**.
- les hôtes de test et les e2e qui joignent Vertex pour de vrai ;
- les sessions qui appellent un modèle sans passer par un hôte ;
- luciepc, qui a son propre registre.

Aucun de ces appels n'est faux en lui-même, mais aucun ne se voit dans la page de dépense ni sous les plafonds.

## Ce qui est proposé

1. **Des étiquettes sur chaque requête Vertex.** Vertex accepte des `labels` par requête, et la facture se découpe par
   eux dans l'export de facturation. Chaque appel porterait :
   - `session` : la session qui appelle (`teammate:<backend>/<tâche>`, `chat:<backend>`, `gate`, une session nommée) ;
   - `agent` : la clé d'agent ;
   - `tache` : la tâche ;
   - et `poste` : le nom de la machine.

   Ces valeurs se prennent dans le `Caller` que le registre reçoit déjà (`usage_ledger::attribute`). Un appel sans
   `Caller` porterait `session: inconnu`, ce qui est déjà un renseignement.
2. **Les étiquettes déclarées, pas écrites en dur** : la liste des clés et leur source vivent dans une table livrée,
   que la copie de l'utilisatrice remplace. Les valeurs suivent les règles de Google (minuscules, 63 caractères au
   plus, jeu de caractères restreint), nettoyées à l'envoi.
3. **Le rapprochement** : un outil ou une page qui met en regard l'export de facturation, découpé par étiquette, et le
   registre de chaque poste. On voit alors d'où viennent les 10 à 20 % : un hôte de test, une session, luciepc.

## Les témoins

Par `fake_sse`, rouges d'abord :
- une requête d'un pas d'équipier porte `labels` avec sa session, son agent et sa tâche ;
- une valeur trop longue ou en majuscules part nettoyée ;
- un appel sans `Caller` porte `session: inconnu`.

## Le 30 novembre 2026 : une partie de l'écart venait de la lecture de la facture

Lucie a trouvé une cause de l'écart du côté de la facture elle-même. Pour lire le coût sans ses crédits gratuits, elle
décochait **tous** les crédits du rapport de facturation. Cela retirait aussi **les remises que tout le monde a**, dont
celle du cache. Les montants lus étaient donc plus hauts que le vrai prix.

**Le chiffre à comparer au registre** est celui où seules les **promotions** (les crédits Google for Startups) sont
décochées, les remises gardées. Les comptes en jetons cités plus haut (7,75 M d'entrée, 37,06 M de cache) ne sont pas
touchés par ce réglage : ce sont des volumes, et l'écart en jetons (7 % et 19 %) reste à expliquer par les appels hors
du registre. Un écart **en montant** attribué à ces appels doit être relu sur la facture lue de la bonne façon, avant
d'être imputé à un poste ou à une session.
