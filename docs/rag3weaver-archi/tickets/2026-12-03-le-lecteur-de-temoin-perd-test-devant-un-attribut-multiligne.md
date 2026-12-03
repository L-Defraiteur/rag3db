# Le lecteur de témoin perd `#[test]` devant un attribut multiligne

- **État** : ouvert ; constat source, sans exécution du contrôle ni dépôt.
- **Gravité** : un témoin valide peut être refusé à la déclaration du lot.
- **Atteignable en service** : non, outillage de dépôt seulement.
- **Touche rag3weaver** : non, `tools/poste/pusher.sh::witness_check`.
- **Famille** : moteur
- **Pour** : orchestration / porteur du pousseur.
- **Signalé par** : rag3weaver archi, le 3 décembre 2026.

## Rattachement et portée

Suite distincte du [ticket fermé sur les témoins qui ne sont pas des tests](../../../orchestration/tickets/closed/2026-12-01-le-pousseur-accepte-un-temoin-qui-n-est-pas-un-test.md).
Le contrôle ajouté par ce lot reste utile ; le présent signalement concerne un faux refus prévisible sur un vrai test.
Il ne rouvre pas le ticket précédent et ne concerne pas l'écrasement des journaux de relance.

## Constat source

Lecture de `tools/poste/pusher.sh`, base `b5352c2e50ea7752ed1f968028500274dc45b043`, lignes 184–210.
La copie installée à luciepc, `/home/lucied/.cache/rag3weaver-build/pusher.sh`, porte l'empreinte
`46ad89137ba979cefc7670d599972d206e0c33fa9a25c3c1a9fa35b3f0e63b17`, revérifiée en lecture seule.

`witness_check` retrouve la définition de fonction dans Git, puis remonte ses lignes précédentes.
Après retrait des espaces initiaux, seules les lignes commençant par `#[`, `//`, `)]` ou `"` sont conservées ;
toute autre ligne arrête cette remontée. La sélection des tests cherche ensuite `#[test` ou `#[tokio::test`
dans les attributs ainsi collectés.

À la tête exacte `edab01db216fd2511e4cd92cd1de8a463f8b725f`,
`extension/rag3weaver/src/daemon_host/ide_card_tests/answer_ack.rs`, lignes 130–135 :

```rust
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read() {
```

La remontée conserve `)]`, puis rencontre `ignore = ...` et s'arrête avant `#[test]`.
Le contrôle devrait donc classer cette fonction comme « pas un test », malgré sa déclaration Rust valide.
C'est une conclusion de lecture : **aucun appel de `witness_check`, aucun enqueue et aucun refus exécuté**
n'ont été produits pour ce constat.

## Impact réellement observé et possibilité de déclaration

La limite a été relevée pendant la vérification en lecture du chemin de dépôt du combiné ancre + carte.
Elle concerne le choix du nom du témoin déclaré, pas la qualification du code : ce nouveau témoin a réellement
été joué rouge puis vert, et figure dans les onze exacts verts sans ignoré de cette tête.
Voir `docs/rag3weaver-archi/tickets/2026-12-03-une-carte-accord-peut-rester-visible-apres-sa-reponse.md`
sur la branche `cx-archi-card-ack-preuves-03dec-r1`, preuves `9dddbd3323855aef8d9bfabba9b4b9578d3be318`.
Ce ticket carte n'est pas encore présent sur la base master du présent signalement.

Le témoin historique `the_page_of_a_task_follows_its_teammate_and_answers_its_approval`, dans
`extension/rag3weaver/src/daemon_host/teammate_tests.rs`, est également vert dans ces onze exacts.
Ses attributs monolignes et son `#[test]` immédiatement avant la fonction sont lisibles par ce contrôle.
Il fournit une déclaration possible en suite **navigateur**, sur la même tête, sans changer le code ni refaire
ses preuves. Cela ne vaut ni dépôt effectué ni autorisation de dépôt ; l'arbitrage du seul combiné reste distinct.

Aucun échec navigateur historique n'est attribué à cette limite d'outillage.
Aucun pousseur modifié, aucun test lancé et aucune mutation de file pour ce signalement.

## Attendu pour un futur correctif attribué

Reconnaître les attributs Rust multilignes sans perdre la frontière entre une vraie fonction de test et une
fonction ordinaire. Le cas ci-dessus devrait être reconnu comme test navigateur, tout en conservant les refus
des modules et des fonctions non tests. Une future prise devra établir son propre rouge puis vert ; aucune
qualification de correctif n'est revendiquée ici.
