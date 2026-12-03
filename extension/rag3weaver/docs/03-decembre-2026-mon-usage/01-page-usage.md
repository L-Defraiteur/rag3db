# Mon usage : lecture Customer par l'hôte

## Contrat et interface

`/ide/usage` est une vraie page du bundle de l'IDE, accessible par l'onglet
My usage / Mon usage. Elle lit `/ide/nect4r/me` et `/ide/nect4r/me/usage`,
jamais une route nect4r depuis le navigateur. Les montants sont ceux que paie
le client : crédits restants, dépense du mois du résumé, détail par jour ou
par tâche et totaux de la période choisie. Aucune somme entre les totaux et
les lignes, aucun coût fournisseur, catalogue, clé d'équipe ou trace exposé.

La clé Customer est obtenue par CustomerKeySource chez l'hôte. Le fichier
configuré reste hors du dépôt, réservé au propriétaire (0600) ; aucune clé
dans la page, ses paramètres ou son stockage. Le relais authentifié existant
ne change pas de périmètre : deux routes, paramètres month et group_by seuls.

Le résumé fournit son propre mois ; changer le mois du détail ne relabellise
pas cette dépense courante. Une réponse d'un autre mois ou groupe est refusée.
Un changement de chemin/actualisation invalide l'ancien instantané. Le flux de
lecture est borné et annulé à la fermeture ; aucune interrogation périodique
nouvelle. Le bouton Actualiser relit explicitement les données.

Les champs nécessaires et les devises sont contrôlés, sans conversion de
chaînes en nombres ni défaut de devise. Un zéro explicitement observé est
accepté ; champ absent, entier inexact ou réponse invalide ne deviennent jamais
zéro. Les champs non affichables du contrat ne sont pas projetés dans la vue.
Les réservations, économies de cache ou refus de plafond absents sont dits
indisponibles. L'essai et la recharge automatique viennent du résumé réel.

Si next_cursor est non nul, la vue avertit qu'elle n'a que la première page,
sans inventer de total depuis les lignes. La continuation demande une extension
séparée du contrat du relais ; le lot initial ne transmet pas de curseur.

## Liens de l'hôte

`GET /ide/nect4r/links` répond
`{ok:true,result:{topup:string|null,upgrade:string|null}}`.
Ce réglage est distinct du relais : il ne lit aucune clé ni ne fait d'appel
amont. RAG3WEAVER_TOPUP_URL et RAG3WEAVER_NECT4R_INFO_URL sont optionnelles ;
seuls HTTPS et HTTP vers localhost sont acceptés, sans identifiant/mot de passe
dans l'URL. Une valeur relative, non sûre ou vide est rendue absente.

Sans cible : Recharger · Bientôt, bouton inactif ; proposition nect4r en texte
sans lien. Avec cible valide : liens explicites, sans ajout de paramètre
Customer, noopener/noreferrer. Aucun domaine ou paiement inventé. Un échec de
lecture des liens est dit indisponible, distinct d'une configuration absente.
Les textes usage.* suivent les catalogues en/fr et changent avec les drapeaux.

## Preuves

Source comportementale83bafebc2b3be3c8544a3a665b33d1bc010352b9.
Témoins publiés puis rouges sur840b51cda9 : trois vrais navigateurs échouent à
trouver la page, et le témoin positif des URLs configurées échoue ; les deux
contrôles absent/non sûr passent. Le premier lancement compilé avant ce rouge
avait été refusé sur le squelette configuré inutilisé (-D warnings), sans test
joué : il reste un refus de harnais, pas le rouge comportemental.

Après code et bundle : trois témoins navigateur et trois tests de liens verts,
aucun ignoré, sur la source finale. Le vrai hôte IDE parle à un faux nect4r
sur127.0.0.1, avec clé exclusivement synthétique. Le faux serveur vérifie le
Bearer et garde les appels ; le DOM ne contient pas la clé. Parcours par jour,
tâche et mois choisi, français, essai, liens présents/absents, détail partiel,
indisponibilité amont, refus403 et données incomplètes sont jugés dans Chromium.

Le contrôle du bundle rejoue aussi lib/usage.test.mjs : zéros observés valides,
devises indépendantes explicites, champs absents/inexacts refusés, mauvais mois
ou groupe refusé, pagination non confondue avec complétude, champs fournisseur
non projetés, et requête de page sans Authorization Customer. Le bundle servi
est comparé octet pour octet au code. Pas de fournisseur payant, donnée réelle,
clé réelle, déploiement ou décision commerciale dans ces preuves.

Bruts locaux luciepc : ~/.cache/rag3weaver-build/nect4r-main-usage/ ; empreintes
et suite de qualification au manifeste de la session. Ces témoins qualifient
l'interface et le relais, pas un backend de facturation vivant ou persistant.
