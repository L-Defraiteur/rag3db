# Réduire une image trop grande dans l'hôte

- **État** : ouvert le 29 novembre 2026 par la session tty, après `teammate-request-images`.
- **Famille** : produit
- **Gravité** : fonction manquante — une capture au-delà des bornes est refusée ; il faut la réduire soi-même.
- **Atteignable en service** : oui (une capture d'un grand écran dépasse vite 5 Mo en PNG).
- **Touche rag3weaver** : oui (`daemon_host/request_images.rs`, `templates/teammate/images.json`, `Cargo.toml`).

## Ce que c'est

L'hôte borne une image jointe par la table livrée `templates/teammate/images.json` (`max_bytes`, `max_pixels`, `types`) ;
au-delà il refuse en le disant (« réduis-la avant de la joindre »). Il ne la réduit pas : la crate `image` n'est tirée que
par la feature `ocr`, absente de l'hôte de service.

## Ce qui est attendu

1. Au-delà de `max_pixels`, ou de `max_bytes`, l'hôte réduit l'image (ses côtés à proportion, puis un réencodage) jusqu'à
   tenir dans les bornes, et dit ce qu'il a fait dans la ligne de la boîte (« réduite de 3840 × 2160 à 1920 × 1080 »).
2. Les cibles de la réduction sont dans la table déclarée (un côté maximal, un format de sortie), pas en dur.
3. Une image qu'il ne sait pas réduire (un format non pris) reste refusée, dite.
4. Choisir la dépendance : la crate `image` (licence MIT/Apache, déjà au `Cargo.toml` sous `ocr`) tirée par la feature
   `daemon`, ou une feature à part ; à décider au mot de Lucie si le bâti de l'hôte grossit trop.

## Le témoin

Une image de 4000 × 3000 jointe à une demande : elle arrive au pas réduite dans les bornes, la ligne le dit ; une image
d'un type non pris reste refusée.
