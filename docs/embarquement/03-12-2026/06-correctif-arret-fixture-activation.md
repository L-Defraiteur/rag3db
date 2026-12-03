# Arrêt de fixture activation : correctif et qualification ciblée

3 décembre 2026 — embarquement. Branche `cx-emb-fixture-stop-fix-20261203-r1`,
base `b598e3a3e23f0bf6fa3b2abfd8c1d4396af03fa7` ; source qualifiée
`a5f2d0ce4e58e313f917a467b94751d784f3b10a`.

## Changement

Le gestionnaire SIGTERM/SIGINT mémorise `stop_requested` sans lever d'exception.
`service_actions`, hors du traitement de requête qui peut absorber les exceptions,
traite cette intention et laisse le finally fermer la fixture. Les gates de préparation
la traitent aussi sans attendre l'expiration du budget de chargement.
Aucun chemin de service réel ni bibliothèque moteur n'est modifié.

Le juge dédié force la fenêtre de restauration de verrou par trace Python et
retard de démarrage de thread ; il est raccordé à un test Rust activation borné
à25s/kill-after2s. Les deux seuls SIGTERM de contrôle et celui injecté visent les
processus privés créés par ce juge, jamais un fournisseur installé ou un ancien run.
Les trois cas exigent rc0 dans la borne de3s, un unique événement final `arrete`
et l'absence du PID après récolte. Le finally nettoie ses enfants même en cas rouge.

## Rouge puis vert et base compatible

- Juge publié `7459155aff` sur fixture non corrigée : ROUGE rc1, arrêt ordinaire
  acquis, fixture survivante dans la fenêtre injectée. Journal `red.log` conservé.
- Fix `70aed4362b` puis préparation `877920ae81`, juge renforcé `2e96a3da27` :
  trois cas Python verts (ordinaire, restauration, gate de chargement avant écoute).
- Première compilation Rust sur877920 : ROUGE, `Command` non qualifié dans le
  nouveau test. Aucun test exécuté ; journal `activation.log` conservé, erreur
  corrigée par `a5f2d0ce4e`, sans masquer ce rouge.
- Sur a5f2 : sélection activation, 38 réussis/0 échec/1 ignoré en24,20s.
  L'ignoré lance un fournisseur réel distant par SSH : il n'est pas qualifié ici.
- Exact `residence_fixture_stops_during_request_thread_start` : **1/0/0**,0,43s.
- Exact `profil_etranger_entre_processus_est_refuse` : **1/0/0**,0,13s.

Les deux exacts sont des exécutions distinctes sous run_e2e, aucun train complet
ni lib entière d'auteur. Poste CPU32G, target propre et unique
`~/.cache/rag3weaver-build/target-emb-fixture-stop`, huit jobs maximum.
Lib explicitement épinglée :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
La garde du magasin confirme les trois planchers, aucun MOTEUR_ANCIEN ni bypass.
Sous-module codeparsers82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Aucun service d'embarquement réel déclaré pour ces tests.

L'attestation check_features doit être verte sur la tête finale documentaire,
arbre propre, avant le dépôt rust normal du seul lot correctif. Aucune suite
supplémentaire n'est exigée par required_suites pour ces chemins.

## Preuves et portée

[Diagnostic historique et journaux finaux](05-attente-du-test-profil-etranger.md)
et [ticket](../../tickets/closed/2026-12-03-un-arret-de-fixture-peut-etre-absorbe-pendant-le-demarrage-d-un-thread-http.md)
conservés. Archive de qualification PC :
`/home/lucied/.cache/rag3weaver-build/emb-fixture-stop-fix-20261203-proofs`.
`test-manifest.json` :29 fichiers, SHA256
`4b2052d45d7efa7d2356a84b4b6f59954cd4e1ed02bb9fa896321053a2c6be8e`.
Les quatre preuves communes (dont le rouge de compilation) sont copiées ; toutes
rapportent restes[]. Les deux exacts terminent avec code0 et ressources nettoyées.
Une copie portable fidèle et un manifeste final incluant attestation/dépôt sont
à conserver au même nom sous `~/.cache/embarquement-notes/`.

Le mécanisme de fixture est reproduit puis corrigé. Cela ne localise toujours pas
le wait4 Rust historique, ni l'origine du signal de la passe66069 : aucune
attribution au lot CP, aucune réouverture du ticket fermé du13nov.
CP consomme le pin correctif après son intégration officielle et recomposition
sur parent compatible ; son lot031 n'est ni redéposé ni déclaré qualifié ici.
Le ticket d'arrêt de fixture est clos après l'intégration officielle ci-dessous.

## Livraison officielle

[PR1236](https://github.com/L-Defraiteur/rag3db/pull/1236), intégrée à11:35:45.
Source `23bc7477cc1f48b851920e754bd7ceb70d8b97ab`, landed
`b60d1dc733f93435445adea22fe5c00547857e38`, ancêtre de origin/master vérifié.
Log officiel : VERT rc0 à11:34:37, garde POUSSE à11:35:44, poussé à11:35:45 ;
landed.tsv confirme le raccord. Seul le ticket d'arrêt de fixture est clos.
La limite d'attribution historique et les autres tickets ouverts sont conservés.
