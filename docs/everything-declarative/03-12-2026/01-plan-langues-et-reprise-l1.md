# Langues de l'IDE : découpage d'origine et reprise L1

Provenance : échange ED → c7/ca, copie nect4r-main, le 2 décembre 2026 à
15:26:19 UTC ; c7 répond à15:26:22 « découpage validé tel quel », reçu
à15:26:24. Référence de message3a669682-c5d2-4056-9f63-d038ecb4b40c,
validation17e99d8f-2fae-4110-9f79-11cc9eca98dc. Relevé retrouvé et relu le
3 décembre, indiqué par Lucie ; ce document porte le contrat sans dépendre
d'un chemin privé ni recopier le journal de session.

| Lot | Périmètre validé |
| --- | --- |
| L0 | Catalogues en/fr et t(clé,valeurs), sélecteur drapeaux ET noms visibles, préférence par personne chez l'hôte, garde JSX/attributs dans build --check et liste des vues en attente ; témoin clic puis rechargement. |
| L1 | Coquille main.tsx : navigation, bandeaux dont « pas ouverte en ton nom », en-têtes de page. Garder les routes, les identifiants DOM et les états du flux. |
| L2 | Home, Board, dialogues projet/dépôt, Agents, NeedsAttention. |
| L3 | TaskThread, TaskReview, Composer, NoticeCard : attente, reconnecté, têtes d'appels. |
| L4 | Since, Memory, Settings (Pages). |
| L5 | Textes composés par l'hôte : tables du fil, sortes du journal, quatre titres du rapport. Accord TTY avant la table partagée ; sans personne connectée, langue déclarée par backend, anglais par défaut. |
| L6 | Ancien Chat et étiquettes des spécimens ; accord Banc pour Workflows. |

Chaque lot : vrai témoin navigateur ROUGE avant correctif, anglais par défaut,
puis français après clic, bundle rebâti. Ne pas traduire les contenus des agents,
tâches/fichiers, noms d'outils ou modèles. Usage est un lot séparé nect4r-main :
55e25c72cd7be6c82fe270a014617c92be7cf5c9 est en file, ses routes, vue, usage.*,
relais et témoins sont préservés. Pas de lot L2-L6 commencé par cette reprise.

## Acquis et manques L0 constatés

Socle i18n c4f1da484aaff08ff23d6310ba44850144aa57c8 et préférence hôte
6c66ec06efdf28de588c0cbfc2c18b0383171873/PR1213 ancêtres du master.
Clôture qualification PR1215/7cee477f594b6258eac227e61a81693ec8fb3e6d.
Parité des clés, clés nommées présentes, repli journalisé, anglais par défaut,
route et persistance hôte ont leurs preuves. Le navigateur conserve un cache
local ; un reload seul ne départage pas ce cache et la persistance hôte.

Manques réels relus : les noms English/Français ne sont que des aria-label,
pas visibles à côté des drapeaux ; la garde actuelle contrôle les clés mais
pas les textes JSX/title/placeholder/aria-label restés en dur, ni les vues en
attente. Ticket de reprise créé avant diff ; les anciennes preuves ne sont
pas présentées comme couvrant ces manques. Renforcer le témoin de rechargement
en vidant le cache local avant la nouvelle lecture hôte.

## Reprendre

WT dédié rag3db-cx-ed-ide-english-l1-r1, branche cx-ed-ide-english-l1-r1,
base7cee477f59. Relire le ticket de coquille avant code ; témoins d'abord,
publication des sources avant exécution sur luciepc sous poste CPU32GiB/j8.
Target propre à ce lot et réutilisé entre rouge/vert, jamais celui du pousseur.
Aucun provider, hôte de démo ni secret. Suivi hive-design-reader-2 distinct.

## Réparation des prérequis effectivement manquants

Deux vrais rouges navigateur après correction des préconditions du harnais :
coquille Ruche au lieu de Hive et noms de langue invisibles. Le premier bundle
corrigé donne trois témoins verts (coquille, noms, sélection/reload). La garde
AST et ses mutants passent, sans dépendance ajoutée ; liste explicite des vues
non migrées dans lib/i18n-pending.json (L2-L6, dont spécimens).

Un troisième manque L0 est confirmé par le navigateur : ancien cache fr,
hôte sans choix (null), français affiché au lieu de l'anglais. La correction
supprime lecture ET écriture du cache i18n ; le choix vit chez l'hôte et dans
l'état de session. Le nouveau témoin vide aussi le cache avant reload après
choix français : il ne confondra plus cache et persistance hôte. Les autres
localStorage ne sont pas modifiés.

Les attentes des anciens témoins sur « flux : ouvert » lisent maintenant
l'attribut data-flux stable ; le nouveau témoin de langue vérifie les deux
textes visibles. Aucun comportement du flux, contenu agent/modèle ou relais
Usage changé. Le bandeau d'identité garde son vrai test hôte/personne.
Qualification finale à consigner séparément avec tête exacte et journaux ;
les diagnostics/rouges intermédiaires sont conservés au ticket, sans les
présenter comme des refus produit lorsqu'ils venaient du harnais.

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
