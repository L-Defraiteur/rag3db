# B2 : raccord du compteur et du vrai tour délégué

## Qualification initiale avant le rouge auxiliaire

Code figé `130444de4b8b41e92fd75fafa2b6c0fffec62368`, branche
`cx-archi-b2-runtime-03dec-r1`, base master `554dfab1a0` (FD intégré).
57 succès/0 échec/0 ignoré,4.42s ; portée `validation-c_dx4acm`
VERT/code0/restes[]/nettoyétrue. Les 7 fonctions nouvelles de raccord sont
incluses, avec le noyau indépendant et les régressions du registre/adaptateur.
Contrôles `cargo check --tests --no-default-features`, puis avec
`rag3db-native,daemon` : rc0,16.62s/22.70s. Pas d'attestation9/9 ni de dépôt
B2 au pousseur revendiqués. Aucun provider réel, service partagé ou GPU appelé.

FD : PR1221/source9b8/isoléaf482 VERT, intégré554dfab1a0 après bissection ;
Codeparsers a accusé réception puis redéposé son lot85adb322e3 à03:33:45.
Clôture du ticket de reprise FD : PR1222, intégré95014b1aae, ascendance vérifiée.
Le rouge du train initial reste archivé et non attribué.

## Interface livrée au Banc

Le manifeste du backend peut déclarer :

```json
{"teammate":{"delegation":{"max_depth":1,"max_usd":10,"timeout_s":600}}}
```

`max_usd` et `timeout_s` sont explicites, la profondeur racine vaut0, enfant1.
Le contrôleur de `teammate_loop` émet un Scope une fois par lancement de sa
boucle ; tous ses pas partagent ses bornes et son échéance monotone. L'identité
est émise par l'hôte : agent de tâche, session teammate:<parent>/<task>, run
neuf de lancement ; human=false. Aucun port de graphe ne crée cette racine.
L'absence de politique conserve le parcours antérieur ; un AgentTurn qui demande
une borne sans autorité parent est refusé, pas silencieusement promu racine.

La fabrique `agent_adapters` capture le Scope avant de traverser le graphe.
Le vrai AgentTurn crée son enfant (nom du rôle, run neuf), réduit les limites
par celles du rôle puis celles du nœud, sans prendre sa session depuis le port
`session`. La réentrée d'un outil de cet enfant reçoit la fabrique capturée
sur cet enfant, pour ne pas repartir du grand-parent. Les lectures anciennes
sans borne et les rôles B1 gardent leurs capacités.

`Scope::enter()` est une garde lexicale locale au fil, non transférable ;
`delegation::current()` sert au compteur unique. `MeteredLlm` appelle soit
Scope.reserve, soit la réserve ordinaire : jamais les deux. Sous B2, la borne
sortie est `opts.max_tokens` complet, pas l'historique observé. Le règlement
existant conserve le reçu et sa filiation ; chaque appel a une réserve et un
règlement, coût propre enfant compté une seule fois chez ses ancêtres. Les
réservations orphelines conservent leur borne dans ce budget de ressources.
La politique quotidienne/mensuelle existante est toujours vérifiée.

La sortie usage du tour donne run, session et ancestor_runs du contrôleur en
plus des tokens/modèle. Les refus de bornes arrivent avant callback ; un outil
qui entre après expiration est refusé avec raison dans sa trace.

## Rouges conservés et portée des preuves

- 7fe5 :4/0 rouge, garanties Metered non raccordées ; source publiée avant fix.
- 498b :3 échecs, dont2 fonctionnels (cap0/profondeur0) et1 JSON de harnais
  invalide pour l'identité. Le détail rectifie l'annonce initiale trop large.
- 3bd7 après raccord :55 succès/2 refus de ce harnais, aucun ancien rouge effacé.
- Branche témoin dérivée498b SANS raccord, source0523f8bf7f : seules les clés
  JSON sont corrigées ;3 vrais échecs/0 succès/0 ignoré,0.66s, puis le même
  fichier est reporté sur le raccord1304 et les57 passent.

