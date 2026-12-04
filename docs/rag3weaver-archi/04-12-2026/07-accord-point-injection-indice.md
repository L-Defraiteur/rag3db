# Accord Archi/ED : point d'injection de l'indice de format

Même [ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
suite des [contrats ED](../../everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md).
Accord RO recoupé avec ED, sans second raccord, runtime, modèle/scout, test natif,
build, déploiement ou file modifiés par Archi dans cette vérification.

## Pins effectivement relus

- Récepteur Archi :7efb068cd529ebd5e8a229ee0068f06bfae85976 ; oracle seul corrigé
  3aa5b508aa74d9b440b2a2c3ee4ea045d6143944, preuves e9b86e863e.
- Producteur local ED :3bf6acd98849459e7620cc8ea1222b5a14172a0a, format_hints.rs.
- TTY documents :22cc3a4795 (contenu de cette tête relu, pas lecteurs déduits d'un nom).
  format_probe::probe_format reçoit Read+Seek avec limites ; le résultat XLSX porte
  sur les métadonnées du conteneur, pas les cellules. La bibliothèque/worker ne crée
  aucun outil autorisé et ne constitue pas un catalogue.
- Composition ED isolée propre lue :d86658789343003428d0f69c58e04014b9bfa1aa,
  branche codex/ed-arrival-hint-dev-04dec, WT PC
  /home/lucied/git_workspaces/ed/04-12-2026-arrival-hint-dev.
  Ancestries3aa+3bf+22cc vérifiées. C'est l'ancrage de préparation, pas un vert
  exécuté ni une affirmation que toute future tête de la branche est identique.

ED a confirmé dans son fil : il porte seul le hook/propagation ; réception/store/UI
restent figés, options effectives None/Function(name) pour appels initiaux et reprises ;
il prépare le témoin avant de modifier le hook/store. Le petit constructeur source
read-only éventuel sera un delta unique à relire avant correctif partagé.

## Point précis approuvé

Dans Agent::run, immédiatement avant self.llm.generate : sur7ef/d866,
agent.rs1997–2006 rafraîchit les outils, puis les derniers choix tool_choice et le
contexte sont fixés ; premier generate ligne2022 et reprise ContextOverflow ligne2065.
La couture logique approuvée est APRES ces choix, au bord de génération, avec les
GenOptions de CET appel. Même mécanisme pour l'appel initial et les reprises, pas
deux voies qui peuvent diverger. ED choisira son implémentation unique hook/wrapper
et en publiera le témoin ; aucun hook concurrent Archi n'est préparé.

Le catalogue effectif ne se réduit pas aux déclarations du backend :
run_teammate_turn prépare OutilsDuChat/imports puis Etanche (et les backends créés
de cette tâche) ; run_chat_turn ajoute MaskedTools puis StepTools, dont les outils
propres remplacent les homonymes. ChatSession.run_with ajoute CompletionTools,
ToolOutputLimit/read_result/search et ObservedTools, puis l'Agent rafraîchit.
Prendre un snapshot dans frontier_message, dans defs avant Etanche ou au seul montage
de StepTools serait trop tôt et pourrait devenir périmé après un outil.

Consommer le snapshot réellement transmis et son choix effectif : Auto/Required
ne créent aucune permission ; None interdit de proposer une action ; Function(name)
restreint l'action à ce nom et à son contrat présent. Pas de conseil pour un outil
absent, ambigu, collisionné ou dont le schéma/liaison n'est plus celui validé.
Le conseil ne crée ni outil ni droit ; la garde réelle de l'appel reste l'autorité.
Si un enfant est inclus plus tard, employer SON catalogue après selected_tools/rôle/
Offered et SON contexte d'autorité, jamais lui prêter le catalogue du parent. Cette
extension enfant n'est pas acquise par la simple lecture de la couture du pas parent.

L'indice est éphémère, reconstruit/remplacé pour l'occurrence/version et ce snapshot,
pas ajouté à l'historique persistant comme une autorisation durable. Pas d'empilement
de vieux conseils après révocation/changement de version. Aucun octet ZIP/cellule
injecté, aucun appel d'outil, recherche selon le but ou modèle/scout automatique.
Conserver Scope, capture, identité, comptage unique et gardes de génération existants.

## Réserve RO de qualification, pas second chantier Archi

Le rafraîchissement actuel conserve dans ajoutes les anciens opts.tools dont le nom
n'est pas dans frais. Il ne prouve donc pas à lui seul qu'une révocation retirera un
ancien ToolDef : une ancienne entrée pourrait rester annoncée comme ajout manuel,
alors que la garde refuse l'appel. Observation source, pas défaut causal qualifié
par un nouveau test ici. ED en a été averti pour le témoin réel Agent/wrapper :
comparer options annoncées, conseil et garde réelle sous révocation/collision et
None/Function. Ne pas masquer cette réserve par une seconde politique de droits
locale à l'indice ; conserver le premier rouge si elle se matérialise. L'accord sur
le point ne transfère aucun vert du producteur pur à son intégration.

## Source autorisée et accès sans écriture

Recevoir MIME client ou nom .xlsx ne donne pas FormatFact::XlsxContainer. L'adaptateur
hôte résout une occurrence de la tâche, vérifie scope/version puis fournit la source
autorisée à TTY et mappe seulement un résultat vérifié ; pas de disque de secours
pour une source abstraite, ni source reconstruite depuis texte lossy. ED ne réimplémente
pas la sonde. DirectRead exige liaison outil/arguments/version réellement accessible ;
un lecteur de bibliothèque22cc n'est pas describe_document offert. Sans lecteur,
découverte seulement si elle figure réellement dans le catalogue et son schéma.

Attention concrète : Store::open crée les répertoires. Il ne convient pas tel quel
à une lecture d'indice dont la source serait absente ; le conseil ne doit fabriquer
ni dossier ni occurrence au READ. Si nécessaire, ED propose un petit constructeur
read-only du MEME Store dans sa composition isolée, relu par Archi avant diff partagé.
Aucun second magasin ni deuxième accès ad hoc aux fichiers. CP reste propriétaire
de FileSource/ReadFileNode et du refus texte ; sa capacité d'octets est un raccord
séparé, sans import/hint acquis du fait des nouveaux lecteurs TTY.

## Partage de fichiers acté

| Partie | Porteur unique et limite |
|---|---|
| Hook générique au bord de génération et propagation | ED : agent.rs, chat.rs, binding dans daemon_host/chat.rs si nécessaires. Delta limité à la couture ; pas réécriture des gardes/Scope/metering ni deuxième route enfant. |
| Producteur et adaptateur hôte, témoins | ED : format_hints.rs et modules format_hint* neufs, déclaration de module minimale si nécessaire. Même catalogue que l'appel, source autorisée/versionnée. |
| Réception/workspace/stockage | Archi : daemon_host.rs config existante, ide.rs, teammate.rs réception, attachment_private_store.rs, TaskThread/bundle figés7ef. Pas de nouveau diff Archi pour ce hook. Petit helper read-only unique ED soumis à recoupement Archi, pas permission de modifier réception/politique. |
| Oracle HTTP de réception | Archi : attachment_opaque_contract_tests.rs figé3aa ; pas de rejeu pour cet accord. |
| Lecture texte et octets de FileSource | CP, avec contrat de source commune. Aucun contournement par ED/Archi. |
| Reconnaissance et lecteurs | TTY,22cc. Aucune permission d'outil inférée de la compilation de docparsers. |
| Fixtures/démo/film | Banc garde son périmètre, pas de nouveau scénario ou lancement par cet accord. |

Le runtime récepteur se compose ensemble ; jamais copier app.js isolément. Si une
composition réunit des changements UI, rebâtir canonique depuis les sources réunies.
Aucune nouvelle réservation Archi sur agent.rs/chat.rs pour un second hook. Toute
modification de réception/autorité hors de cette couture se recoordonnera avant diff.

## Reprendre

Accord documentaire sur branche cx-archi-format-hint-injection-agreement-04dec-r1,
WT PC /home/lucied/git_workspaces/archi/04-12-2026-format-hint-injection-agreement.
ED prépare sa source/témoin sur sa composition isolée ; premier rouge et qualification
restent les siens. Aucun test/build/provider ou modification de runtime chez Archi
pour cette RO. Ni F9/global/fusion/dépôt ni activation publique déduits de l'accord.
