# Servir un site depuis un backend rag3weaver créé par les agents

- **État** : ouvert — jalon après le premier essai concession avec DeepSeek
- **Famille** : produit
- **Gravité** : planification de la démo et qualification du parcours visiteur
- **Atteignable en service** : non établi de bout en bout pour le site concession
- **Touche rag3weaver** : oui, gabarits de backends, exposition HTTP et politiques d’accès
- **Pour** : Everything Declarative pour le contrat d’exposition, Banc pour la preuve navigateur
- **Signalé par** : Lucie, discussion du 3 décembre sur le site concession, le CRUD et les droits
- **Ouvert le** : 3 décembre 2026

## Demande de Lucie

Depuis le but et les pièces de stock, les agents doivent construire un site de concession et son backend rag3weaver à la volée. Un visiteur décrit la voiture recherchée, filtre les résultats par prix et ouvre une fiche. Les réponses viennent du stock chargé dans ce backend. [Vision des applications déclaratives](../../orchestration/visions/2026-11-11-applications-declaratives-et-contrats-d-effets.md)

## Point de départ et questions à trancher

Le gabarit `donnees` sert à déclarer des entités et à ingérer et sélectionner les enregistrements. Le témoin HTTP `a_visitor_without_a_token_searches_the_declared_texts_and_reaches_nothing_else` exerce une route de recherche du gabarit `site-docs`. Il reste à établir comment les agents découvrent les capacités disponibles et relient les opérations du nouveau backend aux routes du site. La trace du premier essai DeepSeek aidera à situer la difficulté.

Deux pistes à évaluer avec les déclarations existantes :

- Un helper CRUD pourrait produire des opérations inspectables à partir d’une entité. L’agent choisirait lesquelles créer et lesquelles exposer au site. La recherche par description et le filtre de prix ont leurs propres critères métier.
- Une politique d’accès pourrait associer une route, une opération et son public. L’hôte vérifierait l’identité, le droit et le périmètre des données à chaque appel. Exemple à éprouver si un espace vendeur est ajouté : le visiteur lit le stock publié, le vendeur modifie une annonce de sa concession et une tentative sur une autre concession est refusée.

## Choix du serveur pour la démo

Utiliser directement les routes de rag3weaver lorsqu’elles couvrent les appels du site et les droits du visiteur. Si une capacité manque, l’équipe peut composer le backend avec un serveur applicatif, par exemple NestJS. Consigner ce que ce serveur ajoute concrètement, comme la gestion de session ou l’adaptation d’une route HTTP. Le stock, la recherche et la lecture des fiches restent servis par le backend rag3weaver créé pendant la mission. Dans les deux cas, la preuve visiteur ci-dessous s’applique et la trace permet de suivre la requête jusqu’à ce backend.

Une troisième composition est possible en principe : le serveur web Rust porte les routes du site et utilise la crate `rag3weaver` comme bibliothèque dans son propre processus. La crate contient une cible bibliothèque. Pour qualifier cette option, vérifier depuis une application Rust consommatrice que son API permet de créer le backend à la volée, d’exécuter la recherche et de lire une fiche. La trace des appels Rust doit alors relier la requête HTTP du visiteur à cette instance du backend.

## Critère de fin du jalon visiteur

Sur hôte jetable, partir des pièces seules. Conserver l’identité du backend créé et la liaison de ses opérations aux routes. Dans un navigateur visiteur neuf, filmer une recherche en langage naturel, un filtre par prix et l’ouverture d’une fiche. Vérifier les références et les prix contre l’attendu conservé côté juge. Modifier ensuite un prix dans le stock de test et constater le prix mis à jour sur la fiche après rechargement. Conserver la trace des requêtes vers ce backend et vérifier que le navigateur visiteur ne reçoit aucun jeton d’administration.

Ce ticket suit la preuve de bout en bout. Le choix des helpers reste ouvert. Le parcours de démonstration tourne sur l’hôte jetable dans le cadre des autorisations de déploiement en vigueur.

## Recoupement ED du 4 décembre — routes locales et publication visiteur

