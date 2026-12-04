# Arrivée de pièce : témoin du vrai contexte — préparation seulement

Même [ticket de découverte/réception](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).
Cette branche de préparation part du runtime Archi **7efb068cd529ebd5e8a229ee0068f06bfae85976**,
sans lui importer le producteur ED ni une version active de docparsers. Elle n'est
pas la composition qualifiée et ne transfère aucun vert local.

## Dépendance exacte non satisfaite

ED local :3bf6acd988, preuves6c1895ef40,26contrôles purs et checkCPU. Insuffisants
pour prouver ce déclencheur : pas de génération réelle de contexte ni source reçue.
Archi :7efb068cd5, preuves42fc1cb2fc ; fichiers runtime figés. Il ne reprend que son
oracle HTTP dans un fichier de test séparé, pas une nouvelle réception concurrente.
Son rouge HTTP opaque reste distinct ; aucune correction inférée ici.
TTY : branche observée active jusqu'à22cc3a4795, sans pin final qualifié explicitement
transmis pour ce raccord. Une branche mouvante ou la réussite d'une sous-famille ne
remplace pas ce pin. À défaut, **préparer seulement, aucun build/test/raccord lancé**.

## Propriété et future composition

ED ne réserve ni ne modifie TaskThread, ide.rs, teammate.rs, daemon_host.rs, le store,
read_file de CP, docparsers de TTY ou le test HTTP opaque d'Archi dans cette préparation.
Archi confirme les fichiers figés et demande de prendre le récepteur entier :
config explicite, route, stockage unique et UI/bundle canonique ensemble ; jamais
un app.js isolé. L'accord sur le point d'injection exact reste à fixer avant édition
partagée. Le producteur ED est un module indépendant sans hook actif.

Après réception du pin TTY qualifié et de cet accord : branche de développement
neuve, composition complète7ef + producteur ED + commit(s) qualifié(s) TTY, audit des
fichiers protégés et des dépendances/locks, résolution documentée sans ancien vert
réassigné. Aucune modification du réglage public : hôte de témoin explicitement
opt-in4096/unePJ/mixte refusé, sous poste/common32G/j8 et budget borné. Aucun target
supplémentaire ni provider. Ne pas initialiser/régler une politique utilisateur.

## Trois témoins distincts préparés

[Protocole structuré](arrival-format-hint-witness-protocol.json).

1. XLSX synthétique générique déjà livré par Archi : vraie request avec octets,
   reçu hôte et occurrence du workspace, résolution sous garde existante et
   vérification hash/version, vraie sonde TTY sur ces octets autorisés, puis capture
   CallbackLlm du **vrai tour**. Le MIME ne sert pas de verdict. Lire le contexte
   et opts.tools de la même génération avant toute assertion.
2. Texte UTF8 : même réception et conservation, aucune mention XLSX injustifiée,
   contexte normal et référence de fichier conservés. Une extension trompeuse ne
   fait pas basculer le verdict. Pas d'édition du lecteur de code.
3. Révocation : conserver l'occurrence mais retirer réellement les outils au point
   existant (limite finale de boucle ou rôle autorisé) ; capturer la génération
   suivante. Aucun indice courant ne peut proposer un outil absent. Ce contrôle
   ne se réduit pas à filtrer une copie de liste dans un helper.

Le modèle scripté n'ajoute pas lui-même l'indice à ses turns, n'appelle pas une
fonction de test pour le coller après coup et n'invente aucune réponse outil.
Il capture puis termine par le protocole de pas existant. Ses choix ne prouvent
pas une adoption spontanée. Les fabriques externes/scout sont refusées ou absentes
du profil de fixture ; tout constructeur inattendu arrête le témoin, pas de repli.
L'indice ne lit pas la pièce une seconde fois par chemin disque et ne crée aucun
backend obligatoire. La source et la version résolues doivent rester attribuées.

## Point d'injection à trancher avant code

Une simple concaténation à frontier_message est insuffisante : ce message précède
le rafraîchissement/finalisation des outils de chaque génération. Pour satisfaire
la révocation, l'indice doit dépendre du même catalogue filtré que opts.tools au
dernier moment. Le contrôle final-call sans outils fait partie du contrat.
Décider avec le propriétaire de la boucle comment fournir ces faits de source et
un avis éphémère au modèle sans conserver une ancienne permission dans l'historique.
Ne pas écrire une seconde politique d'accès ou déduire une liaison lecteur/backend
par son nom. Ce document propose une frontière, pas un nouveau hook livré.

## Rouge puis vert et collecte à venir

Publier le vrai témoin compilable sur la future union avant correction. Le rouge
attendu doit être l'absence de notice dans la capture réelle malgré réception et
sonde réussies, pas une compilation, un skip ou le rouge HTTP déjà connu d'Archi.
S'il échoue plus tôt sur la réception, garder ce refus et ne pas le maquiller en
rouge d'indice. Premier nouveau rouge inexpliqué : arrêt et diagnostic, sans retry.
Sauvegarder réponses/mailbox/captures/modèle/schema/hash/scope AVANT fermeture.

Mesurer texte/action et poids effectivement remis à la génération, tokens seulement
si tokenizer déclaré, sinon inconnus. Aucun coût fournisseur ni conclusion d'adoption.
Le présent protocole n'est pas encore un test Rust type-checké ou exécuté. Aucun
réglage, service, quota, dépendance backend, read_file, UI ou file modifié.

## Reprendre

PC : /home/lucied/git_workspaces/ed/04-12-2026-arrival-hint-witness-prep,
branche codex/ed-arrival-hint-witness-prep-04dec. Attendre pin TTY qualifié + accord
sur injection, puis matérialiser les témoins et la composition exacte sur branche
neuve. Aucune exécution lourde à reprendre depuis cette préparation documentaire.
