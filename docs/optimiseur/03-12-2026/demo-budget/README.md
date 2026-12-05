# Budget des démonstrations du 3 décembre UTC — inventaire RO

> **Mise à jour du 5 décembre 2026 (G)** : décision de Lucie, transmise par c7 le 5 décembre. Le plafond des démos
> est de **10 USD par jour et 100 USD par mois** ; le registre de campagne de l'hôte de démo portait 0,10 USD par mois.
> Ce plafond se pose dans le registre de campagne (`~/.local/state/rag3weaver/demo-campaign/prices.json` à luciepc)
> sur le « oui » de Lucie, jamais par un agent. **Il est posé le 5 décembre avec l'accord de Lucie** (relu par Banc à
> 14 h 26, vérifié par G) : `currency USD`, `monthly_cap 100`, `daily_cap 10`, `free_private_hosts false`, SHA-256
> `de0dc2f6d1d0435f7285fe5200b3ad8465f29ff312e32a7bbffd6f08c7d25753` ; l'ancien registre (`monthly_cap 0.1`) est gardé
> à côté, dans `prices.json.avant-0512`. Banc garde seul le registre. Ce document reste l'inventaire du 3 décembre :
> son certificat `UNKNOWN` porte sur ce jour-là et ne devient pas un crédit. Avant un appel réel, le budget du jour
> se relit dans le registre de Banc, dépenses et réserves comprises.


## Verdict

**UNKNOWN : aucune borne globale suffisante pour admettre 0,10 USD n'est justifiée.**
Ce n'est ni « 10 USD disponibles », ni « le solde réel est nul ». La borne
prudente d'admission est0 tant que la couverture et la coupure ne sont pas établies.
`opening_spent_usd`, `opening_held_usd` et le cap prospectif sont NULL.

Mandat de Lucie, relié au prévol Banc `dcd3c970e9`,
`docs/banc/03-12-2026/03-prevol-du-premier-essai-reel-a-deux.md`, et au ticket
coordonné `docs/banc/tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md`.
Ce ticket est porté sur la branche Banc (39a3a11b78), absent du master36ed lu
au départ : Banc garde seul sa mise à jour ; G lui transmet ce lien et le SHA.

Certificat d'observation : [opening-inventory.json](opening-inventory.json), schema_version1,
SHA256 `c6a7f4c13009c9dbad98cb7526e6cac95ac97df394b73bab34b1d9f9665d2887`.
C'est un résultat d'audit hors registre, pas une écriture financière ni une
preuve de cutover. Le répertoire prospectif PC `.local/state/rag3weaver/demo-campaign`
a été vu présent/vide et n'a jamais été initialisé ni modifié par G.

## Fenêtre, méthode et couverture

Jour demandé : 2026-12-03, UTC. Les deux postes sont en CET(+0100), horloges
UTC concordantes lors du relevé. V2 observée tablette04:05:22.547731Z et
PC04:05:40.635548Z ; pas de photographie atomique commune, pas de garantie
sur les appels après ces instants.

Collecteur source f9c12e6ea2 : noms de fichiers comptables mensuels, contenu
JSON de comptabilité seulement, agrégats, SHA256, inode/taille/mtime avant et
après ; aucun enregistrement brut exporté. Racines détaillées dans les snapshots :
`.local/state/rag3weaver`, `.local/share/rag3weaver`, caches rag3weaver/banc/démos,
`~/essai-*` (dont petites-mains), `/tmp`, `/dev/shm`. Les workspaces arbitraires,
HOME/XDG personnalisés hors racines et journaux portant d'autres noms ne sont
pas réputés couverts. Pas de liens suivis ; vaults, noms secrets/credentials,
.git, targets, dépendances, modèles et arbres d'index sont exclus.

V1 cherchait décembre ; V2 étend aux autres mois : un settle conserve le
jour/mois de réserve mais possède son propre horodatage. L'analyse ciblée
257011fa4c valide TOUS les timestamps UTC des sept fichiers réels et leur
empreinte avant/après, puis rapproche les paires parID sans appliquer la
libération automatique des réserves orphelines/âgées de Ledger::calls.

| Poste | Candidats mensuels | Banc synthétiques attestés | Namespace tests cfg(test) | Fichiers réels examinés |
| --- | ---: | ---: | ---: | ---: |
| tablette |74|50|21|3|
| PC |768|50|714|4|

Les100 fichiers Banc sont des preuves sur doubles, souvent copiées entre
postes : ne jamais les sommer en dépenses. Les735 fichiers du namespace
rag3weaver-usage-witnesses correspondent au contrat cfg(test), pas à une
preuve d'appels réels ; même des lignes `paid`/`vertex` y sont synthétiques.
Les38 journaux positifsUTC tablette et42 PC appartiennent uniquement à ces
classes, pas aux sept fichiers réels retrouvés. Cela n'atteste pas l'absence
universelle de voies de dépense non retrouvées.