Lecture des sources sur luciepc, sans lancement de serveur ni nouvelle exécution des témoins.
Le parcours API acquis par Banc ne vaut pas encore preuve du parcours navigateur public.

### Liaisons déjà déclarables localement

Le manifeste accepte `routes`, dont chaque entrée associe une méthode et un chemin à un
`tool`, avec une `view` facultative. Recherche, filtre et fiche peuvent chacun viser leur
outil déclaré ; les paramètres de chemin, de requête et de corps sont traduits selon son
schéma. `Backend::route` appelle cet outil avec les validateurs et la politique du backend,
puis rend son résultat en JSON ou dans une vue. Aucun helper CRUD supplémentaire n'est
nécessaire pour établir ces trois liaisons lorsque les trois outils existent déjà.

Sources : `extension/rag3weaver/src/routes.rs` (`RouteDecl`, `arguments`) et
`extension/rag3weaver/src/backend.rs` (`Backend::route`). Le serveur
`rag3weaver-backend serve --manifest <backend.json>` les sert sans jeton, exclusivement en
boucle locale. Ce prototype n'a pas d'authentification ; il possède aussi `POST /arret`.
Ce n'est donc pas une porte publique à publier telle quelle derrière un tunnel.
Voir `extension/rag3weaver/src/serve.rs` et les témoins existants
`serve_answers_a_route_over_http_and_hands_the_backend_back_on_stop` et
`serve_refuses_an_address_outside_the_local_loop` dans `backend_reload_tests.rs`.
Ces noms désignent des témoins présents en source, pas des exécutions nouvelles de ce jalon.

### Trois autorités à ne pas confondre

- `invoke_created_tool` est une façade de la tâche : propriété du backend créé, périmètre et
  lectures autorisées sont vérifiés. Ce reçu de tâche n'accorde aucun droit à un visiteur.
- Les appels administratifs de l'hôte, notamment `/call`, restent derrière leur porte à
  jeton. Le navigateur du site ne doit pas recevoir ce jeton pour les atteindre.
- La porte publique existante est une table `public.json`, désignée au démarrage par
  `RAG3WEAVER_PUBLIC_TABLE`. Son contrat strict permet une recherche liée à un manifeste
  et un outil, avec des bornes et des origines CORS déclarées. `/public/search` transmet
  seulement `q` et `lang`, puis projette `title`, `page`, `excerpt` ; elle n'expose pas un
  filtre de prix ou une fiche générique. CORS ne constitue pas une autorisation métier.

Sources : `extension/rag3weaver/src/public_entry.rs` (`PublicTable`, `SearchDecl`,
`PublicEntry::answer`, `hits_of`), dispatch HTTP de `daemon_host.rs`, et témoin
`a_visitor_without_a_token_searches_the_declared_texts_and_reaches_nothing_else` dans
`daemon_host/public_entry_tests.rs`. Ce dernier couvre la recherche documentaire et le
refus sans jeton de `/call`, `/etat`, `/describe`, pas la concession entière.

### Contrat public minimal à éprouver — proposition, non implémentée

La déclaration de publication doit lier explicitement chaque route visiteur à une identité
de backend autorisée et à une opération de lecture précise : recherche, filtre, fiche.
Elle doit conserver les schémas d'arguments et de résultats de ces outils, la référence
métier ouvrable et leurs limites d'exécution. Le visiteur ne choisit pas un manifeste,
un backend ou une opération arbitraire pour sortir de cette liaison. Déclarer un outil
ou créer un backend ne le publie pas automatiquement.

La première capacité non établie dans les portes HTTP relues est cette liaison générique
entre routes publiées, opérations autorisées et autorité visiteur. ED porte le contrat,
le propriétaire du runtime HTTP son application, Banc la preuve navigateur. Il reste à
choisir explicitement entre une porte déclarative du runtime et une adaptation applicative
bornée ; cette note ne tranche ni ne déploie cette composition. Les droits vendeur,
les écritures et le CRUD restent hors de ce minimum de lecture.

### Preuve attendue et frontière du navigateur local — pour Banc

