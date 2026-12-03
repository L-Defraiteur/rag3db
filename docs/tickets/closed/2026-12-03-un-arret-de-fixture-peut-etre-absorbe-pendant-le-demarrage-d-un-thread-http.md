# Un arrêt de fixture peut être absorbé pendant le démarrage d'un thread HTTP

- **État** : corrigé — PR1236 intégrée le 3 décembre 2026 à 11:35:45
- **Famille** : produit
- **Gravité** : haute pour la validation : une fixture survivante peut immobiliser la lib jusqu’au timeout global
- **Atteignable en service** : non pour ce mécanisme reproduit, fixture CPU de test uniquement
- **Touche rag3weaver** : oui, tests/fixtures/residence/fournisseur.py et nettoyage du test d’activation

Périmètre : fixture CPU `tests/fixtures/residence/fournisseur.py`, arrêt et attente
parent ; suivi activation, compteurs/services réels hors périmètre.

Le 3 décembre, la passe search-in-files-2/66069dc543 termine ROUGE lib124 à
10:35:30. Son traceback de fixture montre SystemExit dans stop pendant
Condition._acquire_restore, puis RuntimeError release unlocked lock ; fixture
encore vivante dans poll et thread activation dans wait4 au relevé antérieur.
Site Rust historique non établi, pas d'attribution au changement CP.

Témoin discriminant publié2600c3f079, exécuté sur fixture exacte66069dc543 :
SIGTERM ordinaire sort rc0/arrete ; injection au point de restauration du verrou
produit le même traceback, exception absorbée par socketserver, processus encore
vivant et absence d'arrete. Aucun train complet rejoué à ce stade du diagnostic ; correction livrée ensuite, voir ci-dessous.

Le gestionnaire stop lève SystemExit ; la restauration interrompue du verrou peut
masquer cette intention d'arrêt par RuntimeError. Le nettoyage Rust contient un
waitpid sans borne : risque d'attente cohérent, site historique précis non prouvé.

Critères de correction (acquis ci-dessous) : préserver l'intention d'arrêt dans la fenêtre injectée, sortie bornée
et événement final, rouge avant/vert après ; test Rust exact sur tête composée.
Un éventuel bornage du nettoyage ne doit pas masquer un processus survivant.

[Rapport, limites et archives](../../embarquement/03-12-2026/05-attente-du-test-profil-etranger.md).
[Suivi activation](../../embarquement/tickets/2026-11-12-gerer-activation-et-residence-des-modeles.md).
Le ticket fermé du13nov concernait une panique de connexion AVANT sous-processus :
signature distincte, pas de réouverture déduite.

## Historique de qualification — 3 décembre

Porteur : embarquement, branche propre `cx-emb-fixture-stop-fix-20261203-r1`,
base `b598e3a3e2`. Les preuves historiques et l'ancien reproducer sont conservés.
Le nouveau juge de sortie `7459155aff` est ROUGE avant correctif (rc1,
fenêtre injectée : absence de sortie dans les trois secondes).
Le handler de signal mémorise désormais l'intention d'arrêt ; la boucle HTTP
la traite par service_actions hors de la région socketserver qui absorbe les
exceptions de requête. Les gates de préparation la traitent aussi à un point sûr.

Trois cas privés verts : ordinaire, restauration du verrou, gate de chargement.
Ils exigent sortie bornée rc0, un unique événement final arrete, aucun survivant.
Le nouveau test Rust `residence_fixture_stops_during_request_thread_start`
exécute ce juge sous timeout global25s/kill-after2s, sans service réel.
Test Rust activation et qualification de tête composée en cours ; aucun dépôt
ni succès du test Rust historique ne sont encore déduits de ce vert Python.

## Qualification locale acquise

Source `a5f2d0ce4e`, base masterb598 : trois cas Python verts, nouveau test Rust
exact1/0/0 et profil étranger exact1/0/0, aucun survivant. Sélection activation
38 réussis/1 ignoré (fournisseur réel distant explicitement non qualifié).
Le premier rouge de compilation Command est corrigé et conservé avec ses preuves.
[Rapport de correction et conditions CP](../../embarquement/03-12-2026/06-correctif-arret-fixture-activation.md).
Attestation finale puis dépôt normal du seul correctif ; pas de redépôt CP.

## Livraison vérifiée — 3 décembre, 11:35:45

[PR1236](https://github.com/L-Defraiteur/rag3db/pull/1236) intégrée.
Source `23bc7477cc1f48b851920e754bd7ceb70d8b97ab`, landed
`b60d1dc733f93435445adea22fe5c00547857e38` ; ascendance de origin/master
revérifiée à la clôture. Le log officiel confirme VERT rc0 à11:34:37,
garde POUSSE à11:35:44 puis poussé à11:35:45 ; landed.tsv recoupe les deux SHA.
Attestation de source9/9, deux tests Rust exacts1/0/0 et juge Python3/3 acquis.
Les preuves locales restent archivées sur les deux postes :48 fichiers,
complete-manifest SHA256
`221f572446f9d9c0b5080533d22eb0d75ec6c968c3bd1ca6409c1f4400629568`.

Ce ticket d'arrêt de fixture est réalisé et clos. Le site du wait4 et l'origine
du signal historiques restent non prouvés ; aucune attribution au lot CP,
aucune réouverture du ticket du13nov. Le suivi activation parent et tous les
autres tickets restent ouverts. CP a été informé pour sa propre reprise ;
son lot n'est ni redéposé ni qualifié par cette clôture.
