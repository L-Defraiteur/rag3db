//! Event bus for the RAG pipeline.
//!
//! Uses `async_broadcast` for WASM-compatible async event broadcasting.
//! All events are typed via the [`Event`] enum ; un bus, plusieurs sujets
//! (`topic`), créés à la demande.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use async_broadcast::{InactiveReceiver, Receiver, Sender};
#[cfg(test)]
use async_broadcast::TryRecvError;

/// Statistics for a completed drain cycle.
#[derive(Debug, Clone)]
pub struct DrainStats {
    pub entities_prepared: usize,
    pub chunks_created: usize,
    pub embeddings_computed: usize,
    pub entities_stored: usize,
    pub relations_linked: usize,
    pub duration_ms: u64,
}

/// Typed event emitted by the RAG pipeline.
///
/// Groups events by category: pipeline progress, drain cycles,
/// search operations, errors, and entity lifecycle.
#[derive(Debug, Clone)]
pub enum Event {
    // ── Pipeline ─────────────────────────────────────────────────────────
    EntityPrepared {
        entity: String,
        uuid: String,
    },
    ChunksCreated {
        entity: String,
        uuid: String,
        count: usize,
    },
    EmbeddingStarted {
        batch_size: usize,
    },
    EmbeddingCompleted {
        batch_size: usize,
        duration_ms: u64,
    },
    EntitiesStored {
        count: usize,
    },
    RelationsLinked {
        count: usize,
    },

    // ── Drain ────────────────────────────────────────────────────────────
    DrainStarted {
        prepare: usize,
        embedding: usize,
        store: usize,
        linking: usize,
    },
    DrainCompleted {
        stats: DrainStats,
    },

    // ── Search ───────────────────────────────────────────────────────────
    SearchStarted {
        kb: String,
        query: String,
    },
    SearchCompleted {
        kb: String,
        results: usize,
        duration_ms: u64,
    },

    // ── Warning ──────────────────────────────────────────────────────────
    Warning {
        context: String,
        message: String,
    },

    // ── Error ────────────────────────────────────────────────────────────
    Error {
        context: String,
        message: String,
    },

    // ── Shutdown ───────────────────────────────────────────────────────
    ShutdownStarted {
        fts_tables: Vec<String>,
        sparse_tables: Vec<String>,
    },
    ShutdownCompleted {
        fts_closed: usize,
        fts_failed: Vec<String>,
        sparse_committed: usize,
        sparse_failed: Vec<String>,
    },

