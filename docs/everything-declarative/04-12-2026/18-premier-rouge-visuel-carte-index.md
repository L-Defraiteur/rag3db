# Premier rouge du témoin visuel de carte d'index

## Arrêt demandé respecté

Source exécutée **09cc46423b80363b572155283e4ba78b4f209069**, branche `codex/ed-index-card-identity-04dec`, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-card-identity`.

Un seul témoin navigateur joué : **0/1/0, 97,41 s, rc101**. Échec sur l'apparition de la carte sous attach_worktree. **Le juge de racine visible, le verdict et la réouverture n'ont pas été atteints.** Aucun rouge visuel de champ d'identité acquis ; le manque de racine du reçu reste le constat statique du rapport 17. Aucun correctif, nouvelle compilation, seconde passe ou rejeu après ce rouge.

Scope `validation-wnip77q2` : ROUGE101/restes[]/nettoyé. SDK2589 quatre pins avant/après conformes. Aucun fournisseur réel, paiement, accès Sairen, observateur réel ou déploiement. Modèle entièrement scripté, modèles nommés refusés ; embeddings synthétiques uniquement sur un port loopback éphémère. Le manifeste factice n'a pas de watches.

## Montage joué et constat brut

Le module neuf a été déclaré dans worktrees.rs sous cfg(test/code/native), sans modification du suiveur ni de la production de carte. Reçu, type UiComposant et rendu UiDuTour byte inchangés. Le dépôt factice a 200 fichiers Rust sous sa propre racine ; sa déclaration est pré-enregistrée seulement pour épingler l'embarcateur synthétique.

La barrière du double est bornée à 60 secondes. Le navigateur a envoyé attach_worktree ; POST /ide/chat est resté en vol plus de 30 secondes, déclenchant la capture de piles disponible depuis le diagnostic navigateur. Le résultat visible rapporte attach_worktree en **60591 ms** puis « C'est fait. ». La carte sous l'appel reste absente après 20 secondes de calme, réseau terminé et aucune erreur console. Le film a été assemblé sur le rouge.

Le fichier receipt-and-dom.json n'existe pas : son écriture vient après l'apparition de la carte. Ne pas inventer un reçu capturé ni attribuer l'absence de carte à un champ précis. Le DOM de panne et les requêtes/piles sont au test.log ; ils ne prouvent pas un défaut d'identité ou une faute du suiveur de Recherche/Archi.

## Diagnostic de montage, sans correction

Le témoin existant `a_progress_card_reaches_the_page_and_never_the_model` utilise déjà une barrière d'embarcateur. Il prépare explicitement le débit dans le catalogue **avant** attach, avec note_measured_embedding_rate ; son commentaire précise que la sonde de débit est synchrone avant le lancement de l'index. Le nouveau témoin a repris la barrière mais omis cette préparation.

`dataflow/index_nodes.rs` sélectionne probe_embedding_rate pour un catalogue sans débit noté. Cette sonde utilise donc le même embedder synthétique avant le retour d'attach ; notre porte retient cette première demande jusqu'à sa borne. Les 60,591 secondes de l'outil concordent avec ce montage. L'ouverture du backend elle-même était terminée en 579 ms dans le brut. Ce diagnostic ne transforme pas le rouge en vert et ne revendique pas un défaut produit du suiveur.

Correction locale proposée, NON APPLIQUÉE : reprendre la préparation de débit factice déjà établie par le témoin natif existant avant l'ouverture de l'index, puis conserver la barrière uniquement pour la phase asynchrone observée par la carte. Il faudra figer/pousser cette correction et reprendre seulement ce même témoin après autorisation de suite. Aucun seuil UI ni délai de juge à élargir pour masquer le problème.

## Preuves exclusivement PC

Racine : `/home/lucied/.cache/rag3weaver-build/journaux-ed/index-card-identity-20261204-red-v1`.

- test.log complet : refus, DOM, réseau, piles et résultat 0/1/0.
- films/ : webm **5593272 octets** et sa fiche, suffixe 09cc46423b ; aucune copie tablette/Git.
- source.sha, run.sh, SDK avant/après, target-size, reçu/autorité/verdict du superviseur.
- synchronous-probe-source.txt et existing-fixture-preparation.txt : code relu après le rouge, pas une exécution supplémentaire.
- worktrees-test-declaration.diff : seule déclaration du module test dans le fichier partagé.
- proof-manifest.json : **19 fichiers, 5945650 octets**, réhash sans écart, SHA256 **031cb2106b05a487296cf82631f6a7f01dc01b35cfd9161e92049056ed472d95**.

## Coordination et limites de suite

Même ticket orchestration, aucun doublon. À relayer à Recherche : le reçu actuel carte_si_avance ne comporte pas de racine ni d'identité distante (lecture source, pas reçu obtenu dans cette passe) ; le premier témoin s'est arrêté avant ce juge sur une erreur de montage. Aucun changement de sa résolution canonique, handles ou libellés. Archi garde le suiveur/destinataire ; aucun diff concurrent appliqué. Le contrat commun d'identité demeure à arrêter avant correction partagée du reçu/rendu. TTY reste propriétaire de sa projection.

showMenu/call_shortcut et navigation Retour/fermeture restent des conceptions distinctes, sans dépendance de plateforme pour ce témoin. Aucune action de surveillance mise en œuvre. Prochaine action utile : préparation locale du débit de fixture, sans modifier le runtime, puis premier rouge d'identité à obtenir. **Cette action n'a pas été lancée après l'arrêt.**