Erreurs de parcours conservées :14 tablette,10PC (dont les répertoires privés
systemd et2 racines temporaires PC inaccessibles/disparues). Aucun sudo,
réessai forcé ou accès protégé. Aucun fichier réel identifié n'a changé entre
ses deux relevés de métadonnées/empreinte. Une absence dans ce périmètre n'est
pas une liste exhaustive des commandes réellement exécutées.

## Registres réels, coûts observés et engagements

| Famille | Mois/lignes | Dernier événement UTC | Événements UTC3déc | Réserves sans settle |
| --- | --- | --- | ---: | ---: |
| PC défaut usage | novembre8562 + décembre1766 | 2déc23:08:58.596Z |0|0|
| PC ancien ED/home usage | novembre100 + décembre82 | 2déc06:51:19.699Z |0|0|
| tablette défaut usage | novembre6670 ; décembre absent | voir snapshot |0|0|
| tablette petites-mains/home usage | novembre2195 + décembre292 | 1déc13:59:41.708Z |0|3 en novembre|

Total19 667 lignes, sept fichiers, quatre familles. Aucun timestamp réel du
3UTC ni ligne nominalement attribuée au3UTC dans ce sous-ensemble. Donc0dépense
et0nouvelle réserve COMPTABILISÉES pour le jour dans ces seuls journaux ; cela
ne devient pas un total global tous lanceurs.

Les trois réserves anciennes sont datées29nov(2) et30nov(1), flagfree=false,
deux sans PID/start. On ne les efface pas, ne les solde pas et ne les compte
pas à zéro parce qu'elles sont âgées ou qu'un processus serait mort. Leur
seul état ne démontre ni dépense ni engagement à imputer au3déc ; une règle
explicite de rattachement/exclusion ou un reçu local de clôture est nécessaire
si elles doivent contribuer à une borne d'ouverture. Elles restent un passif
historique signalé, sans montant USD inventé. L'inconnue globale existe déjà
par défaut de couverture des lanceurs, indépendamment de ces trois lignes.

Prix candidats : les deux configurations par défaut sont USD/monthly200,
daily_cap absent, aucun DeepSeek, SHA identique c8aba719... ; ancien ED
monthly0.4, tarifDeepSeek, daily absent ; petites-mains monthly0.47,
daily absent. Ce sont des fichiers actuels candidats, pas une preuve de
configuration effective de chaque ancien processus. Un plafond mensuel ou
une exemption humaine ne prouve pas une borne journalière globale10USD.

## Sessions, commandes et anciens hôtes

Attestations reçues, strictement bornées à leurs propres fils :

- Banc : aucun réel après dcd ; B2/capture sur Callback, tous banc-b2-*/banc-daily-* synthétiques.
- ED : depuis00UTC, uniquement qualifications Cargo/Chrome/Node avec mocks, pas de provider payé/réserve ; hôte7991 non appelé/redémarré par ED. Pas d'attestation sur les autres utilisateurs de l'ancien hôte.
- Archi : aucun réel entre00UTC et04:01:17UTC, Callbacks/MockLlm/fakeSSE seulement, racines archi-witness/b2/card connues ; features compilées ≠ appels.
- C7 : aucune commande payante lancée par la coordination ; recherche dans les comptes rendus seulement indicative, pas décompte global.
- G : inspection et qualifications natives/SDK seulement, aucun appel de modèle ni réserve créée par ce fil.

Métadonnées de processus et unités lues sans cmdline ni environnement :
PC daemonPID55524/start172428187, actif depuis22nov20:13Z ; ancien
EDPID1420598/start254010268, ppid1, actif depuis2déc06:50Z, stdout/stderr
vers ed-hote-jetable/hote.log. Ce log a encore une mtime3déc02:30:16Z,
mais sa mtime ne prouve pas un appel payant. Tablette daemonPID2068432/
start63650636 depuis28nov23:35Z ;55processus portent l'exécutable installé,
ce qui ne démontre pas55hôtes payants. Aucun de ces processus n'est arrêté.
L'absence de FD usage au moment du relevé ne prouve pas une absence d'écriture
passée : Ledger ouvre/ferme ses fichiers lors des ajouts.

Inventaire des reçus de lancement : noms/tailles/mtimes des scripts et logs
petites-mains (passe*/tirage*/hote*, dernier journal connu1déc14:00Z) et
ed-hote-jetable (hote-demo*/entrer-demo.sh/rebâti*) relevés. Leur présence
ne prouve pas leur exécution le3. Aucun historique de shell, transcription
privée, env, cmdline ou prompt n'a été lu pour reconstruire une commande.
Les corps potentiellement sensibles de ces scripts/logs ne sont pas exportés.

