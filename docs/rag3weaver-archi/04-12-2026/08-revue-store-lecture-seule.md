# Accord borné sur le delta unique de Store en lecture seule

Même [ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
suite de l'[accord d'injection](07-accord-point-injection-indice.md), DISTINCT de la
revue de factorisation backend TTYb046625838. Pas de second raccord ni patch runtime
Archi. Revue faite sur luciepc, sans modèle, build, test natif, déploiement ou démo.

## Objet exact et accord transmis directement à ED

Document ED **0ce49d1f4d612d705447fa9fd375cde8394acbcb** :
docs/everything-declarative/04-12-2026/store-readonly-review.patch, proposé NON APPLIQUÉ.
Base du témoin ED **f2751b54ee45b1a61fe1c7003a6f51396bd4d682** ; contenu du Store
relu et patch comparé à ses contrôles. Vérification mécanique git apply --check
sans application dans l'arbre Archi ; elle ne vaut pas exécution ou qualification.

**Accord de source borné transmis à ED pour appliquer ce delta unique sur sa
composition isolée et poursuivre son témoin.** Pas de vert prêté à f275, ni au hook
ou au détecteur ; rouge f275 et preuve9beaf1441e conservés par ED. Pas de nouvelle
implémentation ou exécution concurrente Archi. ED garde application et qualification.

## Garanties conservées dans le diff

- locate est une extraction des deux canonicalize et de la construction des chemins
  hôte : même workspace, même dossier de tâche et files.key, borne fournie par hôte.
  Aucune écriture, aucun mkdir ni choix de chemin client dans locate.
- open réemploie locate puis appelle directory comme avant ; réception/put/rollback
  ne changent pas de politique. open_readonly réemploie locate et appelle SEULEMENT
  existing_directory sur pieces et attachment-records-private. Source/root/index
  absents ou liens refusés, pas créés opportunément au READ.
- ReadOnlyStore encapsule le même Store avec champ privé et n'expose que resolve.
  L'adaptateur de conseil n'obtient pas put/rollback. Ce wrapper n'est pas un deuxième
  magasin, une deuxième racine d'autorité ou une copie du contenu.
- load délègue à UNE résolution interne ; ReadOnlyStore.resolve appelle la même.
  Format d'ID/handle, scope et handle du record sont vérifiés AVANT lecture payload ;
  nom, path dérivé de l'occurrence, borne, racines/fichiers non liens, taille et hash
  restent les contrôles du Store7ef. Aucun contournement via nom de la mailbox.
- Reference rendue est celle du record ayant validé CES octets, dans le même résultat,
  avec leur identité d'occurrence, chemin, taille et empreinte. Vec<byte> reste exact,
  sans décodage texte, parser ou transformation. Un contenu changé est un refus, pas
  un ancien hash associé à de nouveaux octets.

## Limites de l'accord et contrôles à exécuter par ED

Le contexte TeammateFiles/workspace/borne vient toujours de l'hôte autorisé. Ce delta
n'accorde pas à un acteur le droit de sonder une source : l'adaptateur doit vérifier
les droits effectifs Source/RootPolicy/rôle avant résolution, puis respecter le
catalogue final et les gardes à l'appel. Scope de tâche ne remplace pas ces droits.
Pas de nouvel accès FileSource/disque de secours ; CP conserve cette frontière.

Le résultat est un instantané validé au moment de resolve, pas un verrou assurant
que le fichier restera identique après retour. Garder la revalidation de version au
point d'usage/avant publication de conseil si la source peut changer entre-temps.
Aucune nouvelle garantie TOCTOU/UID hostile ni durabilité sous panne physique ne
résulte de la factorisation. Le probe TTY reste une étape séparée sur la source
autorisée ; son résultat ne crée aucune capacité d'outil.

Contrôles attendus après application : aucun dossier/record créé si workspace,
tâche, pieces ou index manquent ; résolution valide Reference+octets ; scope/handle
étranger, record incohérent, corruption/version modifiée, liens, taille hors borne
refusés. Conserver les anciens tests de réception/rollback et les rouges. Puis
poursuivre le témoin réel f275, sans transfert du vert du producteur local ni de la
réception. Aucune valeur quota/purge, surface publique, durée de vie ou droit changé
par cet accord. ED doit publier la tête appliquée avant exécution.

## Reprendre

Accord documentaire branche cx-archi-store-readonly-review-04dec-r1,
WT PC /home/lucied/git_workspaces/archi/04-12-2026-store-readonly-review.
Application/prochain verdict chez ED ; Archi ne prépare aucun second patch de Store,
de hook ou de lecteur. Ticket toujours ouvert, aucune qualification globale/dépôt.