Le vrai nœud traverse la fabrique après sortie de la garde TLS du test : il
prouve capture explicite, identité enfant intacte/session non forgée, coût
parent, refus cap0/profondeur0/élargissement de monnaie ou profondeur. Le modèle
est un Callback local derrière un Metered unique. Ce n'est pas le parcours IDE
complet du Banc, ni une preuve de reprise durable ou d'arrêt physique silencieux.

## Preuves

R=~/.cache/rag3weaver-build. Archive49 fichiers locale
`R/archi-b2-runtime-proofs-v1`, copie PC `R/archi-b2-runtime-proofs-copy-v1` ;
réhash intégral identique. Manifest SHA256 :
`e3659f8ad39786fdb6221db2f49797ed225aed9c2d4e92902b02e46bbed9d505`.
Journaux bruts, codes, cinq portées rouges/verte, neuf sources modifiées et
provenance exacte sont conservés hors target ; aucune recomposition de journal.

- Vert57 : `bce78cddf3673c57b0ae793720d7cc7426419fd7ebe3d0bd03ac9337ddebe00c`.
- Check sansfeatures : `8767aed5cb2b7384dace2a18b9446239f26e3b4c54fbd7cd8cdb2d37da8a3f22`.
- Check native/daemon : `51c7b6e547a81ab8c3e1a107f6e9c206650155c06538545580c5f518b055529d`.

Toutes validations à luciepc, poste cpu32G, timeout, Cargo-j8. Lib épinglée
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.

## Reprendre

WT privé deux hôtes `~/git_workspaces/archi/03-12-2026-b2-runtime` ; target
unique de session `R/archi-witness-close-02dec-target`, aucune passe active
après ces contrôles. Anciennes branches/rouges conservés ; pas de force push.

Banc a reçu source et hook pour qualification sur ses fabriques gardées49e85/
5560 : Identity→CaptureGate→contrôle registre→UN Metered→double. Sa garde UNKNOWN
sur réserve abandonnée reste nécessaire ; ne pas superposer Scope.reserve à
son Metered. Son tarif0.5USD/token exige une borne sortie effectivement petite
ou un tarif de fixture dédié : pas de contournement par historique préchauffé.

Restent ouverts dans le ticket B2 et son parent : qualification IDE réelle sur
doubles gardés, continuité et autorités entre pas/hôtes, corrélation des événements
parent/enfant, arrêt d'une génération silencieuse et reprise après redémarrage.
L'échéance ici contrôle l'admission ; elle n'interrompt pas physiquement une
fonction Llm qui ne rend pas. Aucun GO provider réel, intégration ou B2 complet
n'est déduit de ces57 verts. Après qualification d'un candidat complet : suites
requises/attestation exacte puis dépôt selon procédure, pas de master direct.

## Correctif du modèle auxiliaire : autorité conservée entre fils

Source actuelle du code : `e80c6314ee75dee23032fb491e20fad9e6cc20b9`, même
branche et WT. L'interface teammate.delegation ne change pas. Banc qualifie le
nouveau couple exact après report du delta ; aucun rejeu identique ni modèle réel.

Le parcours gardé6694a586ca obtient A17 mais reste ROUGE : parent3 et analyste2
sont signés, l'auxiliaire1 ne l'est pas. Le rapport Banc03-12/02 (516c2383a6)
et sa trace sont conservés ; la position avant les appels principaux n'établit
pas une antériorité au Scope. La source montre que le scout at_turn_start est
DANS teammate_loop après émission du Scope, mais son graphe est exécuté par un
nouveau fil qui n'a pas le contexte local. Le modèle Arc est transmis sans son
autorité. Correction de la première hypothèse du diagnostic, sans altérer la trace.

Deux témoins CPU b543402612, publiés avant implémentation du lien :2 échecs/0
succès/0 ignoré (validation-bkzpvnsv ROUGE101/restes[]/nettoyétrue). Ils montrent
identité/coût perdus et cap0 contourné lors d'un appel sur un autre fil.