    // ── Agents, outils, nœuds ─────────────────────────────────────────────
    //
    // Le même bus que l'ingestion, fire and forget : la boucle d'un agent
    // n'attend jamais celui qui écoute. Un graphe de trace (`EventSourceNode`
    // → `TraceSinkNode`) les consomme dans sa propre boucle, et une autre
    // boucle peut en publier (`Message`) sans que l'une bloque l'autre.
    /// Un run commence : une boucle d'agent (`kind = "agent"`) ou une
    /// exécution de graphe (`kind = "graph"`). `parent` : le run sous lequel
    /// il tourne — le run de l'agent, pour le graphe d'un outil.
    RunStarted {
        run: String,
        parent: Option<String>,
        kind: String,
        name: String,
        /// Le **domaine de travail** sous lequel ce run tourne — ce que
        /// l'agent regarde, et donc ce qu'il ne regarde pas.
        ///
        /// Vide : aucun domaine déclaré. Il vit ici plutôt que sur l'identité
        /// parce qu'un même agent peut travailler ailleurs demain : le rôle se
        /// lit dans ce qu'il a fait, il ne se décrète pas sur sa personne.
        domain: String,
        /// La cellule où ce run tourne — les autres événements appartiennent
        /// à un run, donc ne la répètent pas.
        scope: Option<crate::scope::Scope>,
        /// **Ce que ce run exécute**, quand on le sait : l'outil, la réaction
        /// ou le composant déclaré dont c'est le graphe. `name` reste la liste
        /// des nœuds ; c'est par `target` qu'un dessin reconnaît son run, et
        /// demande le graphe à dessiner (la même forme que l'outil `graph`).
        /// `None` : un graphe sans nom déclaré (un sous-graphe, une recherche
        /// composée, un crochet), ou une boucle d'agent.
        target: Option<GraphTarget>,
        /// **Le rôle déclaré de l'outil** dont c'est le graphe (`role` de son
        /// attachement au manifeste : `archiviste`, …) — la page range les runs
        /// par rôle sans lire leurs noms. Rendu dans `target.role`.
        role: Option<String>,
        /// **The teammate's step this run is the turn of** (the agent page of the IDE, 21 Nov
        /// 2026): the task and the step's number, so that the page finds the current step of a
        /// task by its runs. `None` for any other run.
        step: Option<StepRef>,
    },
    /// **Ce qu'un appel a consommé** — le compteur
    /// ([`crate::meter`], [doc 08](../docs/27-aout-2026-13h01/08-le-compteur.md)).
    ///
    /// Distinct de [`Self::LlmCall`], et volontairement : celui-ci dit
    /// *comment la boucle s'est passée* — itération, raison d'arrêt,
    /// réessais — celui-là dit *ce qui a été consommé*, dans des unités qui
    /// ne sont pas toutes des jetons. Un TTS et un STT émettent le second et
    /// jamais le premier.
    ///
    /// **Des faits, jamais un prix.** Les tarifs changent ; la tarification
    /// est une table qui résout des slugs de ressource au moment de lire.
    Consumed {
        run: String,
        agent: String,
        /// Le tour qui a consommé.
        ///
        /// **Il n'est pas décoratif** : sans lui, deux appels au même modèle
        /// dans le même run produisent un événement identique au champ près —
        /// et comme `Trace` n'a pas de `hashsafe`, son uuid dérive de tous les
        /// champs : les deux faits fusionnent en une seule ligne, en silence
        /// (27 août 2026, « 18 enregistrés, 16 stockés »). Il porte aussi ce
        /// qu'on veut vraiment savoir : quel tour a coûté quoi.
        iteration: usize,
        /// Slug stable : `llm.gemini-3.5-flash`, `tts.piper.fr`.
        resource: String,
        provider: String,
        /// `(unité, quantité)`. Un appel, une ligne, plusieurs unités.
        units: Vec<(crate::meter::Unit, u64)>,
    },
    /// **L'historique a été réduit** avant un appel au modèle.
    ///
    /// Sans cet événement, une politique d'absorption jette du contexte en
    /// silence et on débogue à l'aveugle : le modèle « oublie » quelque chose
    /// et rien nulle part ne dit que c'est nous qui le lui avons retiré
    /// (doc 13 §8). Les caractères sont **gardés dans la session**, jamais
    /// perdus — `dropped` dit ce qui n'est plus dans l'invite, pas ce qui
    /// n'existe plus.
    TurnCompacted {
        run: String,
        /// Combien de résultats d'outils ont changé de forme.
        rewritten: usize,
        /// Caractères restants dans l'historique.
        kept: usize,
        /// Caractères retirés de l'historique.
        dropped: usize,
    },
    /// Le même, terminé.
    RunFinished {
        run: String,
        kind: String,
        ms: u64,
        ok: bool,
        /// Pourquoi le run s'est arrêté avant sa fin, s'il l'a été (page
        /// 12-octobre-2026-recherche/05, §2.4) : `requested`, `parent_finished`,
        /// `timeout`, `failed:<nœud>`, `deadlock`, `host_stopped`. `None` pour
        /// une fin ordinaire.
        cause: Option<String>,
        /// Qui a demandé l'arrêt, quand on le sait : un run, un appelant,
        /// `host`.
        cancelled_by: Option<String>,
    },
    /// Un appel au modèle, terminé.
    LlmCall {
        run: String,
        agent: String,
        /// **Quel modèle.** Sans lui, aucun coût n'est calculable — et c'est
        /// le genre de champ qu'on ne peut pas reconstituer après coup.
        model: String,
        iteration: usize,
        prompt_tokens: usize,
        /// La part de `prompt_tokens` servie depuis le cache du fournisseur,
        /// comprise dedans. Environ dix fois moins chère.
        cached_prompt_tokens: usize,
        /// **The provider said its cache** for this call (`Usage::cache_reported`): `false`, the 0 above is not a
        /// measure. A rate of cache counts only the calls that said it.
        cache_reported: bool,
        completion_tokens: usize,
        ms: u64,
        retries: u32,
        /// **Why each retry happened** (ticket 2026-11-09): one entry per scheduled retry,
        /// with the provider's reason (« HTTP 429 »), the wait, and whether the wait came from
        /// the provider (`Retry-After`). `retries` alone said how many, never why.
        retry_log: Vec<RetryRecord>,
        finish: String,
        tool_calls: usize,
        /// The provider's own finish reason, when it said one (23 Nov 2026).
        provider_finish: Option<String>,
        /// The thinking tokens the provider reported (they count in `max_tokens` on Vertex).
        reasoning_tokens: usize,
        /// The output limit and the thinking effort sent.
        max_tokens: usize,
        reasoning: Option<String>,
        /// **An empty reply** (no text and no tool call) says why and whether it is relaunched: `{reason, relaunch}`;
        /// null otherwise (23 Nov 2026, the views say it once, from here).
        empty: Option<serde_json::Value>,
        /// The model's context window, in tokens, as its adapter declares it; `None` when it declares none.
        context_window: Option<usize>,
        /// The tokens counted since the conversation began, this call included.
        conversation_tokens: ConversationTokens,
        /// The tokens counted since the conversation's last reduction of its context (or its beginning): what the
        /// views show beside the context.
        since_reduction: ConversationTokens,
        /// The windows the fallow summarised in the context of this call.
        folded_windows: usize,
        /// **What the provider returned, as it came** (23 Nov 2026): the text, the thinking, the tool calls with their
        /// arguments, the provider's finish, the first and last chunk's times; bounded (16 KiB of text, 8 KiB of
        /// arguments a call), each cut said.
        raw: serde_json::Value,
    },
    /// Un appel d'outil, avant exécution — les arguments **exacts**.
    ToolCallStarted {
        run: String,
        agent: String,
        call_id: String,
        tool: String,
        arguments: String,
    },
    /// Le même, terminé : résultat ou erreur (son `kind`), durée, taille.
    ToolCallFinished {
        run: String,
        agent: String,
        call_id: String,
        tool: String,
        ok: bool,
        error_kind: Option<String>,
        ms: u64,
        bytes: usize,
        /// **Un extrait du résultat** (ou du message d'erreur), borné à
        /// [`RESULT_EXCERPT_MAX`] octets et coupé à une frontière de caractère,
        /// pour le flux (la page, le terminal) ; le résultat entier se relit
        /// par la session. Absent quand l'outil ne rend rien.
        result_excerpt: Option<String>,
        /// L'extrait a été coupé.
        truncated: bool,
        /// **Ce que la page rend sous le tour** (`Turn::ui`), que le modèle ne voit pas.
        ui: Option<serde_json::Value>,
        /// Contexte du reçu, indépendant de l'extrait textuel borné.
        metadata: Option<serde_json::Value>,
    },
    /// **A turn waits** (c7 and archi, 19 November 2026): a tool call past
    /// `teammate.tool_wait_notice_s`, or the provider's backoff after a refusal. Emitted once
    /// per wait, past its threshold, never at each turn of a loop; `cause` is `tool`, `model`
    /// or `index`, `what` the tool's or the model's name, `since_ms` how long it has waited.
    Waiting {
        run: String,
        cause: String,
        what: String,
        since_ms: u64,
        /// The window announced when it is known (the provider's backoff), for « reprise dans N s ».
        wait_ms: Option<u64>,
    },
    /// **The wait is over**: only after a [`Event::Waiting`] of the same run and cause.
    Resumed {
        run: String,
        cause: String,
        waited_ms: u64,
    },
    /// Un nœud d'un graphe exécuté par le runtime — ce qui se passe *sous*
    /// un outil.
    NodeRun {
        run: String,
        node: String,
        node_type: String,
        ms: u64,
        error: Option<String>,
    },
    /// Quelqu'un a ouvert une vue inter-cellules. Publié dans la cellule de
    /// l'appelant : une surveillance qui traverse les organisations laisse
    /// une trace.
    WatchAcrossScopes {
        by: String,
    },
    /// **Un fichier a changé** sous une montre déclarée (`watches`) :
    /// `change` vaut `created`, `modified` ou `removed` ; `hash` est le
    /// blake3 du contenu (vide pour un fichier supprimé). Sujet `files`.
    FileChanged {
        watch: String,
        path: String,
        change: String,
        hash: String,
        at_ms: u64,
    },
    /// **Les composants d'interface ont changé** (`components/`, `libs.json`),
    /// vus par la montre des composants qu'ouvre l'aperçu de l'IDE :
    /// `paths` relatifs au dossier du backend ; `declarations` dit qu'une
    /// déclaration ou la table des libs a bougé (le backend se relit avant le
    /// prochain graphe). Sujet `components`.
    ComponentsChanged {
        paths: Vec<String>,
        declarations: bool,
        at_ms: u64,
    },
    /// **Une proposition de déclarations a changé** (`crate::propositions`) :
    /// `change` vaut `proposed`, `applied` ou `rejected` ; `accepted` dit si
    /// sa validation l'a acceptée. Sujet `declarations`.
    PropositionChanged {
        id: u64,
        change: String,
        paths: Vec<String>,
        accepted: bool,
        at_ms: u64,
    },
    /// **Un fragment de la sortie d'un modèle**, au fil de la génération
    /// (`TokenEvents`). Sujet `tokens`, que les réactions n'écoutent pas par
    /// défaut : un événement par jeton ne réveille personne qui ne l'a pas
    /// demandé. Aussi sur `run.<id>`. `seq` donne l'ordre.
    Token {
        run: String,
        /// Le flux d'où vient le fragment (le nom que `TokenEvents` lui donne).
        node: String,
        /// Le rang du (premier) fragment.
        seq: u64,
        text: String,
        /// Combien de fragments ce texte réunit : 1, ou un paquet
        /// (`TokenEvents.batch_ms`).
        count: u64,
    },
    /// **A piece of the model's thinking** (24 November 2026), as the provider gives its thought summaries: on
    /// `tokens` and `run.<id>`, beside the words and never among them. `iteration` is the model call of the run it
    /// belongs to; never sent back to the model, never written in the mailbox.
    Thinking { run: String, text: String, iteration: u64 },
    /// **The model's thinking of a call ended**: its words, or its call's end, follow.
    ThinkingEnd { run: String, iteration: u64 },
    /// Un message d'une boucle à une autre. Fire and forget des deux côtés :
    /// un accusé est un second message, pas un verrou.
    Message {
        /// Le run qui parle.
        run: String,
        from: String,
        to: String,
        content: String,
        /// **Le fil, quand il est dit.**
        ///
        /// Vide : le fil se dérive de la paire `(from, to)`, ce qui suffisait
        /// tant qu'on était deux. À plus de deux, la paire ne peut plus le
        /// porter — trois participants font trois paires, donc trois fils, et
        /// personne ne voit la même conversation.
        ///
        /// L'identifiant est donc **dit par celui qui parle**, pas deviné : un
        /// fil est une intention, et deux agents peuvent très bien en ouvrir
        /// deux distincts sans que rien dans leurs noms ne le laisse voir.
        conversation: String,
    },