Un navigateur local neuf peut déjà éprouver les routes déclarées du backend créé :
recherche naturelle, filtre de prix, référence retournée puis fiche correspondante,
avec traces liant les trois lectures à la même instance et résultats comparés à l'attendu.
Il peut aussi constater qu'aucun jeton administrateur n'est transmis. Cela ne prouve pas
une politique publique : la boucle locale est la frontière du serveur prototype.

Pour qualifier la porte visiteur, il faudra en plus établir :

- seules les trois lectures explicitement publiées sont appelables ; une route non publiée
  et une opération d'écriture sont refusées sans effet ;
- aucun jeton administrateur n'apparaît dans les URL, ressources, stockage ou requêtes du
  navigateur ;
- une référence ou une tentative de sélection d'un autre backend réellement existant ne
  permet ni lecture ni fuite de son contenu ; les collisions de noms ne changent pas la cible ;
- des arguments invalides sont refusés par le contrat, et une modification ou révocation
  de publication ne conserve pas une autorisation périmée ;
- le filtre et la fiche gardent l'identité métier du résultat, et le rechargement après
  modification autorisée du prix retrouve le stock attendu, selon le critère de fin ci-dessus.

Aucun service, accès réseau, droit, clé, runtime ou fichier de preuve Banc modifié par ce
recoupement. Ticket maintenu ouvert ; aucune preuve publique nouvelle ni dépôt en file.

## Premier contrôle Banc — 4 décembre, liaisons absentes

[Rapport Banc18](../../banc/04-12-2026/18-premier-controle-visiteur-liaisons-absentes.md).
Contrat documentaire3262d2d1b5 recoupé avec les reçus du dernier parcours scripté
22bc2faed7, sans rejeu : backend atelier-vo/b73f8b8b17b1 créé par tâche,
appel agent declare puis read_declaration exacts. Outils catalogue_vo/fiche_vo/
search_vo présents, **routes absent du manifeste livré**. Verdict
ROUGE_DECLARATION_VISITEUR_ABSENTE, arrêt avant serveur/navigateur/film.
Pas lacune runtime démontrée ni vert visiteur hérité des reçus API.

Première étape restante portée par les agents du scénario : déclarer et relire
les liaisons site local→opérations du backend et livrer l'interface visiteur.
Banc ne les fabrique pas côté juge. Ensuite seulement qualifier navigateur neuf,
recherche/filtre/fiche, valeurs indépendantes et absence de jeton administrateur.
Preuve privéePC banc-visitor-bindings-ro-20261204/verdict.json ; aucunprovider,
paiement, tunnel, service, droits changés, déploiement ou dépôt. Ticket ouvert.

### Reprise du scénario scripté visiteur — Banc

Prolonger le même parcours catalogue par le but visiteur et ses pièces ; décisions
du double explicitement scriptées. Chemin utile déclaré : découvrir le contrat
public des liaisons/vue avec le catalogue offert → lire contrat → déclarer/relire
sur backend créé → livrer interface → navigateur neuf local recherche/filtre/fiche
et prix rechargé. Aucun de ces actes ne vient du juge. Premier incrément observe
la recherche de contrat via backend_templates réellement offert après la fiche ;
si aucune déclaration de routes accessible n'en sort, arrêt documenté au premier
chaînon, sans injecter contrat interne ou recette dans le prompt. PC,0paid,droits
inchangés, ni service exposé ni dépôt. Les preuves précédentes restent figées.

### Scénario visiteur prolongé — premier rouge du harnais

[Rapport Banc19](../../banc/04-12-2026/19-scenario-visiteur-borne-du-harnais.md),
sourcef4543b9db5 :0/1/0,110,77s,validation-a8g3rcoqROUGE. But visiteur ajouté
sans recette ; branche scriptée prévue vers découverte publique du contrat.
Mais dépassement attente110s AVANT sauvegarde snapshot/state : résultat de la
recherche de contrat NONOBSERVÉ, aucune absence produit déduite. Piste source
stage61 nonterminal après step_done(false), causalité non attestée faute tours.
Premier travail restant Banc : sauvegarder état/tours avant timeout puis lire
réponse terminale, sans relever délai ni rejouer à l'aveugle. Pas de nouveau run.
Aucun serveur/navigateur/film visiteur, paiement/droits/déploiement/dépôt ; rouge18
et anciennes preuves intacts. Verdict privé banc-visitor-contract-discovery-20261204.

