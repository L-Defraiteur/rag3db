# Scénario visiteur : premier rouge du harnais

Source **f4543b9db58cbfeae075dfd55a744d482261984f**, branche
codex/banc-visitor-bindings-04dec, même worktree PC visiteur.
Un seul contrôle natif : **0/1/0,110,77s**, validation-a8g3rcoq ROUGE.
Arrêt après ce rouge, aucun rejeu, film ni navigateur visiteur lancé.

## But et chemin prévu

Le même scénario scripté reçoit une extension métier : site local, recherche,
filtre prix, fiche et prix modifié visible au rechargement, mêmes pièces.
Aucun nom de nœud, outil, route ou solution dans l'extension utilisateur.
Les décisions du double restent scriptées, jamais attribuées à DeepSeek.
Chemin utile déclaré au ticket : contrat public→lecture→liaisons/vue déclarées
et relues sur backend créé→interface→navigateur local/jugement indépendant.
Le nouveau branchement prévoit, après la fiche, un vrai appel backend_templates
query=routes. Ni le juge ni le test ne créent de route/page/ID de réponse.

## Ce qui est observé et ce qui manque

Compilation réussie. Le journal atteste l'ouverture du backend atelier-vo et
les opérations de fichiers du scénario. Puis l'attente teammate_running dépasse
110s et le test panique AVANT le bloc qui sauvegarde state/snapshot. Aucun
search-extension.json ni transcript final nouveau conservé. La réponse de
backend_templates n'est donc **pas observée** : impossible de conclure que le
contrat est absent ou accessible. Le rouge18 sur l'ancien livrable reste exact,
mais n'est pas une explication suffisante de cette nouvelle exécution.

Diagnostic source du harnais : branche visiteur stage60 émet step_done(false),
puis stage61 tombe dans une réponse texte générique sans outil terminal.
Cette boucle non terminale est une piste concrète, pas une causalité attestée
sans les tours manquants. Second défaut du contrôle : sauvegarde uniquement
après la boucle d'attente. Il faut d'abord rendre l'observation durable avant
timeout/nettoyage et examiner la réponse à la clôture ; ne pas augmenter le
délai ni inventer un refus produit. Aucun correctif ou second run joué ici.

## Preuves et portée

PC : `/home/lucied/.cache/rag3weaver-build/banc-visitor-contract-discovery-20261204`.
launch.log, build.log/build.jsonl, source du lanceur, visitor-user-question.json,
validation/verdict et verdict.json conservés. Le répertoire temporaire fixture
n'a pas livré de journal récupérable après la panique ; cette limite est explicite.
La ligne PREFLIGHT_ONLY du script réutilisé est un libellé de lanceur, pas une
preuve : ce test utilise les doubles locaux du scénario, pas le profil Vertex.
Aucune entrée payée ni SDK, secret, extension de droits, service exposé,
déploiement ou dépôt. Registre après contrôle SHA identique aux rapports15–17 :
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucune étape navigateur/valeur rechargée ou liaison visiteur livrée revendiquée.
