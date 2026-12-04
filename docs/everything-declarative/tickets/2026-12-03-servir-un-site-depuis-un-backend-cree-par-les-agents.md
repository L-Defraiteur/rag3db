# Servir un site depuis un backend rag3weaver créé par les agents

- **État** : ouvert — jalon après le premier essai concession avec DeepSeek
- **Famille** : produit
- **Gravité** : planification de la démo et qualification du parcours visiteur
- **Atteignable en service** : non établi de bout en bout pour le site concession
- **Touche rag3weaver** : oui, gabarits de backends, exposition HTTP et politiques d’accès
- **Pour** : Everything Declarative pour le contrat d’exposition, Banc pour la preuve navigateur
- **Signalé par** : Lucie, discussion du 3 décembre sur le site concession, le CRUD et les droits
- **Ouvert le** : 3 décembre 2026

## Demande de Lucie

Depuis le but et les pièces de stock, les agents doivent construire un site de concession et son backend rag3weaver à la volée. Un visiteur décrit la voiture recherchée, filtre les résultats par prix et ouvre une fiche. Les réponses viennent du stock chargé dans ce backend. [Vision des applications déclaratives](../../orchestration/visions/2026-11-11-applications-declaratives-et-contrats-d-effets.md)

## Point de départ et questions à trancher

Le gabarit `donnees` sert à déclarer des entités et à ingérer et sélectionner les enregistrements. Le témoin HTTP `a_visitor_without_a_token_searches_the_declared_texts_and_reaches_nothing_else` exerce une route de recherche du gabarit `site-docs`. Il reste à établir comment les agents découvrent les capacités disponibles et relient les opérations du nouveau backend aux routes du site. La trace du premier essai DeepSeek aidera à situer la difficulté.

Deux pistes à évaluer avec les déclarations existantes :

- Un helper CRUD pourrait produire des opérations inspectables à partir d’une entité. L’agent choisirait lesquelles créer et lesquelles exposer au site. La recherche par description et le filtre de prix ont leurs propres critères métier.
- Une politique d’accès pourrait associer une route, une opération et son public. L’hôte vérifierait l’identité, le droit et le périmètre des données à chaque appel. Exemple à éprouver si un espace vendeur est ajouté : le visiteur lit le stock publié, le vendeur modifie une annonce de sa concession et une tentative sur une autre concession est refusée.

## Choix du serveur pour la démo

Utiliser directement les routes de rag3weaver lorsqu’elles couvrent les appels du site et les droits du visiteur. Si une capacité manque, l’équipe peut composer le backend avec un serveur applicatif, par exemple NestJS. Consigner ce que ce serveur ajoute concrètement, comme la gestion de session ou l’adaptation d’une route HTTP. Le stock, la recherche et la lecture des fiches restent servis par le backend rag3weaver créé pendant la mission. Dans les deux cas, la preuve visiteur ci-dessous s’applique et la trace permet de suivre la requête jusqu’à ce backend.

Une troisième composition est possible en principe : le serveur web Rust porte les routes du site et utilise la crate `rag3weaver` comme bibliothèque dans son propre processus. La crate contient une cible bibliothèque. Pour qualifier cette option, vérifier depuis une application Rust consommatrice que son API permet de créer le backend à la volée, d’exécuter la recherche et de lire une fiche. La trace des appels Rust doit alors relier la requête HTTP du visiteur à cette instance du backend.

## Critère de fin du jalon visiteur

Sur hôte jetable, partir des pièces seules. Conserver l’identité du backend créé et la liaison de ses opérations aux routes. Dans un navigateur visiteur neuf, filmer une recherche en langage naturel, un filtre par prix et l’ouverture d’une fiche. Vérifier les références et les prix contre l’attendu conservé côté juge. Modifier ensuite un prix dans le stock de test et constater le prix mis à jour sur la fiche après rechargement. Conserver la trace des requêtes vers ce backend et vérifier que le navigateur visiteur ne reçoit aucun jeton d’administration.

Ce ticket suit la preuve de bout en bout. Le choix des helpers reste ouvert. Le parcours de démonstration tourne sur l’hôte jetable dans le cadre des autorisations de déploiement en vigueur.

## Suite documentaire livrée du 4 décembre

Après le reçu Banc `138e4beda8` (`backend_templates(query=routes)` vide), ED reprend
la lacune de documentation dans les gabarits réellement livrés. Diagnostic de la
frontière visiteur : `3262d2d1b5e26adee02debc9604d6bde69ee2ac2`, branche documentaire
séparée, sans intégration implicite. Aucun gabarit livré ne montrait routes → outil → vue.
Le présent lot ajoute un exemple générique de lecture locale au carnet et un témoin
qui découvre puis lit ses fichiers via le mécanisme existant `backend_templates`.
Témoin publié et joué rouge avant ajout du contenu ; résultats à consigner après passe.
Aucun moteur, droit, contrat de publication publique ou service changé. Banc conserve
sa sonde visiteur. Pas de paiement ni de dépôt en file autorisé par cette suite.

### Résultat de la documentation livrée

Source `bad60a46b51702d2a7059923531d9781d048205b`, branche
`codex/ed-template-local-route-04dec` : README carnet + fragment routes + vue HTML,
opt-in, aucune route activée dans le manifeste livré. Témoin `78e3cedda8` rouge0/1/0
avant contenu, puis découverte3/0/0 sur source exacte ; le refus de recette à filtre
inexistant est conservé séparément, pas un vert global réassigné.
[Rapport et reçus](../04-12-2026/04-exemple-livre-de-route-lecture-vue.md).
Banc peut découvrir `routes`, lire le README du candidat puis les deux chemins
qu'il fournit avec `backend_templates`. Son profil agent et le navigateur restent
à qualifier par lui ; cette preuve CPU n'ouvre ni base ni serveur et n'établit
aucune publication publique. Ticket ouvert, pas de dépôt en file.