### Collecte prouvée puis sonde courte — Banc

[Rapport20](../../banc/04-12-2026/20-collecte-avant-nettoyage-et-sonde-routes.md) :
collecte synthétique rouge3eb68→vertbac9,1/0/0 (arrêt+timeout avantcleanup).
Une seule sonde courte4149f1a0cd,0/1/0,22,53s : nouveau rouge vérificateur
qui cherchait retourstep_done dans mauvaise portée. Transcript sauvegardé AVANT
cleanup prouve hors ligne ok:true/succeeded:false et boîte « pas fini…pas suivant ».
Aucun ended terminal affirmé, running:true àborne20s. Vrai backend_templates
query routes retourne templates:[] ; absence de candidat sur CE chemin, pas
absence universelle de doc. Pas de scénario entier rejoué, routes/site fabriqués,
serveur/film/paiement/droits/déploiement/dépôt. Rouge19 et nouveau rouge conservés,
aucun rejeu après ce dernier. offline-verdict.json sous banc-visitor-short-probe-20261204.

### Lecteur de reçus corrigé hors ligne — Banc

[Rapport21](../../banc/04-12-2026/21-correlation-hors-ligne-du-recu-terminal.md),
source21a2947302 :8/8 contrôles Pythonrc0 aprèsrouge9d78 (7OK/1erreur) et
refus intermédiaire NameError conservé. Corrélation scope transcript/manifeste,
pas, occurrence assistant et tool_call_id/outil/réponse. Mauvaisappel/outil/pas,
absence/ambiguïté/mismatch refusés. Vrai short-failed-closure retrouvé :
ok:true/succeeded:false, successful_closure:false ; ended noninféré.
Rouge natif4149/rapport20 intact ; aucune sonde/scénario relancé. Contrat visiteur
reste distinct/nonqualifié, recherche routes vide inchangée. Attend constatED
avant nouvelle sonde ;0paiement/site/service/droits/déploiement/dépôt.
Pièces banc-terminal-reader-offline-20261204/correlated-receipt.json.

### Exemple ED épinglé, reprise de découverte — Banc

Contenu bad60a46b51702d2a7059923531d9781d048205b composé : README notebook
et deux exemples inertes, aucune route activée. Sonde du vrai tour : recherche
routes→nom réellement retourné→README→appels backend_templates mentionnés dans
ce texte. Aucun chemin exemple dans le prompt. Collecte durable avantcleanup,
clôture limitée à cette inspection, pas livraison métier annoncée. Si vert,
la suite reste livraison scriptée puis visiteur local ; arrêt premierrouge.

### Exemple ED réellement découvert — livraison arrêtée à compilation

[Rapport22](../../banc/04-12-2026/22-contrat-ed-decouvert-et-refus-de-compilation-site.md).
PinEDbad60 composé ; source38aafdd281 :1/0/0,1,83s, vraie recherche routes→
notebook retourné→README→deux chemins exemples tirés du texte, reçus durables.
Inspection seule réussie, pas livraison métier. Source9be047eabb préparant
routes/vue pardeclare_set et navigateur local : compilationrc101/E0596,
shutdown mutable demandé surArcBackend dansharnais. Aucun test livraison joué,
serveur/film/premièreimage ; arrêt premierrefus,sansrejeu. Suite Banc : retrouver
propriétéunique aprèsjoin pourshutdown, sansr ouvrir/copierbase/changerdroits.
PreuvesPC banc-visitor-{ed-discovery,site-delivery}-20261204. Zéropaid/SDK,
expositionpublique,droits,dépôt,déploiement. Troisverdicts distincts conservés.

### Propriété Arc compilée ; nouveau refus Git du harnais

