# Traduire la coquille IDE et compléter ses gardes de langue

- **État** : en cours le 3 décembre 2026 ; source L1 qualifiée, union après Usage et intégration attendues.
- **Famille** : produit
- **Gravité** : l'IDE annonce anglais mais sa coquille reste française ; deux engagements L0 manquent.
- **Atteignable en service** : oui, navigation, bandeaux et sélecteur de langue.
- **Touche rag3weaver** : oui, coquille main.tsx et infrastructure i18n existante.
- **Pour** : everything declarative
- **Signalé par** : reprise Lucie du 3 décembre et découpage ED/c7 validé le 2 décembre.

Contrat et provenance : rapport03-12/01-plan-langues-et-reprise-l1.md.
L1 seulement : navigation et textes de main.tsx ; L2-L6 et Usage séparés.
L0 : parité/persistance acquises, mais noms de langues invisibles et absence
de garde des textes JSX/attributs en dur. Le cache local masque potentiellement
une absence de persistance hôte dans le seul témoin de reload : le vider avant
la lecture de contrôle, sans changer l'identité ni simuler la route.

Prévu : publier les témoins, vrais rouges sous poste, puis traduire par t()
et catalogues communs, compléter le sélecteur nommé et la garde AST TypeScript
sans nouvelle dépendance. Liste explicite des vues non migrées, raccourcie à
chaque lot ; pas d'exception globale pour une chaîne française. Conserver les
contenus agent/hôte (L5), routes, sélecteurs DOM et comportement du flux.
Rebâtir le bundle sur PC, anglais puis français dans la même page, préférence
hôte après reload/cache vidé ; attestation exacte puis dépôt selon procédure.
Aucun run ou vert anticipé à l'ouverture du ticket.

## Premiers rouges et correction du harnais avant correctif produit

Source dda9 publiée avant exécution : le vrai navigateur refuse les noms
visibles (English absent) ; le test de coquille n'atteint pas encore Hive :
le bandeau attendu est absent, faute de distinguer jeton hôte et personne. Le cleanup
du nouveau harnais utilise à tort close(None), route publique exigeant une
session : refus unknownSession après les assertions causales. Les deux erreurs
sont conservées ; correction du harnais SEULE pour appeler close_slot interne
sur sa fixture possédée après arrêt du serveur, et préserver le premier panic.
Rejouer les seuls témoins après ce diagnostic avant de modifier les textes.

Guard AST33ac publié avant implémentation : ERR_MODULE_NOT_FOUND attendu et
conservé (garde absente). Archive Git du seul UI sous logs guard-red, aucun
changement du WT pendant sa compilation navigateur. Pas présenté comme un
refus AST déjà fonctionnel ; les mutants seront vérifiés après implémentation.

Compatibilité de L1 : de nombreux témoins attendent le texte français exact
« flux : ouvert ». La coquille traduite doit garder data-flux=ouvert et les
attentes lire cet état stable ; le témoin de langue contrôlera les textes
anglais/français. Aucun fonctionnement SSE ni assertion métier supprimé.

Second diagnostic du harnais, avant tout correctif UI : le test avait confondu
jeton hôte et personne. Les nouveaux témoins n'ont besoin d'aucune base atelier :
hôte minimal avec jeton personne distinct, racines privées, vrai serveur/Chrome.
Suppression de la fixture DB inutile et de son close public ; le serveur et
Chrome sont arrêtés même après panic. Les sources antérieures restent rouges ;
les prochains vrais refus devront être les assertions de langue, pas ces
préconditions. Aucun vert L1 n'est encore revendiqué.

Rouge causal maintenant établi sur ec13aeb907, avant toute traduction :
1/2/0 (témoin historique vert, deux nouveaux refus), 0,86s. Nom English
absent ; coquille rend Ruche au lieu de Hive. Aucun refus de précondition ou
de cleanup dans cette passe. Journaux red2 séparés des premiers rouges.

Correctif L1 : t()/catalogues shell.*, routes et data-flux identiques ;
les onglets sont construits dans App pour réagir à la langue, sans changer
la ligne tabs qui reçoit l'ajout Usage séparé. Le seul composant partagé
AppShell reçoit un brandLabel optionnel, sans traduction de ses autres
spécimens (L6). Noms visibles dans LanguageFlags. La garde AST emploie
TypeScript déjà verrouillé, sans dépendance ajoutée ; liste explicite des
fichiers non migrés. Les textes hôte/agent restent des données, pas traduits.

