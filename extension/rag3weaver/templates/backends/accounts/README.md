# Accounts

Le stockage privé des comptes d'un produit : un même schéma et une même capacité de runtime, une base par
produit. `Account`, `Identity`, `Session` et `Membership` ont leurs identités stables déclarées et `signals: []` :
des enregistrements persistants, sans chunks, vecteurs ni index de recherche. Une identité est le couple
`(provider, subject)`, jamais l'adresse courriel.

L'adaptateur `accounts::BackendAccounts` écrit identité, compte et session dans une même transaction. L'hôte
génère l'aléa du cookie ; seul son SHA-256 persiste. Désactivation du compte, expiration absolue, inactivité
et révocation sont contrôlées avant toute authentification. Les appartenances aux organisations sont déclarées
ici ; aucune route publique de connexion ne donne de rôle ni d'organisation.

Instancier ce gabarit par le mécanisme habituel et désigner son manifeste depuis `accounts_manifest` dans le
`auth.json` du produit. Ne pas monter ce backend comme source d'outils publics. Le schéma des entités est
séparé de la politique d'authentification ; voir le [guide des comptes](../../../docs/product-accounts.md).