[Rapport23](../../banc/04-12-2026/23-possession-corrigee-et-identite-git-manquante.md),
sourcec4ae714b7f : compilation54,51s acquise, rouge9be conservé. Native0/1/0,
112,02s,validation-f6y4sxur : collecte durable avantcleanup. Premier échec réel
child declare tools/catalogue_vo.mmd→Git identité inconnue sousHOMEprivé,
rien écrit pour ce fichier. Filtre ensuite invalide, planbloqué/question et
step_donefalse accepté sans succès ; attente superviseur àborne110s inchangée.
Stage0, aucune route/vue tentée, navigateur/film nonexécutés. Suite Banc recette :
identité auteur/committer explicite au seul sousprocessus jetable, sansconfig
globale/changerisolation/droits. Pasdecorrigé/rejeu aprèscerouge. Preuves
banc-visitor-site-owned-20261204/verdict.json.0paid/exposition/déploiement/dépôt.

### Prérequis Git isolé — recette du sous-processus

Contrôle PC banc-private-home-git-identity-20261204/verdict.json : mêmeHOMEprivé,
dépôtjetable,commit sansidentitérc128 puis identité auteur/committer transmise
parquatrevariables uniquement→rc0. Commitb8209a8adff0d4b169ad19b65bb4aaeafca595f1
vérifié (deuxemailsgmail,contenuexact,arbrepropre),aucuneconfiglocale/globale
créée/copiée,aucunréseau. Script test-only scripts/banc/visitor_identity_env.sh.
Une reprise native justifiée avec cette recette, anciensrouges préservés,
collecte avantcleanup et arrêt premiernouveaurouge, sansreleverborne/droits.

### Identité Git isolée validée ; script declare_set hors contrat

[Rapport24](../../banc/04-12-2026/24-identite-isolee-et-argument-non-offert.md).
Contrôle mêmeHOMEprivé : sansidentitécommitrc128, quatrevariablespersonnelles
seules→rc0/auteur+committervérifiés,configlocale/globaleabsente. Recette1e923b2c52
repriseunefois :0/1/0,5,76s,validation-_a8do9au. Vraiscommitscatalogue réussis,
backendatelier-vo/ecc438d62573. Nouveaupremierrouge : doubleenvoiedéclare_set
backend malgré propriétéabsenteduschémaréel ; seuldeclareoffreciblesélecteur.
Rechargementrefusésurbackendtâchecode,aucunerelecturevisiteurréussie. Stop
sanscorrectif/rejeu ; suiteBanc décisionsscriptéesrespectantdeclareetordre
vue/manifeste, pasextensiondedroits. Navigateur/filmnonlancés,0paid/dépôt/pose.
Pièces banc-visitor-site-identity-20261204/verdict.json ; rougesantérieursintacts.

### Vue puis routes ciblées livrées ; usage navigateur rouge

[Rapport25](../../banc/04-12-2026/25-livraison-ciblee-et-format-visiteur.md),
source6f0d90cd49 : livraison par declare ciblé+relectures exactes acquise sur
atelier-vo/77aa2ce8b745 (vue puis manifeste, commits86e4/4f29), jugeAPI6verts.
Globalnative0/1/0,28,74s : navigateur neuflocal40561/HD5,84s, rechercheinchangée
HTTP200résultatstableauJSON ; vuescriptéeattendMarkdown→Rendu recherche inattendu.
Filtre/fiche/stockrechargénonexercés. Export/trace conservés, imagefinaleinspectée.
Secondrefusharnais nettoyage : demander parse/arret textecommeJSON ; panicmasque
UImaisreçuspréservés. Portfermé,join/shutdownuniquenonatteints. Stop sansrejeu ;
suiteBanc vueJSON+lectureHTTPtexte pourarrêt,sansdroits/routesparallèles/résultat
secours. Pièces banc-visitor-targeted-declare-20261204/verdict.json.0paid/dépôt/pose.

### Vue JSON et fermeture acquises ; prix mêmevaleur comparateurrouge

