# Attente du test de profil étranger — relevé RO du 3 décembre

Relevé borné sur luciepc, vers 10:19–10:25, sans rejeu, requête fournisseur,
signal, modification de file ni action sur les processus.

## Passe et état observé

Passe `pusher-20261203-095819-095-search-in-files-2`, tête `66069dc543`
sur `88bfee518a`, témoin sparse déjà vert. À 10:25:34+01:00, le journal officiel
ne donne aucun verdict de cette passe après sa repose de 09:58:23. Le rouge témoin
de 09:20 concerne une passe précédente et ne qualifie pas celle-ci.

`lib.log` : 397606 octets, dernière modification 10:10:47 ; dernière ligne :
`model_source::activation::tests::profil_etranger_entre_processus_est_refuse has been running for over 60 seconds`.
Deux instantanés espacés de cinq secondes conservent taille et date du journal.

Le lib PID 2554485 reste vivant (parent cargo 2553085, PGID 2553084).
Son thread 2708149, nommé `model_source::a`, attend dans `wait4` ; la fixture
Python 2708151, enfant du lib, attend dans `poll`. Les compteurs CPU du lib
progressent légèrement : on ne conclut pas à un gel de tous ses threads.
Onze enfants zombies sont observés ; le 2708482 est nommé `python3`, pas identifié
comme le sous-processus Rust exact. Aucun sous-processus Rust exact vivant n'est
identifié dans ces deux instantanés, sans conclusion sur son existence antérieure.
Le lib compte 784 threads. Les lectures syscall/pile sont refusées par /proc ;
aucun contournement. Le site utilisateur précis de l'attente n'est donc pas établi.

## Fixture et limites d'interprétation

La sortie standard de la fixture et le fd296 du lib désignent le même
`pipe:[2371676021]`. Cela décrit une topologie, pas la cause du blocage.
Les événements sauvegardés contiennent construction, chargement, chauffe, prêt,
cinq santés et un embed terminé ; aucun événement `arrete` dans cette copie.
Ce sont les appels historiques de la fixture, aucun appel effectué par ce relevé.

Le stderr sauvegardé contient `SystemExit: 0` levé par le gestionnaire `stop`
de `fournisseur.py`, pendant l'attente de démarrage d'un thread de requête,
puis `RuntimeError: release unlocked lock`. Ce constat ne prouve ni l'origine
du signal, ni une saturation, ni la cause de l'attente Rust.

Le source du test contient un `Command::output` du binaire exact ; le Drop de sa
fixture contient aussi un `waitpid` sans borne après SIGTERM. Ce sont deux sites
à distinguer : les observations accessibles ne permettent pas d'attribuer le
`wait4` à l'un d'eux. Aucun changement du code n'est proposé sur cette seule base.

## Signature du 13 novembre distincte

Le [ticket fermé du 13 novembre](../../tickets/closed/2026-11-13-un-test-d-activation-entre-processus-rougit-une-fois-sous-la-lib-entiere.md)
portait une panique à la connexion initiale du parent, avant lancement du sous-processus.
Aujourd'hui : attente persistante, lib vivant et fixture Python encore vivante,
avec traceback d'arrêt sauvegardé. Ni réouverture de l'ancienne course de port,
ni cause commune, ni attribution à search-in-files ne sont établies.

## Preuves conservées

Archive PC : `/home/lucied/.cache/rag3weaver-build/archives/emb-activation-ro-20261203-101944`.
Copie portable vérifiée : `/home/lucied/.cache/embarquement-notes/activation-ro-20261203-101944`.
Treize fichiers, tailles et SHA256 tous revérifiés ; manifeste SHA256
`51c3869193485fc3dd12b2a611f5a1110aeab415dd12eb291dd25bebfbde5762`.
Instantanés processus, détails d'attente et refus /proc, lib/resume/témoin,
état file/log/landed copié, événements et stderr de fixture, dernier checkpoint.
Aucun verdict final disponible à la borne de ce relevé ; aucune surveillance
ou relance supplémentaire engagée.

## Suite : verdict final et témoin discriminant

Le log officiel du 3 décembre à **10:35:30** et le resume final confirment
`ROUGE lib (code=124)`, rc de passe 1, pic déclaré 16202719232 octets.
Le lib ne donne pas de résumé final : la dernière ligne reste le témoin de profil
étranger au-delà de 60 s. Le témoin sparse précédent reste vert 1/0/0 en 6,01 s.
Aucun train complet n'a été relancé.

Le [témoin ciblé publié avant exécution](activation-timeout/witness.py), source
`2600c3f079`, exécute la fixture exacte extraite de `66069dc543`, sur Python 3.14.10
à luciepc, sous `POSTE_MEM_MAX=32G poste cpu timeout -k 2s 20s`.
Deux seuls fournisseurs privés, ports loopback éphémères, aucun modèle réel/SDK.
Il retarde le démarrage du thread de requête de 80 ms puis, par trace Python,
injecte SIGTERM exactement à l'entrée de `_acquire_restore` dans le thread principal.
Ce placement est artificiel et déclaré : il reproduit une fenêtre, pas sa fréquence.

- Contrôle sans injection dans cette fenêtre : SIGTERM, rc0, événement `arrete`.
- Fenêtre injectée : même enchaînement `SystemExit` dans `stop`, puis
  `RuntimeError: release unlocked lock` dans la sortie du verrou de Condition ;
  exception traitée par socketserver. La fixture est encore vivante après 0,6 s,
  sans événement `arrete` ; l'attente bornée du parent expire.
- Juge du témoin rc0 : les deux comportements attendus ont été observés.
  Ce vert est celui d'un reproducer de défaut, pas celui d'une correction.
  Ses seuls processus privés sont ensuite arrêtés/récoltés par son finally.

Le mécanisme d'arrêt absorbé est donc établi sur la fixture exacte et cohérent
avec le traceback et l'état poll de la passe. Un `waitpid` sans borne sur ce
fournisseur peut rester en attente. En revanche, la pile historique étant inaccessible,
on ne transforme pas cette compatibilité en preuve du site Rust exact :
Command::output versus nettoyage Drop reste non départagé par une pile du train.
L'origine et le moment du signal historique restent inconnus. Aucune attribution
à CP/search-in-files ni réouverture de la course de port du 13 novembre.

Défaut et suite : [ticket d'arrêt de fixture](../../tickets/closed/2026-12-03-un-arret-de-fixture-peut-etre-absorbe-pendant-le-demarrage-d-un-thread-http.md).
Avant de lever ce blocage côté diagnostic : correction qui préserve l'intention
d'arrêt malgré cette fenêtre, témoin dédié rouge avant/vert après exigeant sortie
bornée et événement final, puis test Rust exact de profil étranger sur tête composée
compatible. Un succès isolé sans injection ne suffit pas. Le train complet et le
redépôt restent hors de ce diagnostic, sans feu vert implicite.

Archive finale distincte :
`/home/lucied/.cache/rag3weaver-build/archives/emb-activation-final-20261203-103530` ;
copie portable `/home/lucied/.cache/embarquement-notes/activation-final-20261203-103530`.
Manifest initial des 12 journaux finaux :
`bad896bbbdd2f045e03e2178177583f361d3d2f2061e77ae709ce0fd6c0f80cd`.
Complete-manifest : 17 fichiers, tailles/SHA revérifiés sur copie portable,
SHA256 `bb3715e05507fb2e53fba6541ba05166c0022bb503bc1a39f9a9cf9d76da9e27`.
Il inclut aussi fixture exacte, témoin, sortie brute et runtime ; le manifeste
initial n'a pas été remplacé. CP informé du verdict puis du résultat discriminant.
