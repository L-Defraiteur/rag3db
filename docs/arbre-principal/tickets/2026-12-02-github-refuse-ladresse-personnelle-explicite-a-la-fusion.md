# GitHub refuse l'adresse personnelle explicite à la fusion

- **État** : ouvert — refus de l’API ; fusion Git personnelle réalisée sans résoudre le compte.
- **Famille** : produit
- **Gravité** : blocage de la fusion par API avec l’adresse personnelle imposée.
- **Atteignable en service** : non — opération de maintenance GitHub, hors runtime.
- **Touche rag3weaver** : non — compte GitHub et procédure de fusion de nect4r.
- **Pour** : orchestration pour la procédure ; Lucie pour les opérations sur son compte personnel.
- **Signalé par** : arbre principal, [qualification 3d](../02-12-2026/03-key-routes-qualified.md).
- **Ouvert le** : 2 décembre 2026.

## Constat et demande

PR privée nect4r39, tête f29fc5df60bcbf8866900dedfa75202ac47135fe,
CI46986830712 deux jobs verts. `gh pr merge --merge --match-head-commit ...
--author-email luciedefraiteur@gmail.com` refuse avec
`GraphQL: Invalid email address (mergePullRequest)`. PR toujours ouverte,
aucune fusion par API. Login actif vérifié : L-Defraiteur. L'API user/emails
n'est pas accessible avec les scopes actuels ; aucun élargissement de scopes
ni changement du compte n'a été tenté. Identité Git locale personnelle vérifiée.

La procédure impose cette adresse pour éviter l'adresse professionnelle.
Contournement borné préparé : commit de fusion Git à identité personnelle,
arbre strictement identique à la tête qualifiée, branche d'intégration distincte
poussée sans force. La PR et ses deux jobs restent les juges du contenu.
Aucun changement de code ni rejeu causé par cet incident d'identité.

Fin : rendre l'adresse personnelle explicite acceptée par l'API ou documenter
une voie de fusion personnelle conforme ; ne pas retirer silencieusement le
contrôle pour laisser GitHub choisir une adresse professionnelle. Opérations
sur le compte de Lucie restent à Lucie. Pas de token ni secret dans les preuves.

Preuve PC : ~/.cache/rag3weaver-build/arbre-key-routes-02dec/merge-api-refusal.txt.
Incident voisin : docs/lucivy/tickets/2026-12-02-la-fusion-github-utilise-ladresse-professionnelle.md.
