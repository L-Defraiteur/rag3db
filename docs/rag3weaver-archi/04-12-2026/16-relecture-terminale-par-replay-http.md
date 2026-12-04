# Verdict terminal : lecture HTTP existante, corrélée mais bornée

## Question ED22 et sources réellement relues

ED69628845f3, rapport22-identite-et-fin-correlees-puis-verdict-perdu-au-rechargement.md,
source témoin7bf427369a : avant reload fin200/200, après reload même origine
et execution_id mais fin absente des Map mémoire de page. Rien dans ce
constat n'établit une perte des données indexées. Aucun navigateur rejoué ici.

Voies relues : ide.rs GET/ide/chat, GET/ide/run, POST/ide/call et GET/ide/flux ;
DaemonHost::chat_state ; worktrees::suivre_le_premier_index et capsule
index_origin ; lib/progres.ts et lib/host.ts au pinED69628845f3.

Le reçu du tour relu par GET/ide/chat garde l'origine, pas un RepoIndexed
terminal ajouté après coup. La capsule interne conserve l'origine et le
journal corrélé, pas le verdict complet calculé par le suiveur (comptes compris).
Le journal garde sa ligne de fin : ce n'est pas à lui seul un endpoint de
lecture des comptes200/200 de CETTE exécution. GET/ide/run décrit le run du
graphe, dont la fin ne vaut pas fin de son index de fond. show_progress rend
l'origine connue mais ne restitue pas de terminal historique par execution_id.
Rag/indexed_tree actuels ne doivent jamais remplir ce manque pour une autre
exécution passée.

**Une lecture existante est bien accessible : le replay SSE HTTP.** Elle
restitue le RepoIndexed complet conservé, avec identité d'exécution. Ce contrat
est borné, pas une API durable de lookup du terminal.

## Contrat existant de lecture pour ED

```text
GET /ide/flux?sujets=repos&depuis=<dernier_id_connu>
# ou GET /ide/flux?sujets=repos avec Last-Event-ID: <id>
```

Même authentification IDE que la page (cookie de l'hôte), lecture sans
exécution d'outil. Requête explicite depuis0 possible pour récupérer les
événements encore présents. Chaque trame porte un idSSE, backend et événement.
Choisir RepoIndexed par **backend ET execution_id**, jamais « le dernier
verdict de ce backend ». Les mêmes id/at_ms/champs métier sont rejoués, pas
recalculés depuis le catalogue courant.

Source Flux::abonner_avec : filtre par sujets, replay des id strictement
supérieurs au curseur, ordre de publication protégé ; sans curseur une
fenêtre neuve commence maintenant. Tampon **2048événements global**, pas
2048par backend ni par sujet. Si le curseur précède la fenêtre conservée,
`event: lacune` indique depuis/premier et la raison. Une lacune ne prouve pas
que le terminal cherché est absent : il faut encore chercher l'exacte
execution_id dans les trames conservées ; si elle manque, résultat inconnu.

La série est celle de l'epoch de l'hôte, renouvelée au démarrage ; ne pas
transporter un curseur comme s'il appartenait à la même série après restart.
Sur reconnect, le SharedWorker peut avoir déjà consommé le terminal alors
que les Map d'une page rechargée sont neuves. Son dernier curseur ne signifie
pas que la nouvelle carte dispose de toutes les trames précédentes.
Ces règles d'absence de curseur/epoch sont recoupées au source ; le témoin
ci-dessous éprouve directement les deux formes explicites depuis0, la
corrélation à deux exécutions et la lacune après éviction.

## Preuve native HTTP, deux index réels

Témoin prépublié/exécuté **9e23053e2406aef8ad7627527fcff0c63097594d**,
branche codex/archi-index-terminal-read-04dec, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-index-terminal-read`.
Base9b3b4e008d, produit081015af75 inchangé : uniquement témoin et ticket
modifiés, aucune UI, nouvelle API ou mutation du producteur d'origine.

Deux attachements/index réels successifs du même backend, séparation par
fermeture, ajout d'un .rs puis réouverture ; embedder loopback, factoryLLM
refusant tout appel. Origines déjà produites par la voie normale, pas
recréées ou fabriquées pour le test.

- A : RepoIndexedid60, execution_id
 `index-b0d2396e79cc516359b53100447c6ebbd5376efc96359a1889031f02b664ace9`,
 **15fichiers/15symboles**, oktrue.
- B : RepoIndexedid140, execution_id
 `index-b089b150547ce8dac0e8c228a7f12854458aedcd159f2d197c368775e2290c7a`,
 **16fichiers/16symboles**, oktrue.
- Même backend57b35809ad45 et même manifeste de flux ; les identifiants
 d'exécution diffèrent. A ne peut être remplacé par le dernier B sans
 faire échouer l'égalité exacte du verdict.

Un vrai DaemonServer sur127.0.0.1:portjetable, même hostFlux conservé :
GET/ide/flux?sujets=repos&depuis=0 renvoie HTTP200 et retrouve chaque
RepoIndexed exactement une fois, **objet complet égal au verdict reçu en
direct**, id compris. Aucun Rag ni état global utilisé pour reconstruire A.

Après2050événements synthétiques d'un autre sujet : GET avec Last-Event-ID:0
renvoie HTTP200, event: lacune et aucune des deux fins. Le filtre repos
n'empêche donc pas l'éviction par le trafic global. Les reçus d'origine
initiaux restent inchangés. Cette lacune ne permet aucune conclusion de
perte d'index ; elle dit la limite de cette source de replay.

Un seul exact : **1/0/0,rc0,3,77s**, sous posteCPU32G/j8,SDK2589c50f,
targetArchi unique,timeout1200/confineur1100.
`validation-w_f7qspe` : **VERT0,restes[],nettoyé=true**. Serveur de témoin
arrêté proprement, aucun job encore actif. Aucun nouveau rouge.

## Preuves exclusivement PC

`/home/lucied/.cache/rag3weaver-build/archi-index-terminal-read-20261204/` :

- run-9e23.sh/source-9e23.json ;
- run-9e23.log SHA256
 `05d6c849e062e4edc1cb3a2709a22512e79db9f77a7a5693b510853c9b61e37d` ;
- evidence-9e23.json SHA256
 `38505b86895c1059996e9e3571a0bb4fcc052caaaa090c98601e082f0c4be92f` ;
  reçus originaux, fins directes et deux réponses HTTP brutes avant assertions ;
- manifeste8pièces manifest-9e23.json SHA256
 `27f9cd9d19a1b04e070bf44139bf6e10cc41ba75f362165eada5440a63f42768`.

## Classification et relais

- **Non bloquant pour utiliser une preuve encore retenue** : route de replay
 existante, source exacte corrélable, contrat/proof disponibles pour ED ;
 cela ne constitue ni une implémentation de réhydratation UI ni son vert.
- **Bloquant pour garantir toute relecture historique** : hors tampon ou
 après nouvel epoch, pas de lookup terminal durable recensé sur la voie
 actuelle. Il faudrait une décision de raccord hôte, pas un retour au Rag
 global, une lecture Git ou une nouvelle origine.
- **Non bloquant pour le diagnostic borné** : le rouge visuel ED22 reste
 conservé ; cette preuve ne tranche pas à elle seule tous ses ordres de
 souscription ni la solution de production à choisir.

Ticket ouvert. Aucune modification produit/UI, navigateur, F9, union99aed,
file, modèle réel, donnée utilisateur ou déploiement.
