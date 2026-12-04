# Atelier vierge : sérialisation et publication complète — 5 décembre

Ticket multi-dépôts existant ; source Archi cf30be4473/a19 recoupée en RO.
Branche personnelle `codex/recherche-atelier-bootstrap-05dec`, WT PC
`/home/lucied/git_workspaces/recherche/05-12-2026-atelier-bootstrap`.
Aucun doublon d'attribution trouvé ; Archi garde le témoin natif concurrent.

## Diagnostic et premier rouge conservé AVANT correction

Le refus cp config/atelier/templates d'Archi est en amont de l'inscription
du dépôt déjà sérialisée. poser_l_atelier a deux appelants : CLI atelier et
ouvrir_un_dossier. Il testait manifeste.is_file puis copiait directement
le gabarit dans la destination finale, sans verrou. En outre, l'hôte peut
voir ce manifeste pendant la copie et contourner poser_l_atelier : le seul
verrou de cette fonction ne suffirait pas à ce raccourci de lecture.

Témoin Rust direct prépublié **45fb113e8e3a694973f119904e6757cf9b86c4c1**.
Deux appels réels, mêmes roots/config/data, config ET data initialement
absentes (assertion), racine et home factices. Aucune préinstallation
atelier, hôte, base ou index dans cet oracle. Premier appel retenu après
copie des gabarits et avant configuration, second lancé par le contrôleur
extérieur ; pas de barrière à deux dans un verrou. Retours et instantanés
à chaque retour sauvegardés AVANT première assertion.

**0/1/0,0.06s,rc101.** Pendant la retenue, manifeste final visible. Le second
retourne OK/reused sur un JSON typé valide MAIS database/root/launched_from
non configurés et livre absent. Après libération, le premier termine avec
un manifeste correct. L'assertion de non-publication prématurée est rouge.

C'est un interleaving déterministe de publication prématurée, PAS la même
chaîne stderr cp que la passe native Archi. Il confirme l'initialisation
partagée non atomique ; ne pas prétendre avoir rejoué deux TTY ni observé
la collision cp exacte ici. Bruts, diagnostic et ELF archivés avant le fix.

## Correctif minimal et frontières

Produit prépublié **7671cbc89e38acb475f8d1d652bb45eee2357a00**.
Deux fichiers produit seulement : code_tree.rs et builtin_templates.rs.

- poser_l_atelier réutilise with_tree_registration, son mutex/flock EXISTANTS,
  et recontrôle l'installation sous cette sérialisation. Vérification des
  appelants : bootstrap appelé avant attach_with, pas de réentrée du verrou.
- Préparation dans un dossier réservé exclusivement et caché de la config,
  gabarits/configuration/liens finalisés à l'écart. Pas de manifeste final
  visible avant la fin ; publication du répertoire par rename sur même FS.
- Provenance livre préparée AVANT publication sous l'identité canonique du
  chemin final. La petite primitive interne record_from(final,prepared,builtin)
  réemploie le corps existant de record ; record(manifest,builtin) délègue
  avec le même chemin source/destination, comportement public conservé.
- Config canonique utilisée pour la clé de provenance avant existence du
  fichier final ; le chemin retourné conserve la forme de roots.config.
- Préparation créée par cet appel seulement nettoyée par son guard. Une
  installation existante complète garde son manifeste comme avant ; un
  dossier préexistant sans manifeste est refusé explicitement et conservé,
  pas supprimé/réparé silencieusement pour faire passer l'exercice.

Aucun nouveau verrou de production, changement de droits, de carte, suiveur,
choix de projet ou paramètres de modèle. Signature/tuple public de
poser_l_atelier conservés. Le renommage garantit la visibilité cohérente
pour les lecteurs du manifeste ; ce n'est pas une qualification de durabilité
après panne. Installations anciennes corrompues/récupération non qualifiées.

## Qualification ciblée sur la tête exacte

Le témoin conserve ses assertions initiales ; la vérification livre est
RENFORCÉE pour confronter written au hash réel du manifeste final, pas son
seul fichier présent. Le témoin TTY concurrent9862 n'est pas modifié :
ordinary_sessions.rs SHA256
`d29544aaf95d510cd2662f9eee65214f33b2e6ee855e0ba137dc2d751de694b0`.

Source7671 poussée avant essai. Poste CPU32G/j8, SDK2589c50f, target-recherche
unique repris par la garde réelle, offline/locked, cap900s par phase.
Sous-module82df exact, ancien ELF qualifié774980...5072 déjà archivé et
réempreinté avant reprise de target. Deux compilations de lib de tests,
aucun binaire de service installé ou reconstruit.

- **Atelier vierge :1/0/0,2.05s.** Final invisible pendant préparation, second
  ne retourne pas pendant cette retenue. Un créateur/un réutilisateur, même
  manifeste final. À CHAQUE retour : type valide, DB/root/launched_from
  corrects,372entrées de gabarits comparées par contenu/lien (hors manifeste
  intentionnellement configuré), livre présent ET hash conforme.
- **Régression inscription concurrente :1/0/0,2.48s.** Deux résolutions de la
  même cible, une inscription/base, indexings0. Ce contrôle conserve son
  atelier-fixture propre comme le 4 décembre ; il est distinct du test
  atelier vierge et n'en préinstalle rien.

Total après fix **2/0/0,rc0**, un passage par exact ; délais incluent les2s
de retenue artificielle, pas des mesures de performance. Aucun modèle réel,
réseau de test, indexation métier ou accès Sairen. Le second contrôle ouvre
une base native jetable pour la régression, pas un service ou index utilisateur.

## Preuves et ressources

PC exclusivement :
`/home/lucied/.cache/rag3weaver-build/recherche/atelier-bootstrap-20261205-14`.
33f/810368244B, manifeste SHA256
`2c29acc1a386e717e3a80f5a31a3387511a3181ca55076a1dc225b9f9b89b772`,
réempreinté33/33. Bruts red/green distincts, config vierge observée, snapshots
avant assertions, diagnostic antérieur au fix, états livre privés, ELF des
deux phases conservés. Rouge seul14f/405173535B, manifeste
`98514c338429e4ae043e660ca8304d7cd5c0b4babf8df2dbbc558091cb993807`.
ELF vert SHA256
`32d883260439764bbc1201d414691e8bed6691b169859619fc6d587784692fcf`.
Preuves antérieures/branches intactes. Target10656656Kio, environ10.16Gio
(<32Gio), propriétaire revenu à ce WT. Poste rendu, aucun job de ces exacts
actif ; worktree et sous-module conservés. Pas de file/F9/fusion/déploiement.

## Relais C7 vers Archi

**Non bloquant pour le composant ciblé :** bootstrap atomique et régression
qualifiés au pin produit7671cbc89e. Le parent ca6e contient déjà le témoin TTY
concurrent exact ; aucun besoin d'en modifier les assertions, d'initialiser
l'atelier à l'avance ou de supprimer un manifeste. Préparer source et binaire
concordants sur le pin retenu par Archi, selon son autorisation de passe.

**Bloquant pour annoncer le parcours deux TTY réussi :** aucun passage TTY
réalisé par Recherche. Archi garde ordinary_sessions_offer_the_declared_projects_before_implicit_assignment,
son premier rouge et les invariants de choix de projet/pairs/boîte ; aucun
vert de ces capacités transféré. La réparation de vieux états incomplets,
les pannes disque et des écrivains ne respectant pas le verrou ne sont pas
qualifiés ici. Pas de GO natif supplémentaire déduit de ce rapport.
