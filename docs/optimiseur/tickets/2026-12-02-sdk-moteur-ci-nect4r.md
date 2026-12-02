# Préparer l'artefact moteur de CI nect4r

- **État** : en cours — préparation privée, aucune publication autorisée
- **Famille** : produit
- **Gravité** : blocage — le backend natif privé n'a pas encore d'artefact CI qualifié
- **Atteignable en service** : non, préparation de CI sans service réel
- **Touche rag3weaver** : oui, consommation de son SDK natif ; aucun changement de runtime prévu
- **Pour** : G avec embarquement ; publication et nouveaux accès réservés à Lucie
- **Signalé par** : Lucie le 2 décembre, plan nect4r § dépendances

## Raccord avec embarquement

Parent : `docs/embarquement/tickets/2026-12-02-le-directory-de-nect4r-ne-charge-pas-encore-le-contexte-tenant-persistant.md`.
Embar confirme ne pas avoir de ticket artefact séparé. Son consommateur privé
est `emb/2026-12-02-tenant-directory-store`, source ca4b4cb476fd752c5b8017de632d40d142102b87,
ticket privé `docs/tickets/2026-12-02-persist-tenant-directory.md`.
Le futur `native-store` active rag3weaver/rag3db-native ; Embar garde Cargo et le backend.

## Faits avant préparation

SDK existant : source moteur 2589c50f6bcdb556a13d8eb9eb88e19e19235098,
BUILD_ID `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Le magasin contient moteur, en-tête agrégé, build_id.h, vector et geo. Le pont
Rust partagé exige les deux en-têtes et le moteur ; PreparedBackend charge
vector même au chemin lexical. Geo n'est pas nécessaire au témoin demandé.
Le runtime exige notamment GLIBC_2.43 et GLIBCXX_3.4.32 : le BUILD_ID seul ne
prouve pas la compatibilité avec un autre système.

CI privée à aa12/ca4b : ubuntu-latest, aucun téléchargement SDK, tests sans
native-store. Run 46986455794 : ubuntu-26.04.1/image 20261129.15.1, pas 24.04.
Les versions effectives et le chargement restent à prouver ; un ancien runner
ne doit pas être annoncé compatible d'après le vert PC.

## Livrable et critères

Paquet minimal préparé hors magasin, fichiers et empreintes SHA256 exactes,
pins moteur/pont/recette distincts, notices, préflight de chargement propre,
témoin moteur+vector+écriture/relecture après réouverture sur une base privée.
La recette de consommation est un exemple inactif ; pas de modification du
workflow/Cargo d'Embar. Témoins du préparateur rouges avant implémentation,
puis verts, diagnostic conservé avant tout rejeu.

Publication d'un release/artefact, nouveau token/droit inter-dépôts et activation
du workflow restent à Lucie. Aucun changement de courant, SDK installé, service,
base existante, dépôt privé ou secret.

## Préparation qualifiée, publication en attente

Recette et preuves : `docs/optimiseur/02-12-2026/sdk-ci/README.md`.
Préparateur/source9550c418f7, 3 tests Python verts, témoin C++ déplacé et
isolé bwrap vert avec moteur+vector du paquet, une base privée128Mio et
réouverture exacte. Archive locale9 247 860octets, SHA256
`e3b2d9d1bc66a8e60a406563bcccb74497924a4b0ffab685e5ab2878c10f3b1e`.
Pin pont recoupé : e9a7e5b2b6f9675d4c91b300bcbba3a306609753,
consommateur f9cb49ac8257eaffb6a09fdde75054fa40aa535f ; aucun code privé modifié.

Contre-témoins non qualifiés conservés : Python absent dans Bookworm (127),
puis ld-linux--list rendant0 malgré des versions GLIBC absentes. Aucune
assimilation de ces sorties à un chargement réussi ni rejeu sans diagnostic.

Le besoin de publication/activation CI et d'accès éventuel inter-dépôts reste
ouvert pour Lucie. Le chargement sur le runner GitHub lui-même reste non joué.
Aucun SDK installé, courant, service ou secret touché.

Consommation locale de l'archive elle-même qualifiée : digest externe,
extraction neuve, manifeste, puis BUILD_ID/vector/écriture/réouverture et maps
en bwrap, `from-archive.log` VERT. Le paquet reste exclusivement privé sur PC.
Ce résultat ne qualifie ni le runner GitHub, ni le backend privé d'Embar.