[Rapport26](../../banc/04-12-2026/26-json-visiteur-fermeture-et-comparaison-numerique.md).
236b1414d6 :contrôleJSON8/8,contrôletexte1/0/0 puis uniqueparcours0/1/0,26,19s.
Backend61ccaa25b084,livraisonoutillée/jugeAPI6verts ; navigateurrecherche→filtre
→ficheatteints HTTP200,CSVindépendantconfirme9refsfiltre etVO00001/11300€.
PremierrougecomparateurValue11300vs11300.0,égalitédécimaleoffline exacte ;
natifrouge conservé,mutation/rechargementnonjoués. FilmHD14,76s inspecté,
ficheJSONbrutlimiteUI. Arrêtréeltexte200+join+shutdownuniqueOk enpanique attestés.
Pièces banc-visitor-json-site-20261204/verdict.json. Stop sanscorrectif/rejeu ;
suiteBanccomparateurstrictnombres(nul/texte distincts),puisprixrechargé.0paid/pose/dépôt.

### Comparateur décimal vert ; mutation de contrôle invalide

[Rapport27](../../banc/04-12-2026/27-prix-decimal-et-mutation-refusee.md).
Rouge2002→vertd5c73 comparateur1/0/0,3équivalences/10négatifs+reçuréel ;
aucuneapproximation,null/texte/boolrefusés. Uniqueparcours0/1/0,63,72s :
backend102f371c40e8/API6verts,fiche11300 vérifiée. Premiernouveaurouge graphe
mutationHARNAIS : param rows list! sansdescription--, réponsevalidfalse/spec.
TransportOk≠mutationréussie ; stockpasmodifié,attente12345timeout. Requête
rechargement200 observée maispasrawfinal,aucunprixnouveauqualifié. FilmHD15,32s
inspecté et fermeturearrêt/join/shutdownuniqueOk conservés. Stop sanscorrectif/
rejeu ; suiteBancficheparam+gardesémantiquemutation,sansdroits/prixarrangés.
Pièces banc-visitor-price-reload-20261204/verdict.json.0paid/dépôt/pose.

### Garde sémantique pré-rechargement — premier refus fixture isolée

[Rapport28](../../banc/04-12-2026/28-garde-mutation-et-schema-du-controle.md).
973285red : validfalsehistoriquesous200 acceptéàtort. 80418b4e31 corrigeen-tête
rows+gardesuccèsmétier/relectureavantclic ; contrôle0/1/0,0,00s,
validation-6_gyjhu3 :fixtureisoleerefuse schemaobjet làoùPathBufattendu.
Négatifsdegar defranchisavantloadmaisaucunpositifnatifécriture/relectureprouvé.
Arrêtpremiernouveaurouge,sansrejouerconcession/navigateur/film ; ancienrouge27
intact. SuiteBancfixturecheminschema+fichier,puispositifmétieravantreprise.
Preuve banc-stock-mutation-green-20261204/verdict.json (verdictROUGE malgré
nomdossier).0stockmodifié/fournisseur/paiement/serveur/déploiement/dépôt.

### Fixture schéma fichier corrigée ; contenu minimal non déclaré

[Rapport29](../../banc/04-12-2026/29-schema-fichier-et-contenu-du-stock-isole.md).
f822969c6c,difffixtureseule : cheminVehicule.schema.json+fichier, gardeinchangée.
Contrôle0/1/0,0,00s,validation-1af8hwln : nouveaurefuschargeur «aucunchampde
contenu», avantopen/écriture/relecture. Pasdepositifmétier,pasderepriseconcession/
navigateur/film. Stop sanscorrectif/rejeu ; suiteBanccontenuisContentdansfixture
seule,sansaffaiblircontrat ni toucherconcession. Preuve
banc-stock-mutation-schema-20261204/verdict.json,anciensrougesintacts.0paid/pose/dépôt.

### Référence isContent confirmée ; contrôle bloqué sur fiche read