    // ── Entity lifecycle ─────────────────────────────────────────────────
    EntityCreated {
        entity: String,
        uuid: String,
        chunks_created: usize,
    },
    /// **Ce qu'une ingestion a réellement écrit, et qui avait changé.**
    ///
    /// Posé pour la mémoire longue : une mémoire accrochée à une chose doit
    /// passer « à revoir » quand la chose **change**. La synchronisation, elle,
    /// ne sait que ce qui **manque** — or le cas courant est un fichier édité,
    /// pas un fichier disparu. `split_unchanged` connaît déjà la réponse :
    /// séparer le changé de l'inchangé est son travail. Cet événement ne
    /// calcule rien, il le dit.
    ///
    /// **Ce n'est pas la marque de session.** `marquer_les_ecritures` porte sur
    /// *tout* le lot, parce qu'une ligne inchangée a quand même été **vue** ;
    /// ici on ne porte que ce qui est descendu dans le graphe, une fois les
    /// refus de la machine à états retirés. Vu ≠ changé, et confondre les deux
    /// ferait relire des mémoires que rien n'a touchées.
    ///
    /// Émis **au succès seulement** : une ingestion qui échoue n'a rien changé.
    ///
    /// **Tous les chemins d'écriture** l'émettent depuis le 19 octobre 2026
    /// (« le catalogue dit tout ») : `change` dit lequel — `ingested`
    /// (`ingest_entities`), `created` (`create`), `updated` (le contenu a
    /// changé), `transitioned` (l'état a changé ; `from_state` et `to_state`
    /// le disent), `removed` (`delete`). Une écriture qui change le contenu
    /// **et** l'état émet `updated` puis `transitioned` : deux faits, deux
    /// annonces. Seuls les uuids réellement
    /// écrits y sont ; sous une transaction, il part au commit, jamais au
    /// rollback.
    EntitiesChanged {
        entity: String,
        uuids: Vec<String>,
        change: String,
        from_state: Option<String>,
        to_state: Option<String>,
        /// L'instant d'émission, en millisecondes UTC.
        at_ms: u64,
        /// Le run qui a écrit, quand il est connu.
        run: Option<String>,
    },
    /// **Des liens posés ou retirés** (19 octobre 2026) : l'état net du lot,
    /// deux listes séparées. `added` ne porte que des paires **neuves** (une
    /// paire reposée n'y est pas), `removed` que des paires qui existaient ;
    /// une paire liée puis déliée, ou déliée puis reposée, dans la même
    /// fenêtre (un drain, une transaction, la ré-indexation d'un fichier) n'y
    /// paraît pas — un fichier ré-indexé sans changement ne publie rien. Au
    /// plus [`Event::PAIRES_PAR_EVENEMENT_PAR_DEFAUT`] paires par liste (réglable) ; `count` dit le
    /// total des deux et `truncated` qu'il en manque (une indexation de code en
    /// pose des centaines de milliers : les relire par la base). Tronquées, les
    /// listes ne se fondent qu'en ce qu'elles montrent : `count` est alors un
    /// majorant.
    RelationsChanged {
        relation: String,
        from_entity: String,
        to_entity: String,
        added: Vec<(String, String)>,
        removed: Vec<(String, String)>,
        count: usize,
        truncated: bool,
        at_ms: u64,
        run: Option<String>,
    },
    EntityUpdated {
        entity: String,
        uuid: String,
        reembedded: bool,
        chunks_created: usize,
        chunks_deleted: usize,
    },
    EntityDeleted {
        entity: String,
        uuid: String,
        chunks_deleted: usize,
    },
    /// **A declared schedule's execution failed** (2 December 2026, [`crate::schedules`]): its name, the account of a
    /// declination per account (none today), the instant the occurrence was planned for (RFC 3339, UTC) and the error.
    /// Published on `schedules`, where a declared reaction can answer it.
    ScheduleFailed {
        name: String,
        account: Option<String>,
        scheduled_for: String,
        error: String,
    },
}

impl Event {
    /// Le plafond de paires par liste d'un [`Event::RelationsChanged`], par
    /// défaut : la charge d'une annonce reste bornée (le bus la garde, et
    /// `/ide/flux` la relaie à chaque page ouverte). Une indexation de code en
    /// annonce un million : au-delà, le compte exact et `truncated`, et l'abonné
    /// qui a besoin de tout relit le catalogue. Réglable par catalogue
    /// ([`crate::Catalog::set_paires_par_evenement`]) ou par
    /// `RAG3WEAVER_PAIRES_PAR_EVENEMENT` (c7, 19 octobre 2026).
    pub const PAIRES_PAR_EVENEMENT_PAR_DEFAUT: usize = 1_000;

    /// Le plafond par défaut, ou celui de `RAG3WEAVER_PAIRES_PAR_EVENEMENT`.
    pub fn paires_par_evenement_par_defaut() -> usize {
        std::env::var("RAG3WEAVER_PAIRES_PAR_EVENEMENT")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|n: &usize| *n > 0)
            .unwrap_or(Self::PAIRES_PAR_EVENEMENT_PAR_DEFAUT)
    }

    /// Un [`Event::EntitiesChanged`] maintenant, hors run.
    pub fn entites_changees(entity: &str, uuids: Vec<String>, change: &str) -> Self {
        Self::EntitiesChanged {
            entity: entity.to_string(),
            uuids,
            change: change.to_string(),
            from_state: None,
            to_state: None,
            at_ms: maintenant_ms(),
            run: None,
        }
    }
}

impl Event {
    /// Un [`Event::RelationsChanged`] en état net : une paire présente dans
    /// les deux listes s'annule, chaque liste est bornée. `None` quand rien ne
    /// reste à dire. Les totaux comptent aussi les paires au-delà du plafond.
    #[allow(clippy::too_many_arguments)]
    pub fn relations_changees(
        relation: &str,
        from_entity: &str,
        to_entity: &str,
        added: std::collections::BTreeSet<(String, String)>,
        added_total: usize,
        removed: std::collections::BTreeSet<(String, String)>,
        removed_total: usize,
        tronquees: bool,
        plafond: usize,
    ) -> Option<Self> {
        let annulees: std::collections::BTreeSet<(String, String)> = added.intersection(&removed).cloned().collect();
        let added: Vec<(String, String)> = added.difference(&annulees).cloned().collect();
        let removed: Vec<(String, String)> = removed.difference(&annulees).cloned().collect();
        let count = (added_total.max(added.len() + annulees.len()) + removed_total.max(removed.len() + annulees.len()))
            .saturating_sub(2 * annulees.len());
        if count == 0 {
            return None;
        }
        let truncated = tronquees
            || added.len() > plafond
            || removed.len() > plafond
            || count > added.len() + removed.len();
        Some(Self::RelationsChanged {
            relation: relation.to_string(),
            from_entity: from_entity.to_string(),
            to_entity: to_entity.to_string(),
            added: added.into_iter().take(plafond).collect(),
            removed: removed.into_iter().take(plafond).collect(),
            count,
            truncated,
            at_ms: maintenant_ms(),
            run: None,
        })
    }

