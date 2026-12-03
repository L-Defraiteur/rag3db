# Un arrêt de fixture peut être absorbé pendant le démarrage d'un thread HTTP

État : OUVERT — défaut reproduit, aucune correction qualifiée.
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
vivant et absence d'arrete. Aucun train complet rejoué. Pas de correction livrée.

Le gestionnaire stop lève SystemExit ; la restauration interrompue du verrou peut
masquer cette intention d'arrêt par RuntimeError. Le nettoyage Rust contient un
waitpid sans borne : risque d'attente cohérent, site historique précis non prouvé.

À qualifier : préserver l'intention d'arrêt dans la fenêtre injectée, sortie bornée
et événement final, rouge avant/vert après ; test Rust exact sur tête composée.
Un éventuel bornage du nettoyage ne doit pas masquer un processus survivant.

[Rapport, limites et archives](../03-12-2026/05-attente-du-test-profil-etranger.md).
[Suivi activation](2026-11-12-gerer-activation-et-residence-des-modeles.md).
Le ticket fermé du13nov concernait une panique de connexion AVANT sous-processus :
signature distincte, pas de réouverture déduite.
