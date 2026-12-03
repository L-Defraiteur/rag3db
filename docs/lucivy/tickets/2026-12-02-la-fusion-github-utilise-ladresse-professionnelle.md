# La fusion GitHub utilise l’adresse professionnelle malgré Git configuré personnel

- **État** : ouvert ; incident historique conservé, procédure corrigée pour les prochaines fusions, vérification future attendue.
- **Famille** : produit
- **Gravité** : moyenne ; violation de la règle d’identité personnelle des commits publics.
- **Pour** : lucivy
- **Atteignable en service** : non ; procédure d’intégration GitHub.
- **Touche rag3weaver** : oui, toute intégration qui emploie la même commande API sans adresse explicite.

## Constat réel

PR75 fusionnée par gh depuis le bon compte L-Defraiteur, sans author-email
explicite. Le commit75ab32e6d61a6657e2110d44ac9f076f4787e9a1 porte une adresse
auteur du domaine professionnel luciformresearch.com. Les commits locaux du
lot avaient été créés avec user.email personnel explicite ; cela ne pilote
pas l’auteur du merge créé côté GitHub. Vérification faite après la fusion.
L’omission du paramètre est celle de cette session ; le compte correct ne
suffisait pas. Aucun réglage de compte n’a été modifié.

## Traitement

L’historique poussé est conservé : pas de force push, amend, suppression ou
réécriture pour masquer cet incident. Aucun mailmap ajouté pour changer
son affichage. La règle dans docs/procedures/push-d-un-lot.md précise
maintenant --author-email luciedefraiteur@gmail.com et la vérification du
commit retourné. L’option a été vérifiée dans gh pr merge --help surluciepc.
Le pousseur suit un chemin Git local avec sa garde user.email ; son exécutable
partagé n’est pas modifié dans ce lot.

Fin : contrôle d’une prochaine fusion autorisée avec adresse explicite et
adresse personnelle réellement constatée ; conserver l’incident historique.
Ne pas faire une fusion factice ni changer les préférences GitHub pour ce
seul témoin. Porteur lucivy ; Lucie informée dans le fil. Le correctif moteur
et sa CI22/22 restent distincts de cette erreur opérationnelle.

## Vérification autorisée nect4r, 3 décembre après reprise PC

PR privée nect4r47, tête828dea7cd0a7e1f4995aef6523c3916d628f01cb,
deux CI vertes run47194853375 (console2m10, test4m39). La commande explicite
`gh pr merge 47 --merge --author-email luciedefraiteur@gmail.com --match-head-commit …`
a été REFUSÉE par GitHub : `GraphQL: Invalid email address (mergePullRequest)`.
Aucun merge créé, PR reste ouverte et CLEAN ; pas d'attribution professionnelle
acceptée en repli. La fusion principale nect4r précédente1c35234 porte déjà
l'adresse professionnelle, constat historique conservé sans réécriture.

`gh api user` confirme le compte L-Defraiteur et son adresse publique
professionnelle. `gh api user/emails` refuse404 faute de scope user ; aucune
extension de scope, authentification ou préférence de compte modifiée.
La procédure --author-email explicite ne suffit donc pas encore sur ce compte.
Porteur attendu pour l'adresse personnelle validée côté GitHub : Lucie ;
nect4r-main reprend seulement la fusion réelle de47 quand l'adresse conforme
est utilisable. Ne pas inventer d'adresse/no-reply ni omettre l'option.
Aucune nouvelle CI demandée pour ce refus de métadonnées.