    /// **Fondre l'annonce suivante d'une même relation dans celle-ci**, en
    /// état net (retenues sous une transaction ou une fenêtre). Rend
    /// `Err(suivant)` si les deux ne se fondent pas ; `Ok(false)` si rien ne
    /// reste (l'appelant retire alors l'annonce).
    pub fn fondre_relations(&mut self, suivant: Self, plafond: usize) -> Result<bool, Self> {
        let (
            Self::RelationsChanged { relation, from_entity, to_entity, added, removed, count, truncated, run, .. },
            Self::RelationsChanged { relation: r2, added: a2, removed: d2, count: c2, truncated: t2, run: run2, .. },
        ) = (&*self, &suivant)
        else {
            return Err(suivant);
        };
        if relation != r2 {
            return Err(suivant);
        }
        let a1: std::collections::BTreeSet<_> = added.iter().cloned().collect();
        let d1: std::collections::BTreeSet<_> = removed.iter().cloned().collect();
        let a2s: std::collections::BTreeSet<_> = a2.iter().cloned().collect();
        let d2s: std::collections::BTreeSet<_> = d2.iter().cloned().collect();
        // Posée puis retirée, ou retirée puis reposée : rien.
        let annulees: std::collections::BTreeSet<_> = a1.intersection(&d2s).chain(d1.intersection(&a2s)).cloned().collect();
        let ajoutees: std::collections::BTreeSet<_> = a1.union(&a2s).filter(|p| !annulees.contains(*p)).cloned().collect();
        let retirees: std::collections::BTreeSet<_> = d1.union(&d2s).filter(|p| !annulees.contains(*p)).cloned().collect();
        let total = (count + c2).saturating_sub(2 * annulees.len());
        let run = run2.clone().or_else(|| run.clone());
        let tronquees = *truncated || *t2;
        let fondu = Self::relations_changees(relation, from_entity, to_entity, ajoutees, 0, retirees, 0, tronquees, plafond).map(|mut e| {
            if let Self::RelationsChanged { added, removed, count, truncated, run: r, .. } = &mut e {
                *count = total.max(*count);
                *truncated = *truncated || *count > added.len() + removed.len();
                *r = run.clone();
            }
            e
        });
        match fondu {
            Some(e) => {
                *self = e;
                Ok(true)
            }
            // Les listes visibles s'annulent, mais des paires tronquées restent.
            None if total > 0 && tronquees => {
                if let Self::RelationsChanged { added, removed, count, truncated, at_ms, run: r, .. } = self {
                    added.clear();
                    removed.clear();
                    *count = total;
                    *truncated = true;
                    *at_ms = maintenant_ms();
                    *r = run;
                }
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

thread_local! {
    static RUN_DU_FIL: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// **Le run du nœud qui s'exécute sur ce fil** (« le catalogue dit tout »,
/// réserve de c7 du 19 octobre) : posé par le runtime autour de chaque nœud
/// synchrone, lu par le catalogue quand il publie une écriture. Un drain
/// imbriqué rend la main au fil du nœud avant que le catalogue publie : c'est
/// donc le run de l'outil, de la réaction ou du composant qui a écrit, celui
/// de son `RunStarted`. `None` hors run.
///
/// **Borne** : un nœud qui a son propre `execute_async` n'est pas enveloppé
/// (il peut rendre la main entre deux `await`, et un autre nœud prendre le
/// fil) ; ses écritures portent `run: None`. Aucun nœud d'écriture ne l'est
/// aujourd'hui.
pub fn run_du_fil() -> Option<String> {
    RUN_DU_FIL.with(|r| r.borrow().clone())
}

/// `f` sous le run `run` (vide : hors run), l'ancien rendu au retour, même
/// sur une panique.
pub fn pendant_le_run<R>(run: &str, f: impl FnOnce() -> R) -> R {
    struct Rendre(Option<String>);
    impl Drop for Rendre {
        fn drop(&mut self) {
            let ancien = self.0.take();
            RUN_DU_FIL.with(|r| *r.borrow_mut() = ancien);
        }
    }
    let nouveau = (!run.is_empty()).then(|| run.to_string());
    let _rendre = Rendre(RUN_DU_FIL.with(|r| std::mem::replace(&mut *r.borrow_mut(), nouveau)));
    f()
}

impl Event {
    /// Le run d'une écriture, posé s'il manque (les autres variantes n'en
    /// portent pas).
    pub fn poser_le_run_s_il_manque(&mut self, run: Option<String>) {
        if let Self::EntitiesChanged { run: r @ None, .. } | Self::RelationsChanged { run: r @ None, .. } = self {
            *r = run;
        }
    }
}

/// L'instant présent, en millisecondes UTC.
pub fn maintenant_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// L'ancien nom, conservé : l'enum s'appelait ainsi quand seul le
/// catalogue publiait. Les sujets (`topic`) disent aujourd'hui d'où vient
/// chaque événement.
pub type CatalogEvent = Event;

/// **Tokens counted over a conversation**: sent (`input`, the cached part included), received (`output`), and the
/// cached part of what was sent (23 Nov 2026).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConversationTokens {
    pub input: usize,
    pub output: usize,
    pub cached: usize,
}

impl ConversationTokens {
    /// These tokens and one call's.
    pub fn plus(self, usage: &crate::llm::Usage) -> Self {
        Self { input: self.input + usage.prompt_tokens, output: self.output + usage.completion_tokens, cached: self.cached + usage.cached_prompt_tokens }
    }
}

/// One scheduled retry of a model call, as kept in [`Event::LlmCall`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RetryRecord {
    /// The provider's reason, for a human (`"HTTP 429"`, a transport message).
    pub reason: String,
    /// The full wait before the retry, in milliseconds.
    pub wait_ms: u64,
    /// True when the wait came from the provider (`Retry-After`) rather than our backoff.
    pub from_server: bool,
}

impl Event {
    /// Le sujet où cet événement se publie par défaut — d'après ce qu'il
    /// est, pas d'après qui l'émet. [`EventBus::emit`] s'en sert ;
    /// [`EventBus::emit_on`] permet d'en choisir un autre.
    pub fn topic(&self) -> &'static str {
        match self {
            Self::RunStarted { kind, .. } | Self::RunFinished { kind, .. } => {
                if kind == "agent" { topic::AGENT } else { topic::DATAFLOW }
            }
            Self::SearchStarted { .. } | Self::SearchCompleted { .. } => topic::SEARCH,
            Self::LlmCall { .. } | Self::ToolCallStarted { .. } | Self::ToolCallFinished { .. } => topic::AGENT,
            Self::Waiting { .. } | Self::Resumed { .. } => topic::AGENT,
            Self::TurnCompacted { .. } | Self::Consumed { .. } => topic::AGENT,
            Self::EntitiesChanged { .. } => topic::CATALOG,
            Self::NodeRun { .. } => topic::DATAFLOW,
            Self::Message { .. } => topic::MESSAGES,
            Self::FileChanged { .. } => topic::FILES,
            Self::ComponentsChanged { .. } => topic::COMPONENTS,
            Self::PropositionChanged { .. } => topic::DECLARATIONS,
            Self::ScheduleFailed { .. } => topic::SCHEDULES,
            Self::Token { .. } | Self::Thinking { .. } | Self::ThinkingEnd { .. } => topic::TOKENS,
            _ => topic::CATALOG,
        }
    }

    /// Le run auquel l'événement appartient, s'il en a un : il est aussi
    /// publié sur `run.<id>`.
    pub fn run(&self) -> Option<&str> {
        match self {
            Self::RunStarted { run, .. }
            | Self::RunFinished { run, .. }
            | Self::LlmCall { run, .. }
            | Self::ToolCallStarted { run, .. }
            | Self::ToolCallFinished { run, .. }
            | Self::Waiting { run, .. }
            | Self::Resumed { run, .. }
            | Self::TurnCompacted { run, .. }
            | Self::Consumed { run, .. }
            | Self::NodeRun { run, .. }
            | Self::Token { run, .. }
            | Self::Thinking { run, .. }
            | Self::ThinkingEnd { run, .. }
            | Self::Message { run, .. } => Some(run),
            Self::EntitiesChanged { run: Some(run), .. } | Self::RelationsChanged { run: Some(run), .. } => Some(run),
            _ => None,
        }
    }

    /// Le nom de la variante — la « sorte » d'un événement, sans lister.
    pub fn kind(&self) -> String {
        let debug = format!("{self:?}");
        debug
            .split(|c: char| c == ' ' || c == '{' || c == '(')
            .next()
            .unwrap_or("Event")
            .to_string()
    }

    /// Une forme JSON plate, pour un port de graphe ou une entité `Trace`.
    /// Les événements d'agent ont leurs champs ; les autres, leur `Debug`.
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::RunStarted { run, parent, kind, name, domain, scope, target, role, step } => json!({
                "kind": "RunStarted", "run": run, "parent": parent, "run_kind": kind, "name": name,
                "step": step.as_ref().map(|s| json!({ "task": s.task, "number": s.number })),
                "domain": domain, "target": target.as_ref().map(|t| {
                    let mut v = t.to_json();
                    if let (Some(r), Some(o)) = (role, v.as_object_mut()) {
                        o.insert("role".into(), json!(r));
                    }
                    v
                }),
                "org": scope.as_ref().map(|s| s.org.clone()),
                "project": scope.as_ref().map(|s| s.project.clone()),
            }),
            Self::RunFinished { run, kind, ms, ok, cause, cancelled_by } => {
                let mut v = json!({
                    "kind": "RunFinished", "run": run, "run_kind": kind, "ms": ms, "ok": ok,
                });
                if let Some(cause) = cause {
                    v["cause"] = json!(cause);
                }
                if let Some(by) = cancelled_by {
                    v["cancelled_by"] = json!(by);
                }
                v
            }
            Self::Consumed { run, agent, iteration, resource, provider, units } => json!({
                "kind": "Consumed", "run": run, "agent": agent, "iteration": iteration,
                "resource": resource, "provider": provider,
                "units": units.iter().map(|(u, n)| json!({ "unit": u.as_str(), "amount": n }))
                    .collect::<Vec<_>>(),
            }),
            Self::EntitiesChanged { entity, uuids, change, from_state, to_state, at_ms, run } => {
                let mut v = json!({
                    "kind": "EntitiesChanged", "entity": entity, "uuids": uuids,
                    "count": uuids.len(), "change": change, "at_ms": at_ms, "run": run,
                });
                if let Some(s) = from_state {
                    v["from_state"] = json!(s);
                }
                if let Some(s) = to_state {
                    v["to_state"] = json!(s);
                }
                v
            }
            Self::RelationsChanged { relation, from_entity, to_entity, added, removed, count, truncated, at_ms, run } => json!({
                "kind": "RelationsChanged", "relation": relation, "from_entity": from_entity, "to_entity": to_entity,
                "added": added.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
                "removed": removed.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
                "count": count, "truncated": truncated, "at_ms": at_ms, "run": run,
            }),
            Self::EntityUpdated { entity, uuid, reembedded, chunks_created, chunks_deleted } => json!({
                "kind": "EntityUpdated", "entity": entity, "uuid": uuid, "uuids": [uuid],
                "reembedded": reembedded, "chunks_created": chunks_created, "chunks_deleted": chunks_deleted,
            }),
            Self::EntityDeleted { entity, uuid, chunks_deleted } => json!({
                "kind": "EntityDeleted", "entity": entity, "uuid": uuid, "uuids": [uuid],
                "chunks_deleted": chunks_deleted,
            }),
            Self::TurnCompacted { run, rewritten, kept, dropped } => json!({
                "kind": "TurnCompacted", "run": run, "rewritten": rewritten,
                "kept": kept, "dropped": dropped,
            }),
            Self::LlmCall { run, agent, model, iteration, prompt_tokens, cached_prompt_tokens, cache_reported, completion_tokens, ms, retries, retry_log, finish, tool_calls, provider_finish, reasoning_tokens, max_tokens, reasoning, empty, context_window, conversation_tokens, since_reduction, folded_windows, raw } => json!({
                "provider_finish": provider_finish, "reasoning_tokens": reasoning_tokens, "max_tokens": max_tokens, "reasoning": reasoning, "empty": empty,
                "context_window": context_window, "conversation_tokens": conversation_tokens, "since_reduction": since_reduction, "folded_windows": folded_windows, "raw": raw,
                "kind": "LlmCall", "run": run, "agent": agent, "model": model, "iteration": iteration,
                "prompt_tokens": prompt_tokens, "cached_prompt_tokens": cached_prompt_tokens, "cache_reported": cache_reported,
                "completion_tokens": completion_tokens,
                "tokens": prompt_tokens + completion_tokens, "ms": ms, "retries": retries,
                "retry_log": retry_log,
                "finish": finish, "tool_calls": tool_calls,
            }),
            Self::ToolCallStarted { run, agent, call_id, tool, arguments } => json!({
                "kind": "ToolCallStarted", "run": run, "agent": agent, "call_id": call_id, "tool": tool, "arguments": arguments,
            }),
            Self::Waiting { run, cause, what, since_ms, wait_ms } => {
                let mut v = json!({ "kind": "Waiting", "run": run, "cause": cause, "what": what, "since_ms": since_ms });
                if let Some(ms) = wait_ms {
                    v["wait_ms"] = json!(ms);
                }
                v
            }
            Self::Resumed { run, cause, waited_ms } => json!({ "kind": "Resumed", "run": run, "cause": cause, "waited_ms": waited_ms }),
            Self::ToolCallFinished { run, agent, call_id, tool, ok, error_kind, ms, bytes, result_excerpt, truncated, ui, metadata } => {
                let mut v = json!({
                    "kind": "ToolCallFinished", "run": run, "agent": agent, "call_id": call_id, "tool": tool,
                    "ok": ok, "error_kind": error_kind, "ms": ms, "bytes": bytes,
                });
                if let Some(e) = result_excerpt {
                    v["result_excerpt"] = json!(e);
                    if *truncated {
                        v["truncated"] = json!(true);
                    }
                }
                if let Some(u) = ui {
                    v["ui"] = u.clone();
                }
                if let Some(m) = metadata {
                    v["metadata"] = m.clone();
                }
                v
            }
            Self::NodeRun { run, node, node_type, ms, error } => json!({
                "kind": "NodeRun", "run": run, "node": node, "node_type": node_type, "ms": ms, "ok": error.is_none(), "error": error,
            }),
            Self::WatchAcrossScopes { by } => json!({ "kind": "WatchAcrossScopes", "by": by }),
            Self::Message { run, from, to, content, conversation } => json!({
                "kind": "Message", "run": run, "from": from, "to": to, "content": content,
                "conversation": conversation,
            }),
            Self::FileChanged { watch, path, change, hash, at_ms } => json!({
                "kind": "FileChanged", "watch": watch, "path": path, "change": change,
                "hash": hash, "at_ms": at_ms,
            }),
            // Le format des jetons d'une conversation (`ChatSink`), plus le
            // run, le flux et le rang : une interface lit l'un comme l'autre.
            Self::PropositionChanged { id, change, paths, accepted, at_ms } => json!({
                "kind": "PropositionChanged", "id": id, "change": change, "paths": paths, "accepted": accepted, "at_ms": at_ms,
            }),
            Self::ScheduleFailed { name, account, scheduled_for, error } => json!({
                "kind": "ScheduleFailed", "name": name, "account": account, "scheduled_for": scheduled_for, "error": error,
            }),
            Self::ComponentsChanged { paths, declarations, at_ms } => json!({
                "kind": "ComponentsChanged", "paths": paths, "declarations": declarations, "at_ms": at_ms,
            }),
            Self::Token { run, node, seq, text, count } => json!({
                "kind": "Token", "event": "token", "run": run, "node": node, "seq": seq, "text": text,
                "count": count,
            }),
            Self::Thinking { run, text, iteration } => json!({ "kind": "Thinking", "run": run, "text": text, "iteration": iteration }),
            Self::ThinkingEnd { run, iteration } => json!({ "kind": "ThinkingEnd", "run": run, "iteration": iteration }),
            other => json!({ "kind": other.kind(), "detail": format!("{other:?}") }),
        }
    }
}

