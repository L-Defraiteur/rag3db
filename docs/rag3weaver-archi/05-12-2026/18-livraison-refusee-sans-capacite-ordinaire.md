# Livraison après découverte : premier refus d’autorité — 5 décembre

## Verdict

Source 9889c35f2e11fb0b4e32b5cd46bab80c2a327235, branche codex/archi-project-delivery-05dec ; base507ec71063/f566 (découverte scoped qualifiée). Une seule passe native0/1/0,7.14s, validation-5t9y5ag_ ROUGE/code101/restes=[]/nettoye=true, sous poste CPU/32G/j8/confineur. Arrêt au premier refus, aucune correction de runtime/catalogue ni répétition. Client TTY94cb figé, binaire299a…f72d réemployé sans nouveau PTY.

Trois sessions ordinaires sortent0 ; A et B explicitement associées au projet Borealis, contrôle Aurora. La découverte A→B/B→A et exclusion du contrôle dans les retours sont de nouveau franchies par les appels réellement offerts. A extrait la première référence de peer du vrai reçu list_project_peers ; aucun nom ni adresse de B donné à sa demande. Sa tentative émise contient to="agent:ordinary-b-3c2911" et le texte synthétique de demande de confirmation.

Le contrôle hors modèle résout cette référence EFFECTIVEMENT émise (arguments du vrai ToolCall capturés), par égalité exacte à agent_key dans les tâches enregistrées : une seule tâche ordinary-b, projet Borealis, parentf97958382ee5. Ce n’est pas une attribution ou une livraison par le juge ; aucun append n’est fait pour envoyer le message. L’unicité vaut cette fixture, pas toute configuration où un agent pourrait porter plusieurs tâches.

Résultat réel de l’appel : {"error":"send_to_session: this task is not paired (teammate.pair)","ok":false}. send_to_session n’est PAS offert au catalogue ordinaire. Le double tente ce nom existant uniquement pour observer la garde réelle, sans ajouter sa définition ni activer la politique. Le dispatch Step refuse avant tout transport ou interprétation d’adresse. Ce n’est donc ni une adresse validée par Pair ni un échec réseau. Le refus ne vient pas d’un nom inexistant de pair après résolution : la garde de politique est antérieure.

## Trois observations séparées

1. Entrée en boîte B : absente pour ce message, b_entered=false.
2. Consommation par un tour B : non atteinte, b_consumed=false ; aucun message de demande livré.
3. Retour à A : NON ATTEINT ; pas d’acquittement inventé, ni réponse au nom de B.

Le contrôle Aurora reste absent des retours de découverte et aucune entrée de ce message n’est observée dans sa boîte. Comme la livraison est refusée avant transport, ce n’est PAS une qualification de l’isolation d’un envoi nominal réussi. Dix générations Callback locales, zéro modèle payé ; les trois clients et la garde de nettoyage se terminent normalement malgré le verdict fonctionnel rouge.

## Primitives disponibles et petite liaison manquante

Identité : agent_key persisté est bien la référence d’agent rendue par la découverte. Registre : Tache relie cette clé aux parent/nom/backend des tâches ; cette relation peut être ambiguë si plusieurs occurrences portent la même clé, il ne faut jamais prendre la première arbitrairement.

Livraison hôte existante : post_to_teammate(parent,task,from,kind,text,extra) écrit dans la boîte de la tâche et reprend son cycle existant. agent_message/les champs by, reply_to et l’adresse teammate de tâche portent déjà provenance et corrélation. Cette présence d’une fonction hôte ne constitue pas un outil d’envoi autorisé et offert au modèle appelant.

Transport Pair existant : send_to_session de Step n’est déclaré que si step.pair est présent ; sa garde refuse explicitement le cas courant. pair_de_la_tache n’ouvre une entrée que si teammate.pair est déclaré. Son to désigne nom/adresse du registre de sessions, pas automatiquement agent_key. On ne doit pas inscrire d’office ces sessions ordinaires dans Pair ni réinterpréter un ID d’agent comme adresse uds.

Premier lien manquant : une capacité d’envoi EXPLICITEMENT offerte et autorisée depuis la tâche appelante, qui résout sa référence découverte vers l’unique occurrence de tâche/boîte autorisée et réemploie le protocole de boîte existant avec provenance d’agent. La visibilité du projet ne fournit pas cette autorisation. La petite liaison doit conserver origine vérifiée, refus de destination ambiguë/inconnue, portée/droits du destinataire et provenance d’expéditeur ; l’écriture et le réveil ne doivent pas être dupliqués dans un nouveau bus. Aucun nouveau droit général, protocole parallèle ou politique implicite « même projet donc écriture » proposé comme acquis.

Propriétaire = intégration hôte/capacités, Archi avec C7 pour la capacité explicitement autorisée ; ED à recouper SI catalogue est modifié. Pas de modification de catalogue dans cette passe, donc aucun nouveau raccord parallèle chez ED. TTY reste propriétaire de son client, qui n’est pas en cause dans ce premier refus. Le prochain essai ne peut pas commencer par un appel privilégié du juge à post_to_teammate : cela contournerait précisément le maillon manquant.

## Reprendre / preuves PC

WT /home/lucied/git_workspaces/archi/05-12-2026-project-delivery ; branche codex/archi-project-delivery-05dec ; source9889c35f2e. Première préparation d1f5 puis correction de l’oracle AVANT toute passe9889 : résolution à partir du to réellement émis, pas de la clé attendue de B fournie par le juge. Aucun produit modifié.

Preuves /home/lucied/.cache/rag3weaver-build/archi-project-delivery-20261205/{run.sh,run.log,evidence.json,manifest.json}. evidence.delivery conserve actual_send_calls, actual_target_reference, target_resolution_read_only, send_offered=false, send_results, boîtes B/contrôle, entrée/consommation séparées et retour non atteint. Manifeste SHA256 396b65ebe8d06df24314bf485a44b9a9fcdb9e73565ff36c9786cb4bbfee30d6. Les preuves de présence et d’association restent indépendantes et intactes. Aucun job/verrou actif ; aucune session Sairen, donnée professionnelle, fournisseur, modification de droit, route, service, file, intégration ou déploiement.
