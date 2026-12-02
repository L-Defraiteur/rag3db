# Lire et valider les maquettes exportées

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : les maquettes partagées ne sont pas lisibles sans leur moteur de rendu.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : oui, le lecteur de la Ruche et les outils déclarés des agents.
- **Pour** : orchestration
- **Signalé par** : Lucie

Les trois maquettes comportent un canvas v3 et des pages DC interactives. Les agents ont besoin d'une commande pour contrôler leur structure et produire un aperçu utilisable hors ligne.

## Preuves sur la branche cx-design-reader-v1

Les témoins du lecteur ont rougi avant l’ajout de la commande, puis le témoin JSX a rougi avant l’ajout de la compilation. Les cinq passent sur le lecteur livré. Chromium a affiché les 18 planches (10 Ruche, 6 nect4r, 2 t0w3r) dans la vue Design du bundle. Les trois téléchargements avaient les mêmes octets que les fichiers importés. Une sélection de staging change la décision affichée dans la console t0w3r. Hors ligne, un clic sur une planche JSX de vote passe le compteur de 0 à 1.

Le projet de backend de design déclare deux outils, `save_design_draft` et `create_design`. Le témoin appelle le serveur MCP dans un projet temporaire, récupère le reçu et relit le HTML publié. Le dossier produit contient aussi le canvas et les pages sources. Le ticket reste ouvert pour suivre l’intégration par le pousseur.
