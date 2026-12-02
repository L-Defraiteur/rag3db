# Terminer le relais et construire la page « mon usage » de la ruche

- **État** : ouvert, relais à attester puis page bloquée sur deux atterrissages
- **Famille** : produit
- **Gravité** : capacité manquante — le client de la ruche ne voit pas encore son usage nect4r dans l'IDE
- **Atteignable en service** : non, le relais n'est pas encore déposé et la vue n'existe pas
- **Touche rag3weaver** : oui (`extension/rag3weaver/src/ide/nect4r_relay.rs` et la vue IDE)
- **Pour** : nect4r-main
- **Signalé par** : rapport `docs/nect4r-main/02-12-2026/01-rapport-de-la-session.md`, suite du lot « mon usage » décidé le 2 décembre

## Demande

Reprendre d'abord le lot existant `hive-usage-page` à sa tête publiée `506c0cd365c6c7cce7e8c8cc85f0645db954603f` :
vérifier le pousseur et le worktree, produire l'attestation `check_features` manquante sous `poste cpu`, puis le
déposer avec le témoin et la suite déclarés. Ne pas redéposer si une lecture fraîche montre qu'il est déjà en file ou
atterri.

Après atterrissage de **`hive-usage-page` et `ide-i18n-base`**, bâtir la vue `Usage.tsx` depuis une branche et un
worktree neufs tirés du master courant. Relier la page à `/ide/nect4r/me*` et à `/ide/nect4r/links`, respecter les
catalogues anglais/français et ajouter le témoin navigateur contre un faux nect4r. Les URLs absentes gardent le bouton
« bientôt » ; ne pas inventer le domaine, la recharge ou le lien d'information.

## Garde-fous et preuve

Le relais ne rend jamais la clé Customer et ne transforme jamais `nect4r_unavailable` en zéro. La page n'expose ni
revente, ni catalogue, ni clés d'équipe, ni trace. Les tests de la page doivent voir les réponses et refus attendus au
navigateur ; le push passe par le pousseur.

## Pour fermer

Le relais et la page sont chacun atterris avec leur preuve ; les dépendances sont citées et les URL commerciales
restent configurables.