/// Les sujets fournis. Un sujet est un nom ; `EventBus::topic(nom)` en crée
/// un autre à la demande.
pub mod topic {
    /// Ingestion, drain, cycle de vie des entités, erreurs, arrêt.
    pub const CATALOG: &str = "catalog";
    /// `SearchStarted` / `SearchCompleted`.
    pub const SEARCH: &str = "search";
    /// Appels au modèle et appels d'outils d'un agent.
    pub const AGENT: &str = "agent";
    /// Les nœuds exécutés par le runtime.
    pub const DATAFLOW: &str = "dataflow";
    /// Messages d'une boucle à une autre.
    pub const MESSAGES: &str = "messages";
    /// Les fichiers changés sous une montre (`watches`).
    pub const FILES: &str = "files";
    /// Les fragments d'un modèle, au fil de la génération (`TokenEvents`).
    pub const TOKENS: &str = "tokens";
    /// Les composants d'interface d'un backend, changés sur le disque.
    pub const COMPONENTS: &str = "components";
    /// Les runs des réactions (`RunStarted`, `NodeRun`, `RunFinished`) :
    /// **aucune réaction ne peut l'écouter** — le chargement refuse
    /// `%% on: reactions`, ce qui rend impossible par construction qu'une
    /// réaction se relance sur ses propres runs.
    pub const REACTIONS: &str = "reactions";
    /// Les propositions de déclarations : proposées, appliquées, rejetées.
    pub const DECLARATIONS: &str = "declarations";
    /// The failures of the declared schedules (`ScheduleFailed`).
    pub const SCHEDULES: &str = "schedules";
}

