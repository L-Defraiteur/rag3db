# Le pousseur refuse un vrai test dont cfg_attr est multiligne

- **État** : ouvert, faux refus reproduit au dépôt du lot mon usage
- **Famille** : produit
- **Gravité** : blocage de dépôt et coût d'une nouvelle attestation sur format équivalent
- **Atteignable en service** : oui, witness_check au dépôt Rust
- **Touche rag3weaver** : oui, outils de qualification ; pas de changement runtime requis
- **Pour** : orchestration / pousseur
- **Signalé par** : nect4r-main, tête3491f2dc9cb53174a394cc82a1dac107f056164c

## Preuve et cause

Le dépôt de hive-usage-view-03-12 est refusé avec « fonction de la tête du lot,
mais pas un test (#[test]) » pour
`the_hives_usage_is_read_through_the_host_without_exposing_its_key`.
Ce test existe sous #[test] et #[cfg_attr(...)] ; Cargo vient de l'exécuter
avec navigateur,3/3 témoins verts sans ignoré, puis attestation9/9 sur tête propre.

rustfmt étale cfg_attr sur quatre lignes. Dans pusher.sh:witness_check, le
parcours AWK des lignes au-dessus de fn accepte #[, commentaires, )] et
chaînes commençant par une quote, mais s'arrête sur `ignore = ...` au milieu de
l'attribut. Il ne voit donc jamais #[test], situé avant cfg_attr. La fonction
est détectée, son attribut test perdu. La nature du test n'a pas changé.

## Contournement borné et suite

Le lot mon usage remet ces cfg_attr sur une ligne, forme déjà utilisée dans le
dépôt. Même condition navigateur, même ignore hors suite, même test réel ;
aucune garde supprimée, pas de reclassement en lib ni de faux témoin. Nouvelle
attestation exigée sur la nouvelle tête. Le défaut de lecture des attributs
reste à corriger séparément dans l'outillage du pousseur.

Pour fermer : témoins de garde rouges puis verts pour attributs multilignes,
ordre #[test]/cfg_attr et doc comments ; vrais tests navigateur reconnus, vrais
non-tests/modules et erreurs de suite toujours refusés. Ne pas assouplir la
preuve de test réel ni la suite navigateur.


## Même frontière dans la sélection de la suite

Lecture de scripts/temoins_navigateur.sh : sa sélection grepe la chaîne
`feature = "navigateur"), ignore` puis fn dans les4lignes suivantes.
Un cfg_attr multiligne échappe aussi à cette découverte. Le contournement du
lot remet les3annotations sur une ligne ; la sélection retrouve effectivement
les3noms. Pour la correction durable, couvrir aussi cette sélection : aucun
vrai témoin ne doit disparaître silencieusement de la suite après rustfmt.
