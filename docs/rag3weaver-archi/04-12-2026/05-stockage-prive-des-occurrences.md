# Candidat privé de réception sur workspace, avant raccord public

**État actuel : octets directement dans le workspace de tâche, sans copie préalable
ni backend à créer.** Le composant reste cfg(test), pas une réception produit
activée. Les paragraphes initiaux ci-dessous conservent le cadrage historique,
corrigé par la consigne directe de Lucie avant la première passe.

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


## Résultat ciblé sur la tête figée

Source **`be2488a7b7d3b0981bca861f893878af557ef023`**, branche `cx-archi-attachment-private-store-04dec-r1`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-attachment-private-store`.
**7/0/0,2.41s**, aucun ignoré, **validation-at70ziogVERT/nettoyé/restes[]**.
Pas de nouveau rouge inexpliqué à l'issue de cet exercice ciblé, pas de test élargi.

- Vraie tâche/hôte et workspace capturé : fichier opaque écrit par le composant,
  référence avec chemin relatif ; drop/reconstruction du Store et close/open du
  vrai backend avec session réelle ; mêmes octets/hash. Ensuite note UTF8 reçue
  par la même primitive et lue par read_file déclaré/gardé après réouverture.
  Le journal `[workspace-received]` conserve références, chemins et réponse outil.
  Le composant ne transcode pas l'opaque pour prétendre à une lecture texte binaire.
- Deux mêmes noms ET mêmes octets : handles/path distincts, aucun écrasement ; chaque
  version relue identique. Ce ne sont plus les identités de contenu d'OutputKeep.
- Scope : autre tâche refusée même si elle connaît emplacement et handle, avant
  lecture des octets. L'origine de l'autorité reste le contexte TeammateFiles et
  workspace injecté par l'hôte, pas un champ client.
- Interruption injectée AVANT publication : Err, candidat non résoluble puis encore
  non résoluble après reconstruction. Pas un vrai crash processus/panne physique,
  ni une preuve de reprise de mailbox+workspace sous panne. Les objets de test sont
  jetables ; seules leurs créations réservées sont retirées, aucune purge utilisateur.
- Contenu changé : refus du hash/taille d'origine. Bornes FIXTURE128/8octets et noms
  horsracine/traversal refusés ; racine pieces symlink refusée sans écrire à sa cible.

Les octets n'existent qu'une fois : voisin .content.pending DANS l'occurrence de
workspace, renommé vers pieces/id/file-nom. Métadonnées de référence seules dans le
contrôle de tâche attachment-records-private, pas un magasin de contenu invisible.
Le chemin retourné est directement utilisable par l'outillage workspace autorisé ;
aucun appel de copie préalable, aucune création de backend. Une modification légitime
ultérieure du fichier rend la version d'origine non résoluble ; elle n'est pas
renvoyée sous son ancien hash. L'index de référence n'est pas une nouvelle politique
d'outil ni un droit de lecture/écriture supplémentaire.

## Portée et prochaine couture

Pas de raccord HTTP/Composer/public tool ni activation attachments : rouge291 et les
premières preuves PNG/XLSX/matrice restent intacts. Le candidat est isolé cfg(test)
pour sa qualification privée, et sa mise à disposition produit reste un travail
séparé ; ne pas annoncer un handle reçu dans un vrai tour agent à partir de ces tests.
Réception de route, demandes mixtes et publication commune du reçu devront réemployer
ce chemin workspace (ou ses invariants), pas réintroduire le détour caché. Copie vers
backend et import après redémarrage sont OPTIONNELS/hors critère de réception, pas
ses prérequis. Aucune durée/purge/quota, migration ou destination publique imposée.

Preuves PC : `/home/lucied/.cache/rag3weaver-build/archi-attachment-private-store-proofs-v1`,
28fichiers/149918octets avant manifeste et reçu de rehash, manifesteSHA256
`cf576a36e70a1fe4820c3288e8527b913b9754b641857a324a76e6b06b894547`, tous réhashs concordants. Journaux rouges, correction de harnais,
contrôle isolé et vert final/scripts/recevabilités conservés. Documentation de preuve
sur branche `cx-archi-attachment-private-store-proofs-04dec-r1`, WT PC suffixe `-proofs`.
Arbres et têtes distants vérifiés après push ; pas de F9/lib complète/NAV/fusion/dépôt
revendiqués, ni modèle, scout, paiement ou déploiement. Ticket toujours ouvert.