[Rapport30](../../banc/04-12-2026/30-iscontent-confirme-et-entete-lecture.md).
RéférencenotebookNote.text.isContenttrue relue/SHAconservé. Sourcee46a6d3edb,
diffseulref.isContenttrue dansfixture :0/1/0,0,00s,validation-r7neqh0h.
Nouveaurefuschargeurread.mmdsans%%tool:,avantopen/écriture/relecture. Aucun
navigateur/concession/filmrepris,stockinchangé. Stop sanscorrectif/rejeu ;
suiteBancficheoutilreadconformecontrat,puisréellemutation/relectureisolées.
Pièces banc-stock-mutation-content-20261204/verdict.json.0fournisseur/dépôt/pose.

### Mutation native puis fiche visiteur rechargée — témoin local vert

[Rapport31](../../banc/04-12-2026/31-stock-modifie-et-fiche-visiteur-rechargee.md),
sourcefaef9ee965 : référencequery_graphacceptée, fichescontrôleconformes ;
isolé1/0/0,0,24s(vraiesécritures/relectures100→12345), uniquevisiteur1/0/0,33,57s,
validation-qhrsxwyr. Backend7c10a93e0124,declare/relecturespropres/API6verts ;
rechercheinchangée→filtre→ficheVO00001/11300 puis mutationTESTstockjetable12345,
relecturestockindépendanteavantclic, secondGETmêmefiche12345affiché.19checks
rapprochement,HD18,12s/imagesavant-aprèsinspectées,arrêt/join/shutdownuniqueOk.
PasDeepSeek/publication/rechargementpageentière ; ancienrougesintacts,0paid/dépôt/pose.

DéfautresteBancdansvueSCRIPTÉE : liste conserve11300 alorsqueficheactualisée12345,
pasrevalidationfiltre ; critèrefuturcohérenceliste/filtreaprèsactualisationchoisie,
sansprixfabriquéUI. FicheJSONbrut/métadonnéesresteàprésenter. Ticketouvertpour
ceslimitesetautorit épublique,aucuncorrectif/rejeudecespointsdanscettepasse.
Pièces banc-visitor-stock-final-20261204/verdict.json et filmvisitor-film.

### Film accessible et juge de cohérence avant correctif

Film31 copié sansécrasementPC dans démos/2026-12-04/11-concession-scripte-recherche-filtre-fiche-prix-recharge-1080p.webm,
SHAfad745df5d9026fc321ae341dc6d68a1e30ffe560c8ece248b65982c45d8fd35,
check-ignore.git/info/exclude/démos confirmé. Aucuncodecommitédansprincipal.
Jugeavantcorrectif : reçus31conservés,référence modifiée et prix relus depuis
stock,filtreactif réel<12000 ; comparer liste/prix/fiche sansIDattenduinjecté.
Rougeofflineexigéavantmodifiervuescriptée. Source31/filmsintacts,0Vertex/exposition.

### Liste/filtre cohérents — corrigé dans la vue scriptée, films11/12 accessibles

[Rapport32](../../banc/04-12-2026/32-films-accessibles-et-liste-filtre-coherents.md).
Film31 copiéen11-scripte1080psansécrasement,SHAfad745...fd35identique/check-ignore.
Jugeavantfixae4f7surreçus31 ROUGE (liste/prixpérimés),pasdenouveaurunrouge.
Correctifb636a597cc : relecturefichepuisvraifiltrebackendavantlisterendu,
aucunprixlocalarrangé. Uniqueparcours1/0/0,47,86s/validation-tws_dmkm,
backend9624db8b1392. FicheVO00001/12345,listefiltréelt12000=VO00022/9400,
juge5/5 etrapprochementCSVensemblefiltre backend8refs corrects. CinqGET200,
fermeturesameinstanceOk. HD18,84s/imagefinaleinspectée ; copieadditionnelle12
scripte1080p/SHA dfae1c597957c45521725cd0023ed2e3c247f04aeb98be055ddf2fa190490aa8
(détails exacts rapport32),check-ignore confirmé.
Défautlistedu31corrigédanscettevue ; ticketresteouvertpourprésentation/autorité
publique/autreslimites.0Vertex/stockréel/exposition/dépôt/déploiement.
