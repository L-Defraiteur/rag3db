# S4 : le formulaire de contact du site, dans l'hôte

- **État** : ouvert, pas commencé (2 décembre 2026)
- **Famille** : produit
- **Gravité** : planification ; le formulaire du site répond « pas encore disponible » tant qu'il manque
- **Atteignable en service** : non, rien n'est en ligne
- **Touche rag3weaver** : oui (`POST /public/contact`, `GET /public/contact/challenge`, un backend `lr-contact`)
- **Pour** : t0w3r-2
- **Signalé par** : c7 pour Lucie, plan `luciformresearch-site/02-12-2026/01-le-plan.md` (lot S4)

## La demande

Les routes qu'attend déjà le front (`lib/api.ts` du dépôt `luciformresearch-site`) : un défi à usage unique pour un
visiteur non connecté, le message gardé dans un backend `lr-contact` (gabarit notebook, cycle reçu → lu → répondu), lu
par Lucie dans l'IDE. L'avis par courriel viendra avec la clé de `luciform-mail` (`gmail.send` seulement), depuis une
liste déclarée d'adresses, avec quota et trace (`02-ce-qui-est-pret.md`).

## Le témoin

À écrire, rouge d'abord : un message sans défi refusé, un défi rejoué refusé, un message reçu gardé et lisible, le débit
par adresse.

## Pour le fermer

Le lot sur master, et le formulaire du site qui envoie vers un hôte local.