Premier rebuild : gardes AST (mutants et main réelle) VERTES, bundle produit,
puis build --check refuse shell.search/name/count. Diagnostic : l'ancien
contrôle regex des clés nommées lisait aussi les chaînes de source synthétique
du nouveau module *.test.mjs comme des appels applicatifs. Exclusion des
modules de test, extension de son exclusion i18n.test.mjs existante ; aucun
fichier runtime exclu, aucune fausse clé ajoutée aux catalogues. Journal
build/check.log rouge conservé avant cette correction du contrôle.

Rebuild contrôlé après diagnostic : gardes AST synthétiques et sources réelles
VERTES ; parité/catalogues/montants/repli VERT ; bundle --check octets identiques.
JS/bundle.json copiés depuis PC, CSS et worker inchangés. Aucun vert navigateur
correctif anticipé. Les nouvelles chaînes shell.* ne remplacent pas usage.*.

## Autre manque L0 à départager avant qualification

Lecture de i18n.tsx : firstGuess lit la préférence du navigateur ; quand le
GET hôte répond null (aucun choix de cette personne), l'effet n'adopte rien.
Un ancien cache fr pourrait donc imposer le français à une personne sans choix,
contrairement à l'anglais par défaut décidé et à l'autorité hôte. Préparer un
vrai témoin navigateur cache fr/hôte null avant de corriger ; le reload avec
cache vidé ne couvre pas ce cas. Pas d'attribution à la persistance hôte.

Cache L0 : premier filtre de recette limité à the_ n'a pas sélectionné le
nouveau a_browser... ; trois vrais témoins L1/noms/reload verts, puis assertion
de recette rouge, PAS preuve du cache. Après diagnostic, seul témoin cache joué
sous son vrai nom/source ec4445 : 0/1/0, fr obtenu alors que l'hôte rend null
et anglais attendu. Journaux cache-red et cache-red2 conservés séparément.

Correction ciblée : la langue initiale est anglais, seule la préférence hôte
peut l'adopter ensuite ; supprimer lecture ET écriture du cache navigateur
i18n (aucune autre donnée localStorage touchée). Le clic reste réactif et
POST garde le choix chez l'hôte ; panne de route dite au journal pour la
session, pas présentée comme une persistance. Le témoin cache fr/hôte null
sera rejoué avec tous les autres après nouveau bundle.

## Qualification auteur acquise ; union encore attendue

Source immuable3fc49f327a0cd85036db11a206bdd695db272084, branche
cx-ed-ide-english-l1-r1, propre aux deux postes. Quatre témoins de langue
4/0/0 (trois nouveaux et le témoin historique), plus bandeau d'identité
historique1/0/0 ; noms visibles, anglais initial/hôte sans choix, français
après clic sans reload et après reload/cache vidé. Bundle --check et gardes
AST/catalogues verts. Features9/9 de la source, chaque jeu vérifié par nom.
Sous poste CPU32GiB/j8, outer2400s ; SDK2589c50f complet épinglé, quatre
SHA avant/après identiques. Aucun modèle, provider ni service partagé posé.

Paquet PC journaux-ed/ide-english-l1-20261203-proofs/qualification.json,
SHA256 9c3a1f2be89d18a658d92bcf04c1dc31df7fd3836824f4f3621e833e5f7fd67e.
133 fichiers de preuve PC/local réhachés, zéro écart ; anciens rouges et
erreurs de harnais conservés. Une première lecture du paquet tronquait JEUX
sur une parenthèse de commentaire : compteur de lecture corrigé, aucun test
ou build rejoué. Scan final exe/cwd : zéro correspondance WT/target ; son
périmètre ne prouve ni absence GPU ni sécurité d'une reprise future du target.

**Pas de dépôt L1** : Usage55e25 reste en file. merge-tree statique prévoit
des conflits dans main.tsx, en/fr et les bundles ; aucun index/WT modifié par
ce calcul, aucune union jouée. Après Usage réellement atterri, repartir sur
branche/WT neufs du master frais, préserver usage.* et son parcours ; composer
la coquille shell.*, rebâtir et requalifier la tête exacte avant dépôt.
Ne pas réutiliser l'attestation de3fc sur cette future union. La présente
branche documentaire n'emporte aucun fichier produit et ne dépose pas L1.

Restent hors de cette qualification : les pages L2-L6, les contenus des
agents et les textes composés ailleurs (dont le détail d'erreur waiting.why
issu de fetchState dans lib/host.ts). Le contrôle JSX n'est pas une preuve
de localisation de tous les messages dynamiques. Ils restent au périmètre
des lots suivants, pas déclarés traduits par les cinq témoins ci-dessus.
