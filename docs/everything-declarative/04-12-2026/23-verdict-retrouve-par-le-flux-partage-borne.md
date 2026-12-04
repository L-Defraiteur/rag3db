# Verdict retrouvé après rechargement — flux partagé borné

## Résultat exact

Source **27242e440cd72c39c0894fcc195a126ab4966e9b**, branche `codex/ed-index-terminal-replay-04dec`, worktree PC `/home/lucied/git_workspaces/ed/04-12-2026-index-terminal-replay` ; branche neuve sur69628845f3. Ancien rouge ED22 conservé dans son répertoire et sa branche, pas réécrit.

**Même témoin navigateur ED22, inchangé : 1/0/0, 9,96 s, rc0.** Racine/label/branche exacts de la même carte, fin corrélée, rechargement et verdict retrouvé passent. Portée finale **validation-ptuq0y1o VERT0/restes[]/nettoyé**. Le résultat qualifie ce parcours local de rechargement, pas un lot complet ni tous les états du transport.

Aucun F9, file, modèle réel, paiement, service partagé, donnée Sairen ou déploiement. Poste/confineur32G/j8, modèle scripté, embarquement synthétique loopback et Chrome privé inchangés. SDK2589 quatre pins conformes avant/après. Audit protected-audit.json : **746 entrées Rust src mode/type/OID identiques à7bf427369a**, témoin inclus ; aucun changement d'API hôte, backend, suiveur ou origine persistée. Bundle reconstruit depuis les sources frontend réunies, npm offline.

## Mécanisme ajouté, sans stockage durable

`IndexTerminalReplay` est partagé par le SharedWorker, et réemployé pour le repli sans worker. Les cartes ne créent pas de connexion propre : elles demandent l'instantané du contrôleur au port existant. Ce contrôleur conserve au plus2048 terminaux observés en mémoire, par paire backend/execution_id. Les événements directs continuent sur le même abonnement et alimentent cette observation ; un terminal d'une autre exécution n'est jamais choisi comme « dernier verdict du dépôt ».

À la première demande, le contrôleur lance une seule relecture HTTP existante `/ide/flux?sujets=repos&depuis=0`. C'est une connexion transitoire, sans reconnexion automatique de cette lecture, bornée à35s. Elle ne relit pas les tokens/chat et ne déclenche pas d'outil. Les doublons replay/direct de la même paire sont fusionnés. Le code ferme cette relecture quand les battements confirment l'inscription des deux flux, ou sur erreur/borne. Il n'y a pas de polling ni flux permanent par carte. Les observations du worker sont éphémères, non un lookup durable : aucune écriture dans sessionStorage/localStorage ou dans le backend.

La progression et la fin restent indexées par manifeste/execution_id. Un événement de progression tardif ne remplace pas un terminal déjà connu pour cette exécution. Le même formateur rend le terminal direct et retrouvé. L'interface distingue attente live/lecture historique en cours, verdict retrouvé et verdict historique inconnu. Lacune, nouvelle epoch et lecture indisponible sont des états explicites ; aucun fini n'est déduit du Rag global. Une fin effectivement connue et correspondante peut être montrée même si d'autres événements manquent.

## Observé dans cette passe

La carte est celle du backend b5ab04652bfc et de l'exécution :

```text
index-910d9aaf628f9bab442c7f6386176f495182c072d336679dd6f4489e98e4eaff
```

Pendant l'index : label complet `index code-rag3db-essai`, branche complète `branche observée : essai`, racine `/tmp/.tmpWhsv1h/rag3db-essai`, progression vecteurs0/400. Après libération du double : même carte en état fini, « terminé : 200 fichiers, 200 symboles ».

Après véritable rechargement : même backend/execution_id, même label/racine/branche et état fini. L'en-tête dit **verdict retrouvé**, le corps **index prêt · verdict retrouvé : terminé : 200 fichiers, 200 symboles**. Le juge de relecture inchangé puis le juge final de racine passent. Aucun commit « réellement indexé » n'est revendiqué : le texte garde la qualification Git observé au lancement.

Ce témoin montre la restitution par le mécanisme partagé, qui peut servir une observation directe gardée par le worker ou une fin issue du HTTP transitoire. Il **ne discrimine pas quel chemin a alimenté le premier cette entrée** et n'est pas une preuve de démarrage à froid sans worker existant. La preuve native HTTP Archi9e23053e/e302c430ac reste distincte ; ses cas deux exécutions et tampon dépassé ne deviennent pas des verts navigateur ED.

## Limites et réserve de revue — ticket toujours ouvert

Pas joués dans le navigateur : perte de2048 événements, nouvelle epoch/hôte, mode sans SharedWorker, deux exécutions A/B concurrentes, reconnexion du direct pendant la relecture, erreur réseau ou borne35s. Aucun contrôle de durabilité ni persistance de verdict n'est prétendu. Une absence de terminal correspondant reste inconnue, pas un succès reconstruit.

**Réserve RO du contrôleur à qualifier avant garantie générale de chevauchement :** liveBeats compte les trames host pendant la vie du contrôleur ; brancher/onerror ne réinitialisent pas ce compteur par connexion du direct. Un ancien compteur peut donc rester élevé pendant une reconnexion. La fermeture de la relecture après ses battements ne démontre alors pas à elle seule que la nouvelle connexion directe est déjà inscrite. De même, la remise d'une observation gardée à un nouveau port avant le premier host d'une connexion renouvelée mérite un contrôle d'epoch. Ces situations ne sont pas celles du rechargement stable passé ; aucun correctif ni essai supplémentaire n'a été appliqué après cette revue. Un témoin de coupure/reconnexion sera nécessaire avant de déclarer l'absence de trou dans ce cas. Ne pas déposer ce lot sur le seul vert nominal en effaçant cette réserve.

## Preuves exclusivement PC

`/home/lucied/.cache/rag3weaver-build/journaux-ed/index-terminal-replay-20261204-v1` : reçu/DOM initiaux et stages identity-before-assert, before-final-judge, final, reloaded-before-final-judge, reopened ; observed-result.json recoupe même execution_id et deux états finis. Test.log/rc0, source/pilote exact, SDK/target, npm/bundle et audit Rust sont conservés.

Film webm **937737 octets**, fiche et suffixe27242e440c, sous films/ ; aucune copie tablette/Git. Manifeste **26 fichiers / 1016527 octets**, rehash0écart, SHA256 **1302540d2e1cdd06d60ad3f5db816eab11d78d80c336e5ea83bf4e09f28d6feb**. Aucun ancien journal modifié.

Code et docs sur branche personnelle seulement. Aucun dépôt. La prochaine suite utile concerne la réserve de transport et les cas historiques inconnus, avec source figée et arrêt au premier nouveau rouge ; pas de nouvelle API ni de retour au Rag global proposé.