/// The teammate's step a run is the turn of: its task and its number.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StepRef {
    pub task: String,
    pub number: usize,
}

/// **Ce dont un graphe est le graphe** : un outil, une réaction, un composant
/// déclarés. Il dit ce qu'exécute un run (`RunStarted.target`) et ce dont on
/// demande le dessin (l'outil `graph`, la route `/ide/graphe`) : une seule
/// forme JSON pour les deux, `{"tool": nom}`, `{"reaction": nom}` ou
/// `{"component": nom}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphTarget {
    Tool(String),
    Reaction(String),
    Component(String),
}

impl GraphTarget {
    /// Depuis des arguments `{tool | reaction | component}` : exactement un.
    pub fn from_args(args: &serde_json::Value) -> Result<Self, String> {
        let donnes: Vec<(&str, &str)> = ["tool", "reaction", "component"]
            .iter()
            .filter_map(|k| args.get(*k).and_then(serde_json::Value::as_str).map(|v| (*k, v)))
            .collect();
        match donnes.as_slice() {
            [("tool", v)] => Ok(Self::Tool(v.to_string())),
            [("reaction", v)] => Ok(Self::Reaction(v.to_string())),
            [("component", v)] => Ok(Self::Component(v.to_string())),
            _ => Err("graph : donnez exactement un de tool, reaction, component".to_string()),
        }
    }

    /// `{"tool": nom}`, `{"reaction": nom}` ou `{"component": nom}`.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Self::Tool(n) => serde_json::json!({ "tool": n }),
            Self::Reaction(n) => serde_json::json!({ "reaction": n }),
            Self::Component(n) => serde_json::json!({ "component": n }),
        }
    }
}

/// Le service qui nomme un run (`"run_target"`) : posé par qui lance le
/// graphe d'un outil ou d'une réaction, **pour ce run-là**. Un sous-graphe,
/// un graphe lancé ou un graphe de port héritent des services mais ont leur
/// propre id : ils ne s'annoncent pas sous le nom de leur parent.
#[derive(Debug, Clone)]
pub struct RunTarget {
    pub run: String,
    pub target: GraphTarget,
    /// Le rôle déclaré de l'outil (`ToolAttachment.role`), relayé dans
    /// `RunStarted`.
    pub role: Option<String>,
}

/// La borne d'un extrait de résultat dans `ToolCallFinished` : 4 Kio.
pub const RESULT_EXCERPT_MAX: usize = 4096;

/// **L'extrait d'un résultat** : le texte entier s'il tient dans
/// [`RESULT_EXCERPT_MAX`] octets, sinon son début coupé à une frontière de
/// caractère, et `true`. `None` pour un texte vide (l'outil n'a rien rendu).
pub fn result_excerpt(text: &str) -> (Option<String>, bool) {
    if text.is_empty() {
        return (None, false);
    }
    if text.len() <= RESULT_EXCERPT_MAX {
        return (Some(text.to_string()), false);
    }
    let mut end = RESULT_EXCERPT_MAX;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (Some(text[..end].to_string()), true)
}

/// La clé du service [`RunTarget`].
pub const RUN_TARGET_SERVICE: &str = "run_target";

/// Le sujet d'un run : `run.<id>`.
pub fn run_topic(run: &str) -> String {
    format!("run.{run}")
}

/// La boîte d'un run : `run.<id>.inbox` — là où on lui parle.
pub fn inbox_topic(run: &str) -> String {
    format!("run.{run}.inbox")
}

/// Un identifiant de run : `<préfixe>-<horodatage hex>-<compteur>`. Unique
/// dans un processus sans `getrandom` (wasm) ; le préfixe dit la sorte
/// (`agent`, `graph`).
pub fn new_run_id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    format!("{prefix}-{ms:x}-{n}")
}

/// Une vue inter-cellules : elle nomme les sujets **en entier**
/// (`org/project/sujet`) et ne peut rien émettre. Obtenue par
/// [`EventBus::across_scopes`], qui l'audite.
pub struct AllScopes {
    inner: Arc<BusInner>,
}

impl AllScopes {
    /// Tous les sujets de toutes les cellules, triés, préfixe compris.
    pub fn topics(&self) -> Vec<String> {
        let mut v: Vec<String> = self.inner.channels.read().unwrap().keys().cloned().collect();
        v.sort();
        v
    }

    /// Un récepteur sur un sujet nommé en entier. `None` si ce sujet
    /// n'existe pas encore — on n'en crée pas depuis ici.
    pub fn subscribe_full(&self, full_topic: &str) -> Option<Receiver<Event>> {
        self.inner
            .channels
            .read()
            .unwrap()
            .get(full_topic)
            .map(|ch| ch.inactive.activate_cloned())
    }
}

struct Channel {
    sender: Sender<Event>,
    inactive: InactiveReceiver<Event>,
}

/// Le bus : **un** objet, **plusieurs sujets**, chacun son canal et son
/// tampon, créés à la demande.
///
/// Fire and forget des deux côtés : `emit` ne bloque jamais (tampon plein →
/// le plus ancien est écarté, et un récepteur le saura par
/// `TryRecvError::Overflowed`), et un sujet sans abonné jette tout. Un
/// consommateur choisit ses sujets — c'est ce qui empêche l'écho : le graphe
/// de trace lit `agent` et `dataflow`, écrit dans le catalogue, qui publie
/// sur `catalog`, que personne dans cette boucle n'écoute.
///
/// Les **curseurs** ([`Self::cursor`]) sont des récepteurs nommés que le bus
/// garde : un nœud construit plus tard (`EventSourceNode`) retrouve par son
/// nom un récepteur ouvert plus tôt, et ne rate pas ce qui s'est passé
/// entre-temps. Un curseur ne voit que ce qui est publié **après** sa
/// création — l'ouvrir avant ce qu'on veut observer.
#[derive(Clone)]
pub struct EventBus {
    inner: Arc<BusInner>,
    /// La cellule de **cette poignée**. Elle préfixe tout sujet, à l'émission
    /// comme à l'abonnement : c'est ce qui rend une fuite inexprimable
    /// plutôt qu'évitable. Voir [`Self::in_scope`].
    scope: crate::scope::Scope,
}

struct BusInner {
    capacity: usize,
    channels: RwLock<HashMap<String, Channel>>,
    cursors: Mutex<HashMap<String, Arc<Mutex<Receiver<Event>>>>>,
}