Scope.bind_model lie le Scope EXISTANT au service modèle ; BoundModel réinstalle
lexicalement cette autorité autour de generate, en conservant client.name,
context_len, arguments, puits, réponse, identité et échéance. Il ne réserve rien
et ne fabrique pas d'acteur/racine. Le Metered interne reste l'unique compteur.
scout_llm fait cette liaison sur le fil du contrôleur avant transmission au
graphe, de sorte que les changements de fil ultérieurs ne perdent plus le Scope.
Sans Scope déclaré, le chemin antérieur reste inchangé.

Sur e80c :2/0/0 ciblés sans features (validation-lyqb8_80), puis62/0/0,24.36s
sous rag3db-native,code,daemon,openai-llm (validation-dogvhwli). Cette seconde
passe comprend les59 fonctions registre/adaptateur et les3 model_roles du scout.
Portées VERT0/restes[]/nettoyétrue. Pas de nouvelle attestation9/9 ou de dépôt
B2 revendiqué ; le parcours IDE appartient à la qualification de Banc.

Archive26 fichiers locale R/archi-b2-aux-proofs-v2, copie PC
R/archi-b2-aux-proofs-copy-v2, réhash intégral0écart. Manifest SHA256
491898ccd941c2bf52ba36896f6f77c429d3098a531cd197e84545b0eced0765.
Elle contient la trace Banc6694, le rougeCPU, les2verts, leurs codes et3portées,
les3sources exactes et provenance. Manifest v1/anciens rouges inchangés.
Journal régression :0ab8f33ca53b2484f3bdd0a4de6214f8ea6ae66068325f4ddee13cdffa3da51a.

Banc a reçu source/hook qualifiés ; source6694 et sa correction de sessionURL
c2d4c3f3bf restent sous son contrôle. Aucun de ses fichiers n'est modifié ici.
Les limites physiques/durables et la qualification IDE restent ouvertes ; ce
correctif prouve le transfert d'autorité, pas un arrêt de fournisseur silencieux.

## Parcours gardé final reçu du Banc — étape sur doubles acquise

Bilan publié52e2e8eea5 sur banc/03-12-2026-b2-parcours-garde, rapport
`docs/banc/03-12-2026/02-raccord-b2-au-parcours-ide-garde.md` relu. Source
qualifiée b56ef59dc5 (runtime B2e80c + ownershipf8b + fixtures du Banc) :
13/0/0,34.84s, validation-n1tgw7tv VERT0/restes[]/nettoyétrue. Zéro erreur
scout dans ce journal ; réponse de fixture conforme knows/queries/usages.

A17 fichier/UI :6générations réelles,12lignes réserve/règlement, coût synthétique
0.000050USD, zéro réserve ouverte. Cas enfant0 :0HTTP/0ligne enfant, refus
max_usd visible reçu par le parent et aucun rapport fabriqué ;3générations
parent/scout,6lignes réglées0.000022USD, zéro réserve ouverte. Les identités
scout/parent et enfant/session/ancestor_runs concordent avec le ledger ; compteur
unique, capture, gardes et6régressions de cumul conservés. Les2journaux agent
ont début/fin et step_done durables, aucun agent pending. Deux films inspectés
par Banc. Ces montants restent synthétiques, pas un coût ni un solde Vertex.

Selon vérification intégrale du Banc :619fichiers PC/tablette identiques,
archive R/banc-b2-scout-schema-20261203-b56ef59dc5, manifeste
 ee3620736eb583dba778c7a3321755025530dd1df4d1b010dcb9ea51fc3466b3.
Les rouges précédents restent archivés ; le nouveau vert ne réécrit pas leur
chronologie. Aucun job Banc actif, aucun provider réel ni F9/dépôt du couple
complet revendiqué. Ownership est déposé par orchestration sous
archi-witness-owner-03dec surf8b31dab7a, pas encore annoncé intégré.

Le ticket B2 reste ouvert : qualification d'admission/parcours sur doubles
acquise ; prévol réel, continuité/arrêt physique/reprise durable et intégration
produit restent distincts. Aucune opération de file supplémentaire ici.
