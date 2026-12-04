# Candidat privé de stockage d'occurrences, avant raccord public

Même ticket de réception, rouge HTTP291e27cd64 intact. Cette brique est isolée
cfg(test), avec opérations filesystem réelles sous le dossier de tâche existant ;
aucune fonction produit/publique/route/outil activée. Ce n'est pas annoncé comme
capacité utilisable par un agent. Elle permet de qualifier le contrat interne avant
consommateur runtime, sans allow dead_code ni faux usage. ED garde conseil/catalogue,
aucun copieur parallèle. Limite FIXTURE explicite128octets (8pour son négatif), pas
un quota utilisateur ; aucune durée/purge ni destination publique définie.

## Pratiques relues

TeammateFiles.write_plans, registre des tâches et recopier_par_un_voisin écrivent
un voisin puis renomment. Cette dernière primitive nettoie le voisin sur erreur,
mais copie/remplace un fichier cible ; elle est privée à taches.rs et n'assure pas
publication atomique octets+métadonnées d'une occurrence. append_with sérialise la
mailbox, pas une transaction plusieurs fichiers. OutputKeep réutilise identité de
contenu et expiration de sorties texte : ne convient pas tel quel aux occurrences
binaires. Réemployer le MÊME comportement de publication par renommage et stockage
sous tâche, pas cette identité ni la politique TTL. Aucun nouveau journal proposé.

## Témoins avant correction

Première construction minimale réelle : fichiers octets/record sous tâche, écriture
record par voisin+rename, identité de contenu. Témoins publiés avant exécution pour
exposer les garanties manquantes : octets opaques après close/reopen backend réel,
deux occurrences identiques distinctes, autre tâche même emplacement, interruption
avant publication, corruption, bornes/traversal, racine symlink. Pas une couture
retournant toujours Err. Le candidat ne publie aucun reçu mailbox et ne démontre
pas une transaction mailbox+stockage ; cette intégration reste hors de ce jalon.

Correction attendue si rouges attestés : identité d'occurrence générée sans écraser,
scope/version vérifiés à résolution, préparation privée puis publication complète,
refus fail-closed sur interruption. Les candidats internes observés par l'injection
ne sont jamais des références retournées à un client. L'injection simule une erreur
à la frontière de publication, pas une panne d'alimentation réelle. Copie/import
restent distincts et non joués. Premier nouveau rouge INEXPLIQUÉ arrête la suite.

WT PC archi/04-12-2026-attachment-private-store, branche
cx-archi-attachment-private-store-04dec-r1, base dfd782faa2. Pas de provider/modèle,
route publique, activation attachments, changement de droit, migration ou déploiement.

## Correction de cadrage directe Lucie, avant la première passe

b0e2607cd4 conserve la préparation historique NON JOUÉE. Elle ne sert pas de design
cible : destination ordinaire désormais le WORKSPACE de la tâche, sans copie depuis
un stockage caché ni backend à créer. Le candidat reçoit la racine workspace capturée
par l'hôte et rend handle+chemin relatif pieces/occurrence/file-nom, même fichier
que voient les outils de workspace autorisés. Staging éventuel DANS ce workspace,
détail interne de réception, pas une deuxième copie demandée à l'agent. Le témoin
natif utilise la vraie tâche et son workspace ; ferme/réouvre son backend, vérifie
les octets opaques et lit un second témoin UTF8 par le vrai read_file gardé/déclaré.
Cette lecture ne prétend pas faire passer des octets nonUTF8 par un lecteur texte.
Les sept autres invariants utilisent ce même emplacement logique de workspace.
Aucun contenu déplacé dans un backend, aucune politique de purge/quota imposée.
Le transport HTTP reste manquant et rouge291 reste conservé. Pas d'activation publique.

Premier rouge workspace a58b9df94c :1/6/0,1.80s,
validation-re4xpou5ROUGE/nettoyé/restes[]. Défauts attendus de la construction minimale
sur vraie persistance : égalité de contenu confond deux occurrences ; scope non
vérifié ; interruption avant retour laisse un objet lisible ; corruption renvoyée ;
racine symlink suivie. Sixième échec = harnais de fermeture : close renvoie
result.closed, et le backend de tâche doit être effectivement ouvert avant close.
Correction de ce seul harnais publiée avant reprise ciblée de son cas, sans modifier
le stockage. Ce cas ne qualifie pas encore réouverture/lecture.

8e631a5d7a : reprise de fermeture0/1/0,1.70s, validation-t06ko1tpROUGE/nettoyé.
Précision causale : le reçu disait surtout unknownSession ; le premier ajustement
result.closed n'avait pas créé de session. Harnais corrigé par open_session réel
puis close(Some(session)), sans exemption des contrôles ni modification du stockage.
Ancien refus conservé ; pas un échec de durabilité attribué au produit.

8839790469 : contrôle de réouverture corrigé1/0/0,4.67s,
validation-2y1vl3ndVERT/nettoyé/restes[]. Octets opaques conservés dans le workspace,
puis fichier UTF8 lu par read_file réellement offert et gardé, sans modèle. Ce vert
de contrôle n'efface aucun des cinq défauts de stockage attestés avant correction.

Correction privée : occurrence aléatoire réservée par création de dossier exclusive,
path relatif pieces/id/file-nom dans le workspace. Octets écrits UNE FOIS dans un
voisin de ce fichier puis renommés sur leur nom final ; pas de copie depuis un
stockage invisible. Index de référence seul dans l'état interne de tâche, scope et
hash/version vérifiés avant renvoi de bytes. L'index n'est pas une deuxième copie.
Avant publication finale, une interruption rend la résolution impossible et retire
seulement les chemins nouvellement possédés. Pas de sweep/purge, ni écrasement de
fichier utilisateur. open/read refusent les symlinks contrôlés et bornent les lectures.
Pas de garantie de panne d'alimentation/process-kill démontrée ni de transaction
mailbox+workspace revendiquée ; référence privée et intégration HTTP restent distinctes.
Le composant reste cfg(test), pas une route ou capacité modèle activée.