impl EventBus {
    /// Un bus dont chaque sujet aura `capacity` événements de tampon.
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(BusInner {
                capacity: capacity.max(1),
                channels: RwLock::new(HashMap::new()),
                cursors: Mutex::new(HashMap::new()),
            }),
            scope: crate::scope::Scope::default(),
        }
    }

    /// La même bourse d'événements, **vue depuis une cellule**.
    ///
    /// Un abonnement ouvert ici ne peut pas nommer une autre cellule : le
    /// sujet réel est `org/project/<sujet>`, et il n'y a pas de syntaxe pour
    /// en sortir. Un filtre par défaut s'oublie ; un espace de noms, non.
    /// Pour la supervision, [`Self::across_scopes`], qui se demande et
    /// s'audite.
    pub fn in_scope(&self, scope: &crate::scope::Scope) -> Self {
        Self { inner: self.inner.clone(), scope: scope.clone() }
    }

    /// La cellule de cette poignée.
    pub fn scope(&self) -> &crate::scope::Scope {
        &self.scope
    }

    /// Le sujet réel : `org/project/<sujet>`.
    fn full(&self, topic: &str) -> String {
        format!("{}/{}/{}", self.scope.org, self.scope.project, topic)
    }

    /// Une vue **inter-cellules**, pour une console d'exploitation — jamais
    /// pour un graphe ordinaire. L'ouverture publie un `WatchAcrossScopes`
    /// dans la cellule de l'appelant : une surveillance qui traverse les
    /// organisations doit laisser une trace.
    pub fn across_scopes(&self, by: &str) -> AllScopes {
        self.emit(Event::WatchAcrossScopes { by: by.to_string() });
        AllScopes { inner: self.inner.clone() }
    }

    /// Le même bus, partagé. (Équivalent de `clone` ; conservé pour les
    /// appelants existants.)
    pub fn shared(&self) -> Self {
        self.clone()
    }

    fn with_channel<T>(&self, topic: &str, f: impl FnOnce(&Channel) -> T) -> T {
        if let Some(ch) = self.inner.channels.read().unwrap().get(topic) {
            return f(ch);
        }
        let mut channels = self.inner.channels.write().unwrap();
        let ch = channels.entry(topic.to_string()).or_insert_with(|| {
            let (mut sender, receiver) = async_broadcast::broadcast(self.inner.capacity);
            sender.set_overflow(true);
            Channel { sender, inactive: receiver.deactivate() }
        });
        f(ch)
    }

    /// Crée le sujet s'il n'existe pas ; rend son nom. Utile pour déclarer.
    pub fn topic(&self, name: &str) -> String {
        self.with_channel(&self.full(name), |_| ());
        name.to_string()
    }

    /// Les sujets existants **de cette cellule**, triés, sans le préfixe.
    pub fn topics(&self) -> Vec<String> {
        let prefix = self.full("");
        let mut v: Vec<String> = self
            .inner
            .channels
            .read()
            .unwrap()
            .keys()
            .filter_map(|k| k.strip_prefix(&prefix).map(str::to_string))
            .collect();
        v.sort();
        v
    }

    /// Un récepteur sur un sujet : ne verra que ce qui suit.
    pub fn subscribe(&self, topic: &str) -> Receiver<Event> {
        self.with_channel(&self.full(topic), |ch| ch.inactive.activate_cloned())
    }

    /// Un récepteur **nommé et gardé** par le bus sur un sujet — créé au
    /// premier appel, rendu tel quel ensuite. `EventSourceNode` s'en sert.
    pub fn cursor(&self, topic: &str, name: &str) -> Arc<Mutex<Receiver<Event>>> {
        let key = format!("{}@{name}", self.full(topic));
        let mut cursors = self.inner.cursors.lock().unwrap();
        cursors
            .entry(key)
            .or_insert_with(|| Arc::new(Mutex::new(self.subscribe(topic))))
            .clone()
    }

    /// Oublie un curseur : ses événements en attente sont perdus.
    pub fn drop_cursor(&self, topic: &str, name: &str) {
        self.inner.cursors.lock().unwrap().remove(&format!("{}@{name}", self.full(topic)));
    }

    /// Publie sur le sujet par défaut de l'événement ([`Event::topic`]) —
    /// et, s'il appartient à un run, sur `run.<id>` aussi : qui observe tout
    /// et qui n'observe qu'un run lisent le même bus.
    /// Ne bloque jamais ; sans abonné, l'événement est écarté.
    pub fn emit(&self, event: Event) {
        if let Some(run) = event.run() {
            self.emit_on(&run_topic(run), event.clone());
        }
        let topic = event.topic();
        self.emit_on(topic, event);
    }

    /// Parle à un run **de la même cellule** : il n'y a pas de syntaxe pour
    /// nommer la boîte d'une autre organisation, donc pas de message qui la
    /// traverse.
    ///
    /// Le message part sur sa boîte (`run.<to>.inbox`) et,
    /// par [`Self::emit`], sur `messages` et `run.<run>`. Fire and forget.
    pub fn send_message(&self, run: &str, from: &str, to: &str, content: &str) {
        self.send_in(run, from, to, content, "");
    }

    /// Le même, **dans un fil nommé**.
    ///
    /// C'est ce qui permet à plus de deux de se parler : sans identifiant dit,
    /// le fil se dérive de la paire, et trois participants produisent trois
    /// conversations distinctes dont aucune ne contient tout le monde.
    pub fn send_in(&self, run: &str, from: &str, to: &str, content: &str, conversation: &str) {
        let event = Event::Message {
            run: run.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            content: content.to_string(),
            conversation: conversation.to_string(),
        };
        self.emit_on(&inbox_topic(to), event.clone());
        self.emit(event);
    }

    /// **Poser quelque chose dans un fil**, pour tous ceux qui y sont.
    ///
    /// La liste des destinataires est donnée par l'appelant, et c'est
    /// volontaire : le bus ne connaît pas les fils, c'est le graphe qui sait
    /// qui participe. Lui faire deviner l'un depuis l'autre coudrait ensemble
    /// deux choses qui n'ont pas le même rythme.
    ///
    /// Chacun reçoit **le même contenu sous le même fil**, dans sa propre
    /// boîte : c'est ce qui permet à chacun de décider seul s'il a quelque
    /// chose à dire — le droit de se taire n'a de sens que si la question a
    /// été posée à tous.
    pub fn broadcast(&self, run: &str, from: &str, to: &[&str], content: &str, conversation: &str) {
        for dest in to {
            self.send_in(run, from, dest, content, conversation);
        }
    }

    /// Publie sur un sujet choisi — `messages.<destinataire>`, par exemple.
    pub fn emit_on(&self, topic: &str, event: Event) {
        self.with_channel(&self.full(topic), |ch| {
            let _ = ch.sender.try_broadcast(event);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_go_to_their_topic_and_topics_are_created_on_demand() {
        let bus = EventBus::new(16);
        let mut catalog = bus.subscribe(topic::CATALOG);
        let mut agent = bus.subscribe(topic::AGENT);

        bus.emit(Event::EntitiesStored { count: 42 });
        bus.emit(Event::ToolCallStarted { run: "r1".into(), agent: "a".into(), call_id: "c".into(), tool: "search".into(), arguments: "{}".into() });

        assert!(matches!(catalog.try_recv().unwrap(), Event::EntitiesStored { count: 42 }));
        assert!(matches!(catalog.try_recv(), Err(TryRecvError::Empty)));
        assert!(matches!(agent.try_recv().unwrap(), Event::ToolCallStarted { .. }));
        assert!(matches!(agent.try_recv(), Err(TryRecvError::Empty)));

        // Un sujet inconnu naît à la demande, et sans abonné il jette tout.
        bus.emit_on("messages.bob", Event::Message { run: "r1".into(), from: "a".into(), to: "bob".into(), content: "hi".into(), conversation: String::new() });
        let mut bob = bus.subscribe("messages.bob");
        bus.emit_on("messages.bob", Event::Message { run: "r1".into(), from: "a".into(), to: "bob".into(), content: "again".into(), conversation: String::new() });
        assert!(matches!(bob.try_recv().unwrap(), Event::Message { content, .. } if content == "again"));
        // `run.r1` est né avec le ToolCallStarted du run r1.
        assert_eq!(bus.topics(), vec!["agent", "catalog", "messages.bob", "run.r1"]);
    }

    #[test]
    fn a_cursor_is_kept_by_the_bus_and_reports_overflow() {
        let bus = EventBus::new(2);
        let cursor = bus.cursor(topic::AGENT, "trace");
        for i in 0..5 {
            bus.emit(Event::LlmCall { run: "r1".into(), agent: "a".into(), model: "m".into(), iteration: i, cached_prompt_tokens: 0, cache_reported: false, prompt_tokens: 0, completion_tokens: 0, ms: 0, retries: 0, retry_log: vec![], finish: "Eos".into(), tool_calls: 0, provider_finish: None, reasoning_tokens: 0, max_tokens: 0, reasoning: None, empty: None, context_window: None, conversation_tokens: Default::default(), since_reduction: Default::default(), folded_windows: 0, raw: serde_json::Value::Null });
        }
        // Le même curseur, retrouvé par son nom — pas un nouveau récepteur.
        let same = bus.cursor(topic::AGENT, "trace");
        assert!(Arc::ptr_eq(&cursor, &same));
        let mut rx = same.lock().unwrap();
        assert!(matches!(rx.try_recv(), Err(TryRecvError::Overflowed(3))));
        assert!(matches!(rx.try_recv().unwrap(), Event::LlmCall { iteration: 3, .. }));
        assert!(matches!(rx.try_recv().unwrap(), Event::LlmCall { iteration: 4, .. }));
        assert!(matches!(rx.try_recv(), Err(TryRecvError::Empty)));
    }

    #[test]
    fn an_event_of_a_run_is_also_published_on_its_run_topic() {
        let bus = EventBus::new(16);
        let mut all = bus.subscribe(topic::AGENT);
        let mut mine = bus.subscribe(&run_topic("r1"));
        let mut other = bus.subscribe(&run_topic("r2"));
        bus.emit(Event::RunStarted { run: "r1".into(), parent: None, kind: "agent".into(), name: "demo".into(), domain: String::new(), scope: None, target: None, role: None, step: None });
        assert!(matches!(all.try_recv().unwrap(), Event::RunStarted { .. }));
        assert!(matches!(mine.try_recv().unwrap(), Event::RunStarted { .. }));
        assert!(matches!(other.try_recv(), Err(TryRecvError::Empty)));
        // Un run de graphe va sur `dataflow`, pas sur `agent`.
        bus.emit(Event::RunFinished { run: "g1".into(), kind: "graph".into(), ms: 3, ok: true, cause: None, cancelled_by: None });
        assert!(matches!(all.try_recv(), Err(TryRecvError::Empty)));
        assert_ne!(new_run_id("agent"), new_run_id("agent"));
        assert_eq!(inbox_topic("r1"), "run.r1.inbox");
    }

    fn cell(org: &str, project: &str) -> crate::scope::Scope {
        crate::scope::Scope { org: org.into(), project: project.into() }
    }

    #[test]
    fn a_cell_never_hears_another_one() {
        let bus = EventBus::new(16);
        let a = bus.in_scope(&cell("acme", "prod"));
        let b = bus.in_scope(&cell("globex", "prod"));

        // Ce que A peut écouter de plus large : tous ses sujets.
        let mut heard_by_a: Vec<Receiver<Event>> =
            [topic::CATALOG, topic::AGENT, topic::DATAFLOW, topic::SEARCH, topic::MESSAGES]
                .iter()
                .map(|t| a.subscribe(t))
                .collect();
        let mut own = a.subscribe(&run_topic("r1"));

        b.emit(Event::EntitiesStored { count: 7 });
        b.emit(Event::LlmCall { run: "r1".into(), agent: "spy".into(), model: "m".into(), iteration: 1, cached_prompt_tokens: 0, cache_reported: false, prompt_tokens: 0, completion_tokens: 0, ms: 0, retries: 0, retry_log: vec![], finish: "Eos".into(), tool_calls: 0, provider_finish: None, reasoning_tokens: 0, max_tokens: 0, reasoning: None, empty: None, context_window: None, conversation_tokens: Default::default(), since_reduction: Default::default(), folded_windows: 0, raw: serde_json::Value::Null });
        b.send_message("r1", "spy", "r1", "coucou");

        for rx in &mut heard_by_a {
            assert!(matches!(rx.try_recv(), Err(TryRecvError::Empty)), "A ne doit rien entendre de B");
        }
        // Le même identifiant de run dans les deux cellules ne se croise pas.
        assert!(matches!(own.try_recv(), Err(TryRecvError::Empty)));
        // Et la boîte de `r1` chez A est intacte : le message de B est allé
        // dans la boîte de `r1` **de B**.
        let mut inbox = a.cursor(&inbox_topic("r1"), "agent");
        assert!(matches!(inbox.lock().unwrap().try_recv(), Err(TryRecvError::Empty)));

        // Chez B, en revanche, tout est arrivé.
        let mut b_inbox = b.cursor(&inbox_topic("r1"), "late");
        b.send_message("r1", "spy", "r1", "encore");
        assert!(matches!(b_inbox.lock().unwrap().try_recv().unwrap(), Event::Message { content, .. } if content == "encore"));

        // Les sujets se lisent sans préfixe, cellule par cellule.
        assert_eq!(a.topics(), ["agent", "catalog", "dataflow", "messages", "run.r1", "run.r1.inbox", "search"]);
        assert!(b.topics().contains(&"agent".to_string()));
        assert_eq!(a.scope().org, "acme");
        let _ = &mut inbox;
        let _ = &mut b_inbox;
    }

    #[test]
    fn a_cross_scope_view_is_explicit_and_audited() {
        let bus = EventBus::new(16);
        let a = bus.in_scope(&cell("acme", "prod"));
        let mut audit = a.subscribe(topic::CATALOG);
        let b = bus.in_scope(&cell("globex", "prod"));
        b.emit(Event::EntitiesStored { count: 7 });

        // L'ouverture laisse une trace dans la cellule de l'appelant.
        let all = a.across_scopes("console-exploitation");
        assert!(matches!(audit.try_recv().unwrap(), Event::WatchAcrossScopes { by } if by == "console-exploitation"));

        // Elle nomme les sujets en entier, et ne peut rien émettre.
        assert!(all.topics().iter().any(|t| t == "globex/prod/catalog"), "{:?}", all.topics());
        assert!(all.subscribe_full("globex/prod/catalog").is_some());
        assert!(all.subscribe_full("globex/prod/inconnu").is_none(), "on ne crée pas de sujet depuis ici");
    }

    #[test]
    fn multiple_subscribers_each_get_everything() {
        let bus = EventBus::new(16);
        let mut rx1 = bus.subscribe(topic::CATALOG);
        let mut rx2 = bus.subscribe(topic::CATALOG);
        bus.emit(Event::EntityPrepared { entity: "Doc".into(), uuid: "abc-123".into() });
        assert!(matches!(rx1.try_recv().unwrap(), Event::EntityPrepared { .. }));
        assert!(matches!(rx2.try_recv().unwrap(), Event::EntityPrepared { .. }));
    }

    /// **Trois participants, un seul fil.**
    ///
    /// Sans identifiant dit, le fil se dérive de la paire : trois personnes
    /// produisent trois conversations dont aucune ne les contient toutes, et
    /// personne ne voit la même discussion. C'est ce que `conversation` règle.
    #[test]
    fn un_fil_a_plus_de_deux_est_dit_pas_devine() {
        let bus = EventBus::new(16);
        let mut a = bus.subscribe(&inbox_topic("alma"));
        let mut z = bus.subscribe(&inbox_topic("zed"));

        bus.broadcast("run-lucie", "lucie", &["alma", "zed"], "on migre le schéma ?", "revue-du-27");

        for boite in [&mut a, &mut z] {
            match boite.try_recv().unwrap() {
                Event::Message { content, conversation, from, .. } => {
                    // Le même contenu, sous le même fil, dans chaque boîte :
                    // c'est ce qui permet à chacun de décider seul s'il a
                    // quelque chose à dire.
                    assert_eq!(content, "on migre le schéma ?");
                    assert_eq!(conversation, "revue-du-27");
                    assert_eq!(from, "lucie");
                }
                autre => panic!("{autre:?}"),
            }
        }
    }

    /// L'ancien chemin ne change pas : sans fil dit, il est vide et le
    /// traceur le dérivera de la paire, comme avant.
    #[test]
    fn sans_fil_dit_rien_ne_change() {
        let bus = EventBus::new(16);
        let mut b = bus.subscribe(&inbox_topic("bob"));
        bus.send_message("r1", "alice", "bob", "salut");
        match b.try_recv().unwrap() {
            Event::Message { conversation, .. } => assert!(conversation.is_empty()),
            autre => panic!("{autre:?}"),
        }
    }
}