Recherche supplémentaire de noms d'exports locaux dans Downloads/Documents/
Téléchargements, profondeur bornée : aucun export correspondant au jour établi.
Lors du premier passage, PC présentait des guides de facturation et un CSV
nommé pour202608, laissés non lus ; leur présence seule ne couvrait pas le3déc.
Le CSV a depuis fait l’objet du contrôle ciblé décrit au complément ci-dessous. Aucun accès à une
API d'usage, de facturation ou à un endpoint modèle n'a été fait.

## Lacune exacte et levée sans paiement

Il manque soit un ensemble EXHAUSTIF attesté des voies payantes et reçus de
lancements/réservations du jour (anciens hôtes et commandes directes/fermées
compris), soit un export LOCAL déjà existant couvrant indépendamment toutes
ces voies, avec les engagements en cours. Les assertions0par fil et les
registres silencieux n'excluent pas un autre HOME, client non metered ou
lanceur disparu. Aucune borne supérieure globale <9.90USD ne peut donc être
établie avec ces pièces ; le solde minimal utile0.10USD n'est pas prouvé.

C7 doit compléter cette couverture et le rattachement temporel des anciennes
réserves, puis établir une coupure datée avec aucun writer payant hors du
Ledger explicite Banc PC. Pas besoin d'arrêter un service pour cet audit, et
aucune opération sur les hôtes n'est mandatée ici. Pas de reconstitution de
lignes financières, de reset à10 ou de réglage manuel de l'historique.

Une fois des bornes FINIES justifiées, Banc peut qualifier le raccord unique
`min(10,max(0,10-upperSpent-upperHeld))`, avec un seul Ledger atomique ; sinon
UNKNOWN refuse avant construction du client réel. Une borne supérieure
prudente suffit si elle prouve au moins0.10USD disponibles : le montant exact
n'est pas exigé. Le registre prospectif neuf ne crée pas cette preuve rétroactive.

## Pièces conservées et transmission

R sur les deux postes : `~/.cache/rag3weaver-build/G-demo-budget-inventory-20261203-01/`.
Snapshots V1/V2 et analyses agrégées, sans copie des lignes financières ; les
hashes dans opening-inventory.json lient chaque pièce.

- tabletteV2 : d3c3d4f09ac042f1ae60a8b7b5977bc505dec40b471f5ed3a7f03084cd11171a
- PCV2 : 0ff168ada9d0909a8e0d275a6cb5a6a7eee4c6d3f83e77cc8f2560470c74dc35
- tabletteanalyse : 41f3193772f75663e4c323a4697a01be9bde465fba296a10695295a8b4743d71
- PCanalyse : 61102a05eade2720f93e9125fc0868d96d1ef713dba04e091e385324433b3a68

Contrat/artifact exact transmis à Banc et C7 ; Banc garde l'append du ticket
équipe coordonné, sa branche étant encore distincte de master. Aucun secret,
.vault/credentials, provider, facturation payante, registre réel, service ni
J06 touché. Ce rapport n'autorise aucun paiement.

## Complément : contrôle ciblé d'une source indépendante existante

À la nouvelle demande de coordination, aucun parcours des registres ni relevé
sur les hôtes actifs n'a été répété. Une seule source existante et déjà
repérée a été vérifiée : le CSV local de facturation nommé pour202608.
Identifiants, montants et lignes brutes non exportés ; aucune API contactée.

32lignes,30 555octets, mtime14septembre2026 ; SHA256
`63d568edc59111434e76f8f4fb56d75735b1916fd60c2c13cbd6d95ce8806daf`.
Les colonnes billingPeriod indiquent1–31août2026, servicePeriod1août–1septembre,
et les dates d'usage sont1–31août. Devise EUR. Le31 dans08/31/2026 lève
l'ambiguïté du format MM/DD/YYYY. Ce document est donc hors de la fenêtre
3décUTC et n'établit pas les engagements de démonstration en cours ce jour.
Il ne fournit aucune borne dépense+engagements valable pour la tentative.

Pièce : `independent-source-supplement.json`, reliée par SHA au certificat
initial inchangé. Le verdict reste UNKNOWN. La fenêtre des journaux demeure
00UTC–environ04:05UTC, pas prolongée par ce contrôle d'un export ancien.

La pièce manquante est exactement un export LOCAL déjà existant couvrant
indépendamment TOUS les lanceurs payants de démos et leurs engagements sur la
fenêtre, ou un ensemble exhaustif attesté de ces voies avec reçus rapprochés.
L'absence de commande payante lancée par coordination et les mentions
Vertex/DeepSeek dans seulement deux comptes rendus sont des indices bornés,
pas cette couverture. Il suffirait d'une borne supérieure prudente justifiée
spent+held<=9.90USD à une coupure cohérente, pour admettre0.10USD ; l'exactitude
au centime du montant dépensé n'est pas exigée. Ici cette borne n'est pas prouvée.
Les trois réserves novembre sont conservées sans libération ni imputation
nouvelle. Banc reçoit le verdict explicite pour son ticket équipe, distinct
du ticket premier équipier/magasin ; aucune tête Banc modifiée par G.
