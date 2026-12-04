//! **La vue inline** (lot tty-2). Un modèle pur : des événements de l'hôte et des
//! touches entrent ; en sortent des lignes **validées**, qui partent dans
//! l'historique du terminal (`insert_before`), et une **zone vivante** de trois
//! lignes, redessinée sur place : la ligne en cours d'écriture, l'état, la
//! saisie. L'historique reste celui du terminal : le défilement, la copie, tmux
//! et mosh continuent de marcher, et seul le bas de l'écran se redessine.

use crate::anim::{self, Capacites, Glyphes, Niveau, Quelle};
use crate::theme::Theme;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthChar;

/// La hauteur de la zone vivante.
pub const HAUTEUR: u16 = 3;

/// Ce que fait l'agent, d'après les événements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Etat {
    /// Rien ne tourne : on attend une demande ou l'équipier attend la boîte.
    Attend,
    /// Un appel au modèle est parti, aucun token n'est encore venu.
    Reflechit,
    /// Les tokens arrivent.
    Ecrit,
    /// Un outil tourne.
    Agit(String),
    /// L'équipier a fini (`ended`).
    Fini(String),
}

/// Ce qu'une touche demande à la boucle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Appliquer (`o`) ou rejeter (`n`) une proposition de déclarations (tty-16).
    Proposition { backend: String, id: u64, appliquer: bool },
    /// Une commande du terminal (`/…` ou `!…`), jamais envoyée à l'équipier (tty-13).
    Commande(crate::commandes::Commande),
    /// Tab : compléter la saisie jusqu'au curseur.
    Completer(String),
    /// Ouvrir la visionneuse des appels d'outil, sur le dernier (Ctrl-O).
    Ouvrir,
    /// Paste the clipboard's image, joined to the next request (Ctrl-V, 24 Nov. 2026).
    PasteImage,
    /// Écrire à l'équipier : le texte, et son genre (une `request` la première
    /// fois, qui ouvre la tâche ; une `instruction` ensuite).
    Envoyer(String, &'static str),
    /// Arrêter le pas en cours (`stop`).
    Arreter,
    /// Quitter le terminal (l'équipier continue).
    Quitter,
    /// Répondre à ce que l'équipier attend (lot tty-4) : `answer` avec
    /// `reply_to`, et `approved` pour une approbation.
    Repondre { attente: crate::boite::Attente, texte: String, accord: Option<bool> },
}

/// Une touche, indépendante du backend (les tests n'ont pas de terminal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Touche {
    Car(char),
    Entree,
    Retour,
    /// ←, →, Début, Fin (et Ctrl-A, Ctrl-E), Suppr.
    Gauche,
    Droite,
    Debut,
    Fin,
    Suppr,
    /// Ctrl-← et Ctrl-→ (et Alt-B, Alt-F).
    MotGauche,
    MotDroite,
    /// Ctrl-W, Ctrl-U, Ctrl-K.
    EffacerMot,
    EffacerDebut,
    EffacerFin,
    /// ↑ et ↓ : la ligne d'au-dessus ou d'en dessous, sinon l'historique des envois.
    Haut,
    Bas,
    /// Alt-Entrée : un saut de ligne dans la saisie, sans l'envoyer.
    Saut,
    /// Un collage d'un bloc (bracketed paste) : ses sauts de ligne restent dans
    /// la saisie, rien ne part avant Entrée.
    Coller(String),
    Echap,
    CtrlC,
    CtrlD,
    /// Arrêter, comme Échap, mais sans le délai d'échappement d'un multiplexeur
    /// (tmux attend 500 ms par défaut avant de rendre un Échap seul, mesuré au
    /// lot tty-6).
    CtrlG,
    /// Ctrl-O : ouvrir un appel d'outil en grand (tty-11).
    CtrlO,
    /// Ctrl-V: paste the clipboard's image (24 Nov. 2026).
    CtrlV,
    /// Tab : compléter une commande `/` ou `!` (tty-13).
    Tab,
    /// Page précédente et Page suivante (la visionneuse).
    PageHaut,
    PageBas,
}

/// Au plus tant de lignes dans l'aperçu d'un appel d'outil ; le reste par Ctrl-O.
pub const APERCU: usize = 12;

/// Au plus tant de lignes d'écran pour la saisie ; au-delà, elle défile.
pub const SAISIE_MAX: usize = 8;

/// Le style d'une ligne validée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    Texte,
    Outil,
    Boite,
    Note,
    /// Un bloc de code entier (entre deux clôtures ```), à colorer avant
    /// l'historique : `texte` est son code, `langue` celle de sa clôture.
    Code,
}

/// Un repli dit dans la zone vivante : une phrase, et la commande qui le règle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repli {
    pub phrase: String,
    pub commande: String,
}

/// Une proposition de déclarations qui attend un accord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropositionEnAttente {
    pub backend: String,
    pub id: u64,
    pub chemins: Vec<String>,
    /// La validation l'a acceptée (sinon l'appliquer sera refusé, et elle le dit).
    pub acceptee: bool,
}

/// Une ligne validée (ou un bloc de code entier), prête pour l'historique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validee {
    pub genre: Genre,
    pub texte: String,
    /// La langue d'un bloc de code (`rust`, `ts`…), vide si la clôture n'en dit pas.
    pub langue: String,
    /// La longueur, en octets, de l'en-tête de la ligne (`[équipier · réponse] `
    /// d'une ligne de boîte) : il garde l'accent du thème, la suite est de la prose.
    pub tete: usize,
}

/// Un bloc de code en cours de réception.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bloc {
    langue: String,
    lignes: Vec<String>,
}

/// **What the host says the turn waits for** (`Waiting {cause, what, since_ms, wait_ms?}`), until
/// `Resumed`: a tool past its notice, or the model that its provider holds back.
#[derive(Debug, Clone)]
struct AttenteDite {
    /// `tool`, `model` or `index`.
    cause: String,
    /// The tool's or the model's name.
    what: String,
    /// When the wait began, from `since_ms`.
    depuis: Instant,
    /// The window announced (the provider's backoff), for « reprise dans N s ».
    fenetre_ms: Option<u64>,
}

/// Le modèle de la vue.
#[derive(Debug)]
pub struct Vue {
    largeur: u16,
    en_cours: String,
    validees: Vec<Validee>,
    pub etat: Etat,
    saisie: crate::saisie::Saisie,
    demande_posee: bool,
    pub theme: Theme,
    pub capacites: Capacites,
    /// La graine du Glitch (fixée dans les tests).
    pub graine: u64,
    /// Ce que chaque outil a le droit de faire : il lit, ou il écrit ou exécute
    /// (la `policy` de `describe`). Un outil inconnu lit.
    politiques: HashMap<String, Quelle>,
    /// Depuis quand l'animation en cours tourne.
    depuis: Instant,
    /// Depuis quand on attend ce qui est en cours (l'appel au modèle, l'outil).
    attente_depuis: Instant,
    /// The first Ctrl-C at rest: a second within two seconds quits.
    ctrl_c_at: Option<Instant>,
    /// Ctrl-C pressed during a turn that has not moved since (24 Nov. 2026): the third quits.
    ctrl_c_in_turn: u8,
    /// The images joined to the next request (24 Nov. 2026).
    pub pending_images: Vec<Value>,
    /// The model's thinking for the current call (`Thinking` events): glimpsed in the living line while it lasts,
    /// read whole by Ctrl-O (the document `thinking_doc`).
    thinking: String,
    thinking_iteration: Option<u64>,
    thinking_doc: Option<usize>,
    /// The thinking is still the last thing the model gave (no answer token, no tool call since).
    thinking_live: bool,
    /// When the current thinking began: the ticker's clock.
    pub(crate) thinking_since: Instant,
    /// `--still`: the thinking does not scroll.
    pub still: bool,
    /// A request was sent and its turn has not ended: Échap, Ctrl-G and Ctrl-C stop it (23 Nov. 2026).
    turn_in_flight: bool,
    /// Text of the model flowed in this turn: the host's end of step copy is then never shown (23 Nov. 2026).
    streamed_this_turn: bool,
    /// Agent occurrences observed since this request. A legacy host_copy has no
    /// run field: bind it only when this set is unambiguous.
    turn_agent_runs: std::collections::HashSet<String>,
    /// Runs already presented by their provenance-marked copy, or stopped.
    /// Their late tokens remain in the transport journal, not a second answer.
    hidden_token_runs: std::collections::HashSet<String>,
    stopped_this_turn: bool,
    /// A reopened turn's landing line, said after the turn's words (24 Nov. 2026).
    landing_pending: Option<String>,
    /// The turn's run finished and its `ended` has not come: the host reviews it (23 Nov. 2026).
    reviewing: bool,
    /// The turn (one per request sent) and how many calls it made: a call's rank counts its turn only.
    turn: usize,
    calls_this_turn: usize,
    /// Empty model answers in a row, said in place of the last tool.
    empty_in_a_row: usize,
    /// The calls' traces for the session journal, never on the screen nor in the history.
    traces: Vec<String>,
    /// The active context of the last model call, said quietly at the right of the living line (23 Nov. 2026).
    context_said: Option<String>,
    /// What the calls this session saw sent and received, and read from cache: the total when the host gives none.
    session_tokens: (u64, u64),
    /// The run ended with its text open: its last words may still come (each subject has its own relay); the text
    /// closes after [`LATE_WORDS_SILENCE`] without a word (23 Nov. 2026).
    close_pending: Option<Instant>,
    /// The last Échap received, acted on or not: a held key's repeats fall within [`ESCAPE_REPEAT`] of it.
    escape_at: Option<Instant>,
    /// The teammate wrote prose in this turn (a report, an answer…).
    spoke: bool,
    /// The turn's last done step and its header: the answer of a turn without prose (23 Nov. 2026).
    done_step: Option<(String, String)>,
    /// Le modèle du dernier appel, tel que l'hôte le nomme.
    modele: Option<String>,
    /// What the host says the turn waits for (`Waiting`), until `Resumed` (tty-25, second half).
    attente_dite: Option<AttenteDite>,
    /// Le texte streamé depuis le départ du run : la réponse, déjà à l'écran.
    texte_coule: String,
    /// Le dernier nom de l'agent vu sur ses lignes (`name`), ou gardé par l'hôte après `/nom`.
    nom_agent: Option<String>,
    /// Ce que tu as envoyé d'ici et que la boîte n'a pas encore rendu : déjà écrit, sa copie ne se
    /// réécrit pas.
    envoyes: Vec<String>,
    /// « dépôt · branche · tâche », jamais l'id d'un backend.
    pub entete: String,
    /// Un repli à dire dans la zone vivante, sur la ligne du texte en cours quand
    /// rien n'y passe : sous mosh, la commande qui relit le journal (lot tty-7).
    pub repli: Option<Repli>,
    /// Le terminal distingue Maj-Entrée d'Entrée (protocole clavier de kitty,
    /// tty-10) : la saisie vide le dit, sinon elle dit Alt-Entrée.
    pub maj_entree: bool,
    /// Sous tmux (variable `TMUX`), dont la configuration par défaut fait de
    /// Maj-Entrée une Entrée simple : la saisie vide le dit (tty-10).
    pub sous_tmux: bool,
    /// Les appels d'outil de la séance, dans l'ordre (tty-11).
    pub appels: Vec<crate::outils::Appel>,
    /// The messages exchanged with Claude sessions (vision of 16 nov.), whole, for Ctrl-O.
    pub messages: Vec<SessionMessage>,
    /// What Ctrl-O can open, in the order it came: a tool call or a session message.
    openables: Vec<Openable>,
    /// Documents opened on demand (the turns of an L1, `/turns`): their label and their lines.
    documents: Vec<(String, Vec<Validee>)>,
    /// The last answer of `GET /ide/l1` (`/memory`), that `/turns <n>` reads.
    pub memory: Option<Value>,
    /// Les candidats d'une complétion, dits sur la ligne du haut jusqu'à la touche suivante.
    pub propositions: Option<String>,
    /// Montrer la plomberie de l'équipier dans l'historique (`--etapes`) : ses étapes faites, la fin
    /// de son pas, ses appels `report`, `step_done` et `suggest`. Sinon, elle se dit en sourdine sur
    /// la ligne du haut, et la prose à l'écran est la réponse seule (Lucie, 15 nov.).
    pub montrer_etapes: bool,
    /// L'équipier a répondu depuis la dernière demande : sa fin n'a rien à dire.
    repondu: bool,
    /// La dernière ligne de plomberie, dite en sourdine sur la ligne du haut.
    pub discret: Option<String>,
    /// Les propositions de déclarations qui attendent un accord, par leur backend et leur id (tty-16).
    pub propositions_en_attente: Vec<PropositionEnAttente>,
    /// L'accord dont le bouton choisi est Non, par sa clé ; tout autre est sur Oui.
    non_pour: Option<String>,
    /// Les lignes de boîte déjà écrites, par leur `id` : la relecture et le flux
    /// peuvent rendre la même (tty-9, vu à l'essai sous tmux).
    vues_de_boite: std::collections::HashSet<String>,
    /// Le bloc de code ouvert (```) : il se valide entier à sa clôture, pour se
    /// colorer d'un coup ; sa ligne en cours reste visible dans la zone vivante.
    bloc: Option<Bloc>,
    /// Ce que l'équipier attend du superviseur (questions, approbations).
    pub boite: crate::boite::Boite,
    /// L'état de l'équipier selon l'hôte (`running`, `waiting`, `ended`, `error`).
    pub etat_hote: Option<String>,
}

/// La largeur d'un texte en colonnes.
pub fn colonnes(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(0)).sum()
}

impl Vue {
    /// A view on the theme « daemon » of the repository, for a witness.
    #[cfg(test)]
    pub fn new(largeur: u16, demande_posee: bool) -> Self {
        Self::avec_theme(largeur, demande_posee, Theme::daemon())
    }

    /// A view on `theme`, read from the host: the terminal embeds none.
    pub fn avec_theme(largeur: u16, demande_posee: bool, theme: Theme) -> Self {
        Self {
            largeur: largeur.max(8),
            en_cours: String::new(),
            validees: Vec::new(),
            etat: Etat::Attend,
            saisie: crate::saisie::Saisie::default(),
            demande_posee,
            theme,
            capacites: Capacites { couleurs: Niveau::Vraie, glyphes: Glyphes::Surs },
            graine: 0x5eed,
            politiques: HashMap::new(),
            depuis: Instant::now(),
            attente_depuis: Instant::now(),
            ctrl_c_at: None,
            ctrl_c_in_turn: 0,
            pending_images: Vec::new(),
            thinking: String::new(),
            thinking_iteration: None,
            thinking_doc: None,
            thinking_live: false,
            thinking_since: Instant::now(),
            still: false,
            turn_in_flight: false,
            streamed_this_turn: false,
            turn_agent_runs: Default::default(),
            hidden_token_runs: Default::default(),
            stopped_this_turn: false,
            landing_pending: None,
            reviewing: false,
            turn: 0,
            calls_this_turn: 0,
            empty_in_a_row: 0,
            traces: Vec::new(),
            context_said: None,
            session_tokens: (0, 0),
            close_pending: None,
            escape_at: None,
            spoke: false,
            done_step: None,
            modele: None,
            attente_dite: None,
            texte_coule: String::new(),
            nom_agent: None,
            envoyes: Vec::new(),
            entete: String::new(),
            repli: None,
            maj_entree: false,
            sous_tmux: false,
            appels: Vec::new(),
            messages: Vec::new(),
            openables: Vec::new(),
            documents: Vec::new(),
            memory: None,
            propositions: None,
            montrer_etapes: false,
            repondu: true,
            discret: None,
            propositions_en_attente: Vec::new(),
            non_pour: None,
            vues_de_boite: std::collections::HashSet::new(),
            bloc: None,
            boite: crate::boite::Boite::default(),
            etat_hote: None,
        }
    }

    /// Change d'état ; l'animation repart de sa première image quand elle change.
    /// A turn is running: sent and not ended, or the teammate thinks, writes or acts.
    fn turn_running(&self) -> bool {
        self.turn_in_flight || matches!(self.etat, Etat::Reflechit | Etat::Ecrit | Etat::Agit(_))
    }

    fn changer(&mut self, e: Etat) {
        // The turn moved: the Ctrl-C pressed in it count again from the first.
        self.ctrl_c_in_turn = 0;
        if matches!(e, Etat::Fini(_)) {
            self.turn_in_flight = false;
            self.reviewing = false;
            // No tool line left on screen once the turn ended (23 Nov. 2026).
            self.discret = None;
        }
        let avant = self.quelle();
        self.etat = e;
        if self.quelle() != avant {
            self.depuis = Instant::now();
        }
    }

    /// Les politiques des outils, depuis la réponse de `describe` (`{tools: [{name, policy}]}`).
    pub fn politiques(&mut self, describe: &Value) {
        let outils = describe["tools"].as_array().or_else(|| describe["result"]["tools"].as_array()).cloned().unwrap_or_default();
        for o in outils {
            let (Some(nom), p) = (o["name"].as_str(), &o["policy"]) else { continue };
            let ecrit = p["write_files"] == true || p["run_commands"] == true;
            self.politiques.insert(nom.to_string(), if ecrit { Quelle::Ecrit } else { Quelle::Lit });
        }
    }

    /// L'animation de l'état, s'il en a une.
    pub fn quelle(&self) -> Option<Quelle> {
        // **Jamais un mot d'état nu** (Lucie, 15 nov.) : au travail l'animation du thème, au repos
        // celle qui respire ; seuls une erreur et une fin sans réponse se disent par une phrase.
        match &self.etat {
            Etat::Reflechit | Etat::Ecrit => Some(Quelle::Reflechit),
            Etat::Agit(o) => Some(*self.politiques.get(o).unwrap_or(&Quelle::Lit)),
            // From the request to the ended the turn runs, even without run events (23 Nov. 2026).
            Etat::Attend if self.turn_in_flight => Some(Quelle::Reflechit),
            _ if self.etat_hote.as_deref() == Some("error") => None,
            Etat::Fini(_) if !self.repondu => None,
            _ => Some(Quelle::Repos),
        }
    }

    /// Le numéro de l'image à `maintenant`.
    pub fn image(&self, maintenant: Instant) -> u64 {
        // Le texte qui coule est le mouvement : l'animation se fige (le coût par token, tty-2).
        if self.etat == Etat::Ecrit {
            return 0;
        }
        let ms = self.quelle().map(|q| q.de(&self.theme).ms).unwrap_or(1).max(1);
        (maintenant.saturating_duration_since(self.depuis).as_millis() as u64) / ms
    }

    /// Le temps jusqu'à l'image suivante, s'il y a une animation.
    pub fn prochaine_image(&self, maintenant: Instant) -> Option<Duration> {
        if self.etat == Etat::Ecrit {
            return None;
        }
        let ms = self.quelle()?.de(&self.theme).ms.max(1);
        let ecoule = maintenant.saturating_duration_since(self.depuis).as_millis() as u64;
        Some(Duration::from_millis(ms - ecoule % ms))
    }

    pub fn redimensionner(&mut self, largeur: u16) {
        self.largeur = largeur.max(8);
        self.couper();
    }

    /// Les lignes validées depuis le dernier appel, dans l'ordre.
    /// The calls' traces since the last time, for the session journal (23 Nov. 2026).
    pub fn take_traces(&mut self) -> Vec<String> {
        std::mem::take(&mut self.traces)
    }

    /// The view at `now`, between events: a text left open at its run's end closes after a silence. Says whether
    /// something was written.
    pub fn tick(&mut self, now: Instant) -> bool {
        match self.close_pending {
            Some(t) if now.saturating_duration_since(t) >= LATE_WORDS_SILENCE => {
                self.clore();
                true
            }
            _ => false,
        }
    }

    /// **An image joined to the next request** (24 Nov. 2026): kept until a request or an instruction leaves, said.
    pub fn attach_image(&mut self, image: Value) {
        let name = image["name"].as_str().unwrap_or("image").to_string();
        self.pending_images.push(image);
        self.note(&format!("image jointe : {name} — elle part avec ta prochaine demande ({} en attente)", self.pending_images.len()));
    }

    pub fn prendre_lignes(&mut self) -> Vec<Validee> {
        // A landing held for its turn's words is said at the end of the batch that brought it, whatever follows.
        self.say_landing();
        std::mem::take(&mut self.validees)
    }

    fn valider(&mut self, genre: Genre, texte: String) {
        self.validees.push(Validee { genre, texte, langue: String::new(), tete: 0 });
    }

    /// Une ligne dont l'en-tête garde l'accent du thème.
    fn valider_avec_tete(&mut self, genre: Genre, tete: &str, corps: &str) {
        self.validees.push(Validee { genre, texte: format!("{tete}{corps}"), langue: String::new(), tete: tete.len() });
    }

    /// Une ligne de texte du modèle : elle ouvre ou ferme un bloc de code, y
    /// entre, ou part telle quelle.
    fn valider_texte(&mut self, ligne: String) {
        let cloture = ligne.trim_start().starts_with("```");
        match (&mut self.bloc, cloture) {
            (Some(_), true) => self.fermer_bloc(),
            (Some(b), false) => b.lignes.push(ligne),
            (None, true) => {
                let langue = ligne.trim_start().trim_start_matches('`').trim().to_string();
                self.bloc = Some(Bloc { langue, lignes: Vec::new() });
            }
            (None, false) => self.valider(Genre::Texte, ligne),
        }
    }

    /// Valide le bloc ouvert, fermé ou non.
    fn fermer_bloc(&mut self) {
        if let Some(b) = self.bloc.take() {
            self.validees.push(Validee { genre: Genre::Code, texte: b.lignes.join("\n"), langue: b.langue, tete: 0 });
        }
    }

    /// Clôt la ligne en cours, si elle a quelque chose ; un bloc resté ouvert
    /// se valide aussi (un outil, la fin du run le coupent).
    fn clore(&mut self) {
        self.close_pending = None;
        if !self.en_cours.is_empty() {
            let t = std::mem::take(&mut self.en_cours);
            self.valider_texte(t);
        }
        self.fermer_bloc();
    }

    /// Coupe la ligne en cours à la largeur : ce qui déborde part valider. Dans
    /// un bloc de code, on ne coupe pas : le code se replie à l'affichage.
    fn couper(&mut self) {
        if self.bloc.is_some() {
            return;
        }
        let max = self.largeur as usize;
        while colonnes(&self.en_cours) > max {
            let mut l = 0;
            let mut coupe = self.en_cours.len();
            for (i, c) in self.en_cours.char_indices() {
                let w = c.width().unwrap_or(0);
                if l + w > max {
                    coupe = i;
                    break;
                }
                l += w;
            }
            // De préférence au dernier blanc avant la coupe (un mot entier).
            let tete = &self.en_cours[..coupe];
            let coupe = match tete.rfind(' ') {
                Some(b) if b > 0 => b + 1,
                _ => coupe,
            };
            let reste = self.en_cours.split_off(coupe);
            let ligne = std::mem::replace(&mut self.en_cours, reste);
            self.valider_texte(ligne.trim_end().to_string());
        }
    }

    /// Du texte du modèle, au fil de l'eau.
    pub fn texte(&mut self, t: &str) {
        let mut morceaux = t.split('\n');
        if let Some(premier) = morceaux.next() {
            self.en_cours.push_str(premier);
            self.couper();
        }
        for m in morceaux {
            let t = std::mem::take(&mut self.en_cours);
            self.valider_texte(t);
            self.en_cours.push_str(m);
            self.couper();
        }
    }

    /// Une trame de `/ide/flux` (`{evenement: {kind, …}}`).
    pub fn trame(&mut self, enveloppe: &Value) {
        let e = &enveloppe["evenement"];
        // A new call, or the end of one, ends what the host said it waited for.
        if matches!(e["kind"].as_str(), Some("RunStarted" | "ToolCallStarted" | "ToolCallFinished" | "Resumed")) {
            self.attente_dite = None;
        }
        match e["kind"].as_str().unwrap_or_default() {
            // **The host says what the turn waits for** (19 Nov.): a tool past its notice, or the model
            // that the provider holds back, on a run that has already ended: the animation goes on.
            "Waiting" => {
                let since = std::time::Duration::from_millis(e["since_ms"].as_u64().unwrap_or(0));
                let cause = e["cause"].as_str().unwrap_or("tool").to_string();
                self.attente_dite = Some(AttenteDite {
                    what: e["what"].as_str().unwrap_or_default().to_string(),
                    depuis: Instant::now().checked_sub(since).unwrap_or_else(Instant::now),
                    fenetre_ms: e["wait_ms"].as_u64(),
                    cause: cause.clone(),
                });
                if cause == "model" {
                    self.changer(Etat::Reflechit);
                }
            }
            // L'hôte ne dit `LlmCall` qu'au retour du modèle : dès qu'un run part, l'équipier réfléchit.
            "RunStarted" | "LlmCall" => {
                self.reviewing = false;
                // Un appel au modèle part : au départ du run, ou au retour du précédent.
                self.attente_depuis = Instant::now();
                self.thinking_live = false;
                if e["kind"] == "RunStarted" {
                    if e["run_kind"].as_str().is_none_or(|k| k == "agent") {
                        if let Some(run) = e["run"].as_str() {
                            self.turn_agent_runs.insert(run.to_string());
                        }
                    }
                    self.texte_coule.clear();
                }
                if let Some(m) = e["model"].as_str() {
                    self.modele = Some(m.rsplit('/').next().unwrap_or(m).to_string());
                }
                // **The active context**: what this call sent, never a total; it drops when turns are cut.
                if let Some(p) = e["prompt_tokens"].as_u64().filter(|_| e["kind"] == "LlmCall") {
                    let mut c = format!("contexte {}", tokens_said(p));
                    if let Some(w) = e["context_window"].as_u64() {
                        c.push_str(&format!(" / {}", tokens_said(w)));
                    }
                    if let Some(k) = e["cached_prompt_tokens"].as_u64().filter(|&k| k > 0 && e["cache_reported"] == true) {
                        c.push_str(&format!(" · {} en cache", tokens_said(k)));
                    }
                    match e["folded_windows"].as_u64().unwrap_or(0) {
                        0 => {}
                        1 => c.push_str(" · 1 fenêtre résumée"),
                        n => c.push_str(&format!(" · {n} fenêtres résumées")),
                    }
                    // The conversation's total: the host's, or the session's sum, said as such (23 Nov. 2026).
                    let lu = e["cached_prompt_tokens"].as_u64().filter(|_| e["cache_reported"] == true).unwrap_or(0);
                    self.session_tokens.0 += p + e["completion_tokens"].as_u64().unwrap_or(0);
                    self.session_tokens.1 += lu;
                    // Since the last compaction, never the whole conversation's (23 Nov. 2026).
                    let conv = &e["since_reduction"];
                    let (quoi, total, cache) = match (conv["input"].as_u64(), conv["output"].as_u64()) {
                        (Some(i), Some(o)) => ("cumul", i + o, conv["cached"].as_u64().unwrap_or(0)),
                        _ => ("cumul de la séance", self.session_tokens.0, self.session_tokens.1),
                    };
                    c.push_str(&format!(" · {quoi} {}", tokens_said(total)));
                    if cache > 0 {
                        c.push_str(&format!(" dont {} en cache", tokens_said(cache)));
                    }
                    self.context_said = Some(c);
                }
                // **An empty model answer is said, with its reason** (23 Nov. 2026): a call that returned neither
                // text nor tool has its own line, in place of the last tool.
                if e["kind"] == "LlmCall" && e["completion_tokens"].as_u64() == Some(0) && e["finish"] != "ToolCall" {
                    let raison = match (e["empty"]["reason"].as_str(), e["finish"].as_str()) {
                        (Some(r), _) => r.to_string(),
                        (None, Some("MaxTokens")) => "le budget de sortie est épuisé (MaxTokens)".to_string(),
                        (None, Some(f)) => format!("le modèle a fini sans rien écrire ({f})"),
                        (None, None) => "le modèle n'a rien écrit".to_string(),
                    };
                    self.empty_in_a_row += 1;
                    self.clore();
                    self.valider(Genre::Note, format!("  réponse vide du modèle : {raison}"));
                    self.discret = Some(match self.empty_in_a_row {
                        1 => "réponse vide du modèle".to_string(),
                        n => format!("réponse vide du modèle ({n} de suite)"),
                    });
                }
                self.changer(Etat::Reflechit);
            }
            // **The model's thinking** (23 November 2026): glimpsed in the animation, never written; Ctrl-O reads it.
            "Thinking" => {
                let iteration = e["iteration"].as_u64();
                if self.thinking_doc.is_none() || iteration != self.thinking_iteration {
                    self.thinking.clear();
                    self.thinking_iteration = iteration;
                    self.open_document("réflexion", Vec::new());
                    self.thinking_doc = Some(self.documents.len() - 1);
                    self.thinking_since = Instant::now();
                }
                if let Some(t) = e["text"].as_str() {
                    self.thinking.push_str(t);
                }
                if let Some(j) = self.thinking_doc {
                    self.documents[j].1 = crate::outils::blocs(&self.thinking, Genre::Note);
                }
                self.thinking_live = true;
            }
            "ThinkingEnd" => self.thinking_live = false,
            // **A note received during the turn** (28 Nov. 2026): a message sent to the chat while the turn runs, which
            // the next tool result gives to the agent; written at once, with the IDE's mark.
            "NoteReceived" => {
                if let Some(t) = e["text"].as_str().filter(|t| !t.trim().is_empty()) {
                    self.clore();
                    self.valider_avec_tete(Genre::Boite, "› ", &format!("{t}  (reçu pendant le tour)"));
                }
            }
            // **A compaction is said in the thread**, and the session's total starts again (23 Nov. 2026).
            "ContextReduced" => {
                self.session_tokens = (0, 0);
                let dit = match e["text"].as_str().filter(|t| !t.trim().is_empty()) {
                    Some(t) => t.to_string(),
                    None => format!(
                        "contexte réduit : la fenêtre {} est résumée ; elle pesait {}, le contexte passe de {} à {}",
                        e["window"].as_u64().unwrap_or(0),
                        tokens_said(e["window_tokens"].as_u64().unwrap_or(0)),
                        tokens_said(e["before"].as_u64().unwrap_or(0)),
                        tokens_said(e["after"].as_u64().unwrap_or(0)),
                    ),
                };
                self.clore();
                self.valider(Genre::Note, format!("  {dit}"));
            }
            "Token" => {
                if e["run"].as_str().is_some_and(|r| self.hidden_token_runs.contains(r)) {
                    return;
                }
                if e["text"].as_str().is_some_and(|t| !t.trim().is_empty()) {
                    self.streamed_this_turn = true;
                }
                if self.close_pending.is_some() {
                    self.close_pending = Some(Instant::now());
                }
                self.empty_in_a_row = 0;
                self.thinking_live = false;
                self.changer(Etat::Ecrit);
                if let Some(t) = e["text"].as_str() {
                    self.texte_coule.push_str(t);
                    self.texte(t);
                }
            }
            "ToolCallStarted" => {
                self.thinking_live = false;
                self.clore();
                self.attente_depuis = Instant::now();
                let outil = e["tool"].as_str().unwrap_or("?").to_string();
                let arguments = match &e["arguments"] {
                    Value::String(a) => a.clone(),
                    Value::Null => String::new(),
                    autre => autre.to_string(),
                };
                self.empty_in_a_row = 0;
                self.turn = self.turn.max(1);
                self.calls_this_turn += 1;
                let mut appel = crate::outils::Appel::debut(self.calls_this_turn, &outil, &arguments);
                appel.turn = self.turn;
                appel.id = e["call_id"].as_str().unwrap_or_default().to_string();
                // The session journal's trace of the call, never on the screen (23 Nov. 2026).
                self.traces.push(format!("⟦trace⟧ tour {} · appel {} · {} · {} · {}", appel.turn, appel.n, outil, appel.id, appel.arguments));
                // Sans --etapes, l'appel défile dans la zone vivante (Lucie, 15 nov.) : l'historique ne
                // garde que la demande et la réponse ; Ctrl-O et le journal gardent le reste.
                if self.montrer_etapes {
                    self.valider(Genre::Outil, appel.ligne());
                } else if !matches!(outil.as_str(), "step_done" | "report" | "edit_plan") {
                    // La plomberie du pas (step_done, report, edit_plan) ne défile pas : elle n'est pas
                    // un travail que Lucie regarde ; Ctrl-O la garde.
                    self.discret = Some(appel.ligne());
                }
                self.appels.push(appel);
                self.openables.push(Openable::Call(self.appels.len() - 1));
                self.changer(Etat::Agit(outil));
            }
            "ToolCallFinished" => {
                self.attente_depuis = Instant::now();
                let ok = e["ok"] == true;
                let dit = if ok { format!("  fait ({} ms)", e["ms"].as_u64().unwrap_or(0)) } else { format!("  refusé ({})", e["error_kind"].as_str().unwrap_or("erreur")) };
                if self.montrer_etapes {
                    self.valider(Genre::Outil, dit);
                } else if !ok {
                    // Réussi, l'appel garde sa ligne, sans verdict ; refusé, il le dit.
                    let tete = self.discret.take().unwrap_or_default();
                    self.discret = Some(format!("{tete} ·{}", dit.trim_start_matches(' ').replacen("", " ", 1)));
                }
                // L'appel par son identifiant, sinon le dernier qui tourne encore.
                let id = e["call_id"].as_str().unwrap_or_default();
                let i = self.appels.iter().rposition(|a| !id.is_empty() && a.id == id).or_else(|| self.appels.iter().rposition(|a| a.ok.is_none()));
                if let Some(a) = i.and_then(|i| self.appels.get_mut(i)) {
                    a.ok = Some(ok);
                    a.ms = e["ms"].as_u64().unwrap_or(0);
                    a.erreur = e["error_kind"].as_str().map(str::to_string);
                    a.extrait = e["result_excerpt"].as_str().map(str::to_string);
                    a.tronque = e["truncated"] == true;
                    a.octets = e["bytes"].as_u64();
                    if self.montrer_etapes {
                        let apercu = a.apercu(APERCU);
                        self.validees.extend(apercu);
                    }
                }
                self.changer(Etat::Reflechit);
            }
            "RunFinished" => {
                // Its ended not come yet: the host reviews the turn (23 Nov. 2026).
                if self.turn_in_flight {
                    self.reviewing = true;
                    self.attente_depuis = Instant::now();
                }
                // Its last words may come after it: the text stays open until a silence (23 Nov. 2026).
                if self.en_cours.is_empty() && self.bloc.is_none() {
                    self.clore();
                } else {
                    self.close_pending = Some(Instant::now());
                }
                if !matches!(self.etat, Etat::Fini(_)) {
                    self.changer(Etat::Attend);
                }
            }
            "MailboxLine" => self.ligne_de_boite(&e["line"]),
            "PropositionChanged" => {
                let backend = enveloppe["backend"].as_str().unwrap_or_default().to_string();
                self.proposition(&backend, e);
            }
            _ => {}
        }
    }

    /// Une ligne de la boîte de l'équipier.
    pub fn ligne_de_boite(&mut self, l: &Value) {
        // **A reopened turn keeps its order** (24 Nov. 2026): the host writes `merged` before the end of step copy; a
        // landing held for a turn not streamed is said once the turn's words are, or at its next line.
        let copie = l["from"] == "teammate" && l["kind"] == "report";
        if !copie {
            self.say_landing();
        }
        self.mailbox_line(l);
        if copie {
            self.say_landing();
        }
    }

    fn say_landing(&mut self) {
        if let Some(t) = self.landing_pending.take() {
            self.clore();
            self.valider_avec_tete(Genre::Boite, "", &t);
        }
    }

    fn mailbox_line(&mut self, l: &Value) {
        if let Some(id) = l["id"].as_str() {
            if !self.vues_de_boite.insert(id.to_string()) {
                return;
            }
        }
        // **A notice for the user, at once and apart** (24 Nov. 2026): what `notify_user` or the host's served address
        // says, marked, with its link; the terminal makes an address clickable on its own.
        if l["kind"] == "notice" {
            self.clore();
            self.valider_avec_tete(Genre::Boite, "★ ", &crate::plain::notice_text(l));
            return;
        }
        // Un accord répondu : sa commande, avant que la boîte ne l'oublie.
        // The one closing line of a card says who decided (the mode auto, 21 November 2026).
        let resultat = match l["reply_to"].as_str() {
            Some(r) if l["kind"] != "approval_state" => self.boite.attentes().iter().find(|a| a.id == r && a.kind == "approval").and_then(|a| crate::boite::closing_line(a, l)),
            _ => None,
        };
        if l["from"] == "session" {
            self.session_line(l);
            return;
        }
        self.boite.ligne(l);
        // A card's state is said on the card, never written.
        if l["kind"] == "approval_state" {
            return;
        }
        // A root the judge granted lasts: it is said, whatever the steps shown (archi, 22 November 2026).
        if let Some(t) = crate::boite::judge_granted_root(l) {
            self.clore();
            self.valider_avec_tete(Genre::Boite, "› ", &t);
            return;
        }
        // The host's line for an empty model answer: the run's `LlmCall` already said it (23 Nov. 2026).
        if l["from"] == "host" && l["kind"] == "report" && l["cut"] == true {
            return;
        }
        // **The work landing in the user's folder** (archi's land-each-turn): said, whatever the steps shown.
        if l["from"] == "host" && matches!(l["kind"].as_str(), Some("merged" | "merge_held")) {
            // Work landed in the folder is an answer: the turn is not « fini sans répondre » (23 Nov. 2026).
            self.repondu = true;
            // By default, one short human line; the path and the commits stay with --steps (23 Nov. 2026).
            let n = l["files"].as_u64().or_else(|| l["files"].as_array().map(|a| a.len() as u64));
            let court = match n {
                Some(n) if !self.montrer_etapes && l["kind"] == "merged" => Some(format!("✓ {n} fichier(s) dans ton dossier")),
                _ => l["text"].as_str().filter(|t| !t.trim().is_empty()).map(str::to_string),
            };
            if let Some(t) = court {
                if t.starts_with('✓') && !self.streamed_this_turn {
                    self.landing_pending = Some(t);
                    return;
                }
                self.clore();
                let tete = if t.starts_with('✓') { "" } else { "› " };
                self.valider_avec_tete(Genre::Boite, tete, &t);
            }
            return;
        }
        // **A closing that came too late** (archi, 21 November 2026): the host keeps it without effect and says who had
        // closed the card; the terminal says it, whatever the steps shown.
        if l["from"] == "host" && l["kind"] == "report" && l.get("late_from").is_some() {
            let texte = l["text"].as_str().unwrap_or_default();
            let par = match texte.split("already closed by ").nth(1).and_then(|r| r.split(':').next()).unwrap_or("?") {
                "recall" => "ton autorisation rappelée",
                "appeal" => "l'appel de l'agent",
                "verifier" => "le vérificateur",
                "user" | "supervisor" => "toi",
                autre => autre,
            };
            let qui = match l["late_from"].as_str().unwrap_or_default() {
                "user" | "supervisor" => "ta réponse".to_string(),
                autre => format!("la décision tardive ({autre})"),
            };
            self.clore();
            self.valider_avec_tete(Genre::Boite, "› ", &format!("{qui} est sans effet : la carte était déjà close par {par}"));
            return;
        }
        if let Some(n) = l["name"].as_str().filter(|n| !n.trim().is_empty() && l["from"] == "teammate") {
            self.nom_agent = Some(n.to_string());
        }
        match (l["from"].as_str(), l["kind"].as_str()) {
            (Some("supervisor"), Some("request" | "instruction")) => {
                // A turn runs from its request to its ended, whoever sent it and whatever events the view missed.
                if !self.turn_in_flight {
                    self.turn_in_flight = true;
                    self.attente_depuis = Instant::now();
                }
                self.reviewing = false;
                self.streamed_this_turn = false;
                self.turn_agent_runs.clear();
                self.stopped_this_turn = false;
                self.turn += 1;
                self.calls_this_turn = 0;
                self.repondu = false;
                self.spoke = false;
                self.done_step = None;
            }
            (Some("teammate"), Some("report" | "answer" | "question" | "approval" | "proposal" | "message")) => {
                self.repondu = true;
                self.spoke = true;
            }
            _ => {}
        }
        // **A stopped turn says so** (a trial of the stop, 23 Nov. 2026): read from the host's fields, never from its
        // sentence; what already landed is said, and the turn is not « sans répondre ».
        if l["from"] == "host" && l["kind"] == "ended" && l["stopped"] == true {
            self.stopped_this_turn = true;
            self.hidden_token_runs.extend(self.turn_agent_runs.iter().cloned());
            let n = l["landed"].as_array().map_or(0, Vec::len);
            let dit = if n == 0 { "tour arrêté : rien n'a encore changé dans ton dossier".to_string() } else { format!("tour arrêté : {n} fichier(s) déjà dans ton dossier") };
            self.clore();
            self.valider_avec_tete(Genre::Boite, "› ", &dit);
            self.repondu = true;
            self.done_step = None;
            self.changer(Etat::Fini(l["text"].as_str().unwrap_or_default().to_string()));
            return;
        }
        // **The host's copy of a streamed turn is never shown** (a trial on 23 Nov. 2026: « il parle 2 fois »): it joins
        // the announcement and the answer the view already wrote, and serves only the reopening of a conversation.
        if l["from"] == "teammate" && l["kind"] == "report" && l["origin"] == "host_copy" {
            if self.streamed_this_turn || self.stopped_this_turn {
                return;
            }
            // No content comparison: the copy is an alternative presentation
            // of this one known agent occurrence, never of an ambiguous run.
            if !l["text"].as_str().unwrap_or_default().trim().is_empty() {
                let run = match l["run"].as_str() {
                    Some(run) => self.turn_agent_runs.get(run).cloned(),
                    None if self.turn_agent_runs.len() == 1 => self.turn_agent_runs.iter().next().cloned(),
                    _ => None,
                };
                if let Some(run) = run {
                    self.hidden_token_runs.insert(run);
                }
            }
        }
        let mut corps_seul: Option<String> = None;
        // **La plomberie de l'équipier** (Lucie, 15 nov.) : une étape faite et la fin du pas ne
        // s'écrivent pas ; l'étape se dit en sourdine sur la ligne du haut, la fin change l'état.
        if !self.montrer_etapes {
            let texte = l["text"].as_str().unwrap_or("");
            // L'hôte ne parle qu'au fil de la tâche (« tâche ouverte : … ») : en sourdine.
            // What changed in the turn and what commands left out of the commit: under Ctrl-O, not in the thread
            // (a trial on 23 Nov. 2026: too much noise); the short line of what landed says enough.
            if l["from"] == "host" && l["kind"] == "turn_changes" {
                let fichiers: Vec<Validee> = l["files"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|f| Validee { genre: Genre::Note, texte: f.to_string(), langue: String::new(), tete: 0 }).collect();
                let lignes = if fichiers.is_empty() { crate::outils::blocs(texte, Genre::Note) } else { fichiers };
                self.open_document("fichiers du tour", lignes);
                return;
            }
            if l["from"] == "host" && l["kind"] == "report" && l.get("uncommitted").is_some() {
                self.open_document("hors du commit", crate::outils::blocs(texte, Genre::Note));
                return;
            }
            if l["from"] == "host" && l["kind"] != "ended" {
                return;
            }
            if l["from"] == "teammate" && matches!(l["kind"].as_str(), Some("plan" | "edit_plan" | "started")) {
                self.discret = Some(format!("équipier : {}", texte.lines().next().unwrap_or_default()));
                return;
            }
            // **La réponse s'affiche une fois** (essai de Lucie, 15 nov.) : les copies que l'hôte
            // pose à la fin du pas ne redisent pas le texte streamé, et son préfixe ne s'affiche pas.
            if l["from"] == "teammate" && l["kind"] == "report" {
                let corps = sans_mot_d_hote(texte);
                // The host's copy (`origin: "host_copy"`) carries the model's last answer only: it is not shown
                // again when the text streamed over the run contains it. Old mailboxes have the French prefix.
                let host_copy = l["origin"] == "host_copy";
                if corps.trim().is_empty() || meme_texte(corps, &self.texte_coule) || (host_copy && contains_text(&self.texte_coule, corps)) {
                    return;
                }
                if corps.len() != texte.len() {
                    corps_seul = Some(corps.to_string());
                }
            }
            if l["from"] == "teammate" && l["kind"] == "step_done" {
                if !texte.trim().is_empty() {
                    // Said as the agent's answer: no prefix, no « fait : » (23 Nov. 2026).
                    let t = texte.strip_prefix("fait : ").unwrap_or(texte);
                    self.done_step = Some((String::new(), t.to_string()));
                }
                return;
            }
            if l["from"] == "host" && l["kind"] == "ended" {
                // A turn without prose answers with its done step (trial of the view, 23 Nov. 2026).
                if let Some((tete, t)) = self.done_step.take().filter(|_| !self.spoke) {
                    self.clore();
                    self.valider_avec_tete(Genre::Boite, &tete, &t);
                    self.repondu = true;
                }
                self.changer(Etat::Fini(texte.to_string()));
                return;
            }
        }
        // Une demande après la fin d'un run : l'équipier va repartir, ce n'est plus fini.
        if matches!(self.etat, Etat::Fini(_)) && l["from"] == "supervisor" && matches!(l["kind"].as_str(), Some("request" | "instruction" | "answer")) {
            self.changer(Etat::Attend);
        }
        // **Un accord demandé est un état vivant** (Lucie, 15 nov.) : la demande se dit sur la
        // ligne d'état et ne s'écrit pas ; sa réponse laisse une ligne, d'où qu'elle vienne.
        if l["from"] == "teammate" && l["kind"] == "approval" {
            return;
        }
        if let Some(r) = resultat {
            self.clore();
            self.valider_avec_tete(Genre::Boite, "› ", &r);
            return;
        }
        // **Une demande s'écrit une fois** (essai réel de /nom, 16 nov.) : ce que tu as envoyé d'ici
        // est déjà écrit ; la ligne que la boîte en rend ne se réécrit pas.
        if l["from"] == "supervisor" && matches!(l["kind"].as_str(), Some("request" | "instruction" | "answer")) {
            let t = l["text"].as_str().unwrap_or("");
            if let Some(i) = self.envoyes.iter().position(|e| meme_texte(e, t)) {
                self.envoyes.remove(i);
                return;
            }
        }
        self.clore();
        // By default the agent's text has no prefix: it is the answer (23 Nov. 2026).
        let tete = if !self.montrer_etapes && l["from"] == "teammate" { String::new() } else { crate::boite::en_tete(l) };
        let texte = corps_seul.as_deref().unwrap_or_else(|| l["text"].as_str().unwrap_or(""));
        // La sortie d'une commande ! revient par la boîte : elle est déjà à l'écran,
        // on n'en dit que la première ligne (tty-13).
        if l["from"] == "supervisor" && texte.starts_with("L'utilisateur a lancé la commande") {
            let premiere = texte.lines().next().unwrap_or_default().trim_end_matches(" :");
            self.valider_avec_tete(Genre::Boite, &tete, &format!("{premiere} (la sortie, ci-dessus)"));
            return;
        }
        // Le texte de la boîte comme du Markdown : un bloc de code y est un bloc de
        // sa langue (tty-11), et l'en-tête va sur la première ligne.
        let mut premiere = true;
        for b in crate::outils::blocs(texte, Genre::Boite) {
            match (b.genre, premiere) {
                (Genre::Code, true) => {
                    // A header alone on its line, before the code; none when there is no header (23 Nov. 2026).
                    if !tete.is_empty() {
                        self.valider_avec_tete(Genre::Boite, &tete, "");
                    }
                    self.validees.push(b);
                }
                (Genre::Code, false) => self.validees.push(b),
                (_, true) => self.valider_avec_tete(Genre::Boite, &tete, &b.texte),
                (_, false) => self.valider(Genre::Boite, format!("  {}", b.texte)),
            }
            premiere = false;
        }
        if l["kind"] == "ended" {
            self.changer(Etat::Fini(texte.to_string()));
        }
    }

    /// L'état de l'équipier selon `GET /ide/teammate/list`.
    pub fn etat_de_l_hote(&mut self, etat: Option<String>) {
        self.etat_hote = etat;
    }

    /// Un envoi d'ici, déjà écrit : la boîte le rendra (on en garde les 32 derniers).
    fn retenir_l_envoi(&mut self, texte: &str) {
        self.envoyes.push(texte.to_string());
        if self.envoyes.len() > 32 {
            self.envoyes.remove(0);
        }
    }

    /// Le nom que l'hôte a gardé pour l'agent (`/nom`).
    pub fn nommer(&mut self, nom: &str) {
        self.nom_agent = Some(nom.to_string());
    }

    /// Le dernier nom de l'agent vu sur ses lignes.
    pub fn nom_de_l_agent(&self) -> Option<&str> {
        self.nom_agent.as_deref()
    }

    /// How many entries Ctrl-O can open (tool calls and session messages).
    pub fn openable_count(&self) -> usize {
        self.openables.len()
    }

    /// The whole of the `i`-th openable entry.
    pub fn openable_lines(&self, i: usize) -> Vec<Validee> {
        match self.openables.get(i) {
            Some(Openable::Call(j)) => self.appels[*j].complet(),
            Some(Openable::Message(j)) => {
                let m = &self.messages[*j];
                let mut v = vec![Validee { genre: Genre::Boite, texte: m.header.clone(), langue: String::new(), tete: m.header.len() }];
                v.extend(crate::outils::blocs(&m.text, Genre::Boite));
                v
            }
            Some(Openable::Document(j)) => self.documents[*j].1.clone(),
            None => Vec::new(),
        }
    }

    /// Adds a document to what Ctrl-O opens (the turns of an L1); it is the last entry, the one Ctrl-O shows first.
    pub fn open_document(&mut self, label: &str, lines: Vec<Validee>) {
        self.documents.push((label.to_string(), lines));
        self.openables.push(Openable::Document(self.documents.len() - 1));
    }

    /// The kind of the `i`-th openable entry, for the viewer's header.
    pub fn openable_label(&self, i: usize) -> String {
        match self.openables.get(i) {
            Some(Openable::Message(_)) => "message".to_string(),
            Some(Openable::Document(j)) => self.documents[*j].0.clone(),
            // A call's rank counts its turn (23 Nov. 2026).
            Some(Openable::Call(j)) => {
                let a = &self.appels[*j];
                let total = self.appels.iter().filter(|x| x.turn == a.turn).count();
                format!("appel {} sur {total} du tour {}", a.n, a.turn.max(1))
            }
            None => "appel d'outil".to_string(),
        }
    }

    /// **A line exchanged with a Claude session** (`from: "session"`, vision of 16 nov.): folded in the
    /// history, its arrival or its sending on the muted top line, the whole of it for Ctrl-O.
    fn session_line(&mut self, l: &Value) {
        let peer = l["peer"].as_str().unwrap_or("?").to_string();
        let text = l["text"].as_str().unwrap_or("");
        if l["kind"] == "delivery" {
            if let Some(d) = delivery_said(l) {
                self.clore();
                self.valider(Genre::Boite, format!("  ⎿ {d}"));
            }
            return;
        }
        let (start, cut) = fold(text, SESSION_FOLD);
        self.clore();
        if l["direction"] == "out" {
            self.valider(Genre::Boite, format!("“{start}{}” → envoyé à {peer}", if cut { "…" } else { "" }));
            if let Some(d) = delivery_said(l) {
                self.valider(Genre::Boite, format!("  ⎿ {d}"));
            }
            self.discret = Some(format!("envoyé à {peer}"));
            self.messages.push(SessionMessage { header: format!("Message envoyé à @{peer}"), text: text.to_string() });
        } else {
            let head = format!("› Message de @{peer} : ");
            let body = if cut { format!("{start}… (Ctrl-O pour tout lire)") } else { start };
            self.valider_avec_tete(Genre::Boite, &head, &body);
            self.discret = Some(format!("message de @{peer}"));
            self.messages.push(SessionMessage { header: format!("› Message de @{peer}"), text: text.to_string() });
        }
        self.openables.push(Openable::Message(self.messages.len() - 1));
    }

    /// Une note du terminal lui-même (une coupure du flux, un refus).
    pub fn note(&mut self, t: &str) {
        self.clore();
        self.valider(Genre::Note, format!("[tty] {t}"));
    }

    /// Une touche : rend l'action qu'elle demande.
    /// An Échap was seen elsewhere at `now` (the viewer closed): its repeats are not new presses here.
    pub fn escape_seen(&mut self, now: Instant) {
        self.escape_at = Some(now);
    }

    /// A key at `now` (the time a held Échap's repeats are judged by).
    pub fn touche_a(&mut self, t: Touche, now: Instant) -> Option<Action> {
        // **One press, one action** (23 Nov. 2026): the terminal gives a held key's repeats as new presses; an
        // Échap within ESCAPE_REPEAT of the last one is a repeat, and each repeat keeps the window open.
        if t == Touche::Echap {
            let repeat = self.escape_at.is_some_and(|p| now.saturating_duration_since(p) < ESCAPE_REPEAT);
            self.escape_at = Some(now);
            if repeat {
                return None;
            }
        }
        self.touche(t)
    }

    pub fn touche(&mut self, t: Touche) -> Option<Action> {
        // Les candidats d'une complétion se disent jusqu'à la touche suivante.
        if t != Touche::Tab {
            self.propositions = None;
        }
        match t {
            // Un accord attend et rien n'est tapé : `o` accorde, `n` refuse, ← → choisissent le
            // bouton, Entrée valide le choix (Oui d'avance). **Minuscules seules** (essais du 21 nov.) :
            // une majuscule commence une phrase, « Ne commite pas… » ne refuse rien.
            Touche::Car(c @ ('o' | 'y' | 'n')) if self.saisie.est_vide() && self.accord_en_cours().is_some() => self.repondre_accord(matches!(c, 'o' | 'y')),
            Touche::Gauche if self.saisie.est_vide() && self.accord_en_cours().is_some() => {
                self.non_pour = None;
                None
            }
            Touche::Droite if self.saisie.est_vide() && self.accord_en_cours().is_some() => {
                self.non_pour = self.accord_en_cours();
                None
            }
            Touche::Entree if self.saisie.est_vide() && self.accord_en_cours().is_some() => {
                let oui = self.non_pour != self.accord_en_cours();
                self.repondre_accord(oui)
            }
            Touche::Car(c) => {
                self.saisie.inserer(c.encode_utf8(&mut [0; 4]));
                None
            }
            Touche::Retour => {
                self.saisie.effacer_avant();
                None
            }
            Touche::Gauche => self.edite(crate::saisie::Saisie::gauche),
            Touche::Droite => self.edite(crate::saisie::Saisie::droite),
            Touche::Debut => self.edite(crate::saisie::Saisie::debut),
            Touche::Fin => self.edite(crate::saisie::Saisie::fin),
            Touche::Suppr => self.edite(crate::saisie::Saisie::effacer_apres),
            Touche::MotGauche => self.edite(crate::saisie::Saisie::mot_gauche),
            Touche::MotDroite => self.edite(crate::saisie::Saisie::mot_droite),
            Touche::EffacerMot => self.edite(crate::saisie::Saisie::effacer_mot_avant),
            Touche::EffacerDebut => self.edite(crate::saisie::Saisie::effacer_debut),
            Touche::EffacerFin => self.edite(crate::saisie::Saisie::effacer_fin),
            Touche::Haut => self.edite(crate::saisie::Saisie::monter),
            Touche::Bas => self.edite(crate::saisie::Saisie::descendre),
            Touche::Saut => self.edite(|s| s.inserer("\n")),
            Touche::Coller(texte) => self.edite(|s| s.inserer(&texte)),
            Touche::Entree => {
                let texte = self.saisie.prendre();
                if texte.trim().is_empty() {
                    return None;
                }
                // Une commande du terminal (`/…`, `!…`) n'est jamais envoyée à l'équipier (tty-13).
                let texte = match crate::commandes::lire(&texte) {
                    (Some(c), _) => return Some(Action::Commande(c)),
                    (None, envoi) => envoi.unwrap_or(texte),
                };
                // Ce que l'équipier attend passe avant : la saisie répond à une question. Une approbation
                // ne prend qu'un oui ou un non (o / n, les boutons) : un texte tapé pendant qu'elle attend
                // part comme un message, et elle reste dite (essais du 21 nov.).
                if let Some(attente) = self.boite.premiere().cloned().filter(|a| a.kind != "approval") {
                    self.clore();
                    self.valider_avec_tete(Genre::Boite, "› ", &texte);
                    self.retenir_l_envoi(&texte);
                    return Some(Action::Repondre { attente, texte, accord: None });
                }
                let genre = self.genre_d_envoi();
                self.demande_posee = true;
                self.clore();
                self.valider_avec_tete(Genre::Boite, "› ", &texte);
                self.retenir_l_envoi(&texte);
                if !self.turn_in_flight {
                    self.attente_depuis = Instant::now();
                }
                self.turn_in_flight = true;
                Some(Action::Envoyer(texte, genre))
            }
            // Échap stops a turn, never the session; at rest it sends nothing: a stop with no turn running
            // would stop the next one before it starts (23 Nov. 2026).
            // Typed text is emptied first, and nothing else (23 Nov. 2026).
            Touche::Echap if !self.saisie.est_vide() => self.edite(crate::saisie::Saisie::vider),
            Touche::Echap if self.turn_running() => Some(Action::Arreter),
            Touche::Echap => None,
            // Une saisie en cours se vide d'abord, comme dans un shell.
            Touche::CtrlC if !self.saisie.est_vide() => self.edite(crate::saisie::Saisie::vider),
            // While the teammate works, Ctrl-C stops the turn, not the session (a trial of the view, 23 Nov. 2026).
            // **Quitting always works** (24 Nov. 2026: a turn the view never saw end kept every Ctrl-C a stop): while the
            // turn does not move, the second Ctrl-C says how to quit, and the third quits.
            Touche::CtrlC if self.turn_running() => {
                self.ctrl_c_in_turn = self.ctrl_c_in_turn.saturating_add(1);
                match self.ctrl_c_in_turn {
                    1 => Some(Action::Arreter),
                    2 => {
                        self.note("le tour ne s'arrête pas encore : Ctrl-C une fois de plus pour quitter (Ctrl-D aussi)");
                        None
                    }
                    _ => Some(Action::Quitter),
                }
            }
            // At rest, a second Ctrl-C within two seconds quits; the first one says so.
            Touche::CtrlC if self.ctrl_c_at.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(2)) => Some(Action::Quitter),
            Touche::CtrlC => {
                self.ctrl_c_at = Some(Instant::now());
                self.note("Ctrl-C encore pour quitter (Ctrl-D aussi)");
                None
            }
            Touche::CtrlO if !self.openables.is_empty() => Some(Action::Ouvrir),
            Touche::CtrlO => {
                self.note("aucun appel d'outil à ouvrir");
                None
            }
            Touche::PageHaut | Touche::PageBas => None,
            Touche::Tab if self.saisie.est_vide() => None,
            Touche::Tab => Some(Action::Completer(self.saisie.texte()[..self.saisie.curseur()].to_string())),
            Touche::CtrlG if self.turn_running() => Some(Action::Arreter),
            Touche::CtrlG => None,
            Touche::CtrlV => Some(Action::PasteImage),
            Touche::CtrlD if self.saisie.est_vide() => Some(Action::Quitter),
            Touche::CtrlD => None,
        }
    }

    /// Applique une complétion : le début de la saisie jusqu'au curseur est
    /// remplacé, et les candidats se disent sur la ligne du haut.
    pub fn appliquer_completion(&mut self, c: crate::commandes::Completion) {
        self.saisie.remplacer_debut(&c.texte);
        self.propositions = (!c.candidats.is_empty()).then(|| c.candidats.join("  "));
    }

    /// **Une proposition de déclarations** (`PropositionChanged`, sujet `declarations`, tty-16) :
    /// `proposed` la met en attente, `applied` ou `rejected` l'en retire.
    pub fn proposition(&mut self, backend: &str, e: &Value) {
        let Some(id) = e["id"].as_u64() else { return };
        match e["change"].as_str() {
            Some("proposed") => {
                if !self.propositions_en_attente.iter().any(|p| p.backend == backend && p.id == id) {
                    let chemins = e["paths"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect();
                    self.propositions_en_attente.push(PropositionEnAttente { backend: backend.to_string(), id, chemins, acceptee: e["accepted"] != false });
                }
            }
            _ => self.propositions_en_attente.retain(|p| !(p.backend == backend && p.id == id)),
        }
    }

    /// Reprend les envois des séances d'avant (tty-13).
    pub fn reprendre_historique(&mut self, historique: Vec<String>) {
        self.saisie = crate::saisie::Saisie::avec_historique(historique);
    }

    /// **L'accord qui attend une réponse**, par sa clé : la demande de la boîte en tête si c'en
    /// est une, sinon la première proposition de déclarations quand la boîte n'attend rien.
    fn accord_en_cours(&self) -> Option<String> {
        if let Some(a) = self.boite.premiere() {
            return (a.kind == "approval").then(|| format!("boite:{}", a.id));
        }
        self.propositions_en_attente.first().map(|p| format!("proposition:{}:{}", p.backend, p.id))
    }

    /// Répond à l'accord en cours ; le prochain repartira sur Oui.
    fn repondre_accord(&mut self, oui: bool) -> Option<Action> {
        let cle = self.accord_en_cours()?;
        self.non_pour = None;
        self.clore();
        if cle.starts_with("boite:") {
            let attente = self.boite.premiere().cloned()?;
            return Some(Action::Repondre { attente, texte: if oui { "oui".into() } else { "non".into() }, accord: Some(oui) });
        }
        let p = self.propositions_en_attente.remove(0);
        self.valider_avec_tete(Genre::Boite, "› ", &format!("proposition ⟨{}⟩ : {}", p.id, if oui { "appliquer" } else { "rejeter" }));
        Some(Action::Proposition { backend: p.backend, id: p.id, appliquer: oui })
    }

    /// Les deux boutons d'un accord, le choisi entre crochets.
    fn boutons(&self) -> &'static str {
        if self.non_pour.is_some() && self.non_pour == self.accord_en_cours() {
            "  Oui   [ Non ]"
        } else {
            "[ Oui ]   Non  "
        }
    }

    /// Une édition de la saisie : aucune action.
    fn edite(&mut self, f: impl FnOnce(&mut crate::saisie::Saisie)) -> Option<Action> {
        f(&mut self.saisie);
        None
    }

    /// Le genre d'un envoi que fait le terminal lui-même (la sortie d'une
    /// commande `!`) : une demande s'il ouvre la tâche, une consigne ensuite.
    pub fn genre_d_un_envoi_du_terminal(&mut self) -> &'static str {
        let g = self.genre_d_envoi();
        self.demande_posee = true;
        g
    }

    /// Le genre de ligne de boîte qu'une saisie envoie.
    pub fn genre_d_envoi(&self) -> &'static str {
        if self.demande_posee { "instruction" } else { "request" }
    }

    /// Le cœur du thème, tel que le terminal sait le montrer.
    fn coeur(&self) -> String {
        match self.capacites.glyphes {
            Glyphes::Ascii => self.theme.ascii.coeur.clone(),
            _ => self.theme.animations.reflechit.coeur.clone(),
        }
    }

    /// Quelque chose attend ta réponse : la ligne d'état le dit, sans animation.
    fn attend_de_toi(&self) -> bool {
        !matches!(self.etat, Etat::Fini(_)) && self.boite.premiere().is_some() || self.accord_en_cours().is_some()
    }

    /// Le texte de la ligne d'état, sans son animation.
    pub fn ligne_d_etat(&self) -> String {
        let c = self.coeur();
        // Ce que l'équipier attend de toi passe avant tout autre état.
        // Un accord demandé se dit même le pas fini : la commande attend toujours.
        if !matches!(self.etat, Etat::Fini(_)) || self.accord_en_cours().is_some_and(|k| k.starts_with("boite:")) {
            if let Some(a) = self.boite.premiere() {
                let reste = match self.boite.attentes().len() {
                    1 => String::new(),
                    n => format!(" (+{})", n - 1),
                };
                return match a.kind.as_str() {
                    "approval" => {
                        let etat = a.state_said(crate::boite::now_ms()).map(|s| format!(" · {s}")).unwrap_or_default();
                        format!("{c} attend ton accord : {}{etat}  {}  ← → Entrée, ou o / n{reste}", a.asked(), self.boutons())
                    }
                    _ => format!("{c} attend ta réponse : {}{reste}", a.text.lines().next().unwrap_or_default()),
                };
            }
        }
        // Puis une proposition de déclarations qui attend (tty-16).
        if let Some(p) = self.propositions_en_attente.first() {
            let reste = match self.propositions_en_attente.len() {
                1 => String::new(),
                n => format!(" (+{})", n - 1),
            };
            let refus = if p.acceptee { "" } else { " — refusée par la validation" };
            return format!("{c} attend ton accord : proposition ⟨{}⟩ ({}){refus}  {}  ← → Entrée, ou o / n{reste}", p.id, p.chemins.join(", "), self.boutons());
        }
        match &self.etat {
            Etat::Reflechit | Etat::Ecrit => format!("{c} réfléchit…"),
            Etat::Agit(o) => format!("{c} agit : {o}"),
            _ if self.etat_hote.as_deref() == Some("error") => format!("{c} l'équipier s'est arrêté sur une erreur : Ctrl-O ou /journal pour voir"),
            Etat::Fini(_) if !self.repondu => format!("{c} il a fini sans répondre : redemande-lui, ou Ctrl-O pour voir ce qu'il a fait"),
            Etat::Attend | Etat::Fini(_) => format!("{c} à toi"),
        }
    }

    /// La ligne d'état à `maintenant` : l'animation quand l'état en a une, puis
    /// l'en-tête en sourdine à droite s'il tient.
    pub fn ligne_vivante(&self, largeur: usize, maintenant: Instant) -> Line<'static> {
        let mut ligne = match self.quelle().filter(|_| !self.attend_de_toi()) {
            // Le texte coule : il est le mouvement ; la ligne d'état n'en dit que le cœur. L'image
            // entière, figée, redite à chaque ligne qui monte, passait le plafond d'octets par
            // token (36,7 Ko pour 1 000, plafond 35 ; tty-2).
            Some(_) if self.etat == Etat::Ecrit => {
                let texte = anim::couleur(&self.theme.couleurs.texte, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default().add_modifier(Modifier::BOLD);
                Line::from(Span::styled(format!("{} …", self.coeur()), texte))
            }
            Some(q) => {
                // Ce qu'on attend, nommé à côté de l'animation (Lucie, 15 nov.).
                let n = maintenant.saturating_duration_since(self.attente_depuis).as_secs();
                let suite = match (&self.etat, &self.attente_dite) {
                    (Etat::Agit(o), Some(a)) if a.cause == "tool" => {
                        let cible = self.appels.last().and_then(|a| a.cible()).map(|c| format!(" {c}")).unwrap_or_default();
                        format!("{o}{cible} attend… ({} s)", maintenant.saturating_duration_since(a.depuis).as_secs())
                    }
                    (_, Some(a)) if a.cause == "model" => {
                        let ecoule = maintenant.saturating_duration_since(a.depuis);
                        match a.fenetre_ms {
                            Some(w) => format!("{} attend le fournisseur… (reprise dans {} s)", a.what, w.saturating_sub(ecoule.as_millis() as u64).div_ceil(1000)),
                            None => format!("{} attend le fournisseur… ({} s)", a.what, ecoule.as_secs()),
                        }
                    }
                    (_, Some(a)) => format!("{} attend… ({} s)", a.what, maintenant.saturating_duration_since(a.depuis).as_secs()),
                    _ => self.suite_du_travail(n),
                };
                let mut l = anim::ligne(&self.theme, q, self.image(maintenant), self.graine, self.capacites, &suite);
                // The thinking glimpsed beside the animation: its last words, muted and in italics (23 Nov. 2026).
                if self.thinking_live && self.etat == Etat::Reflechit && self.attente_dite.is_none() && !self.thinking.trim().is_empty() {
                    let occupe: usize = l.spans.iter().map(|s| colonnes(&s.content)).sum();
                    let libre = largeur.saturating_sub(occupe + 1);
                    let entete = colonnes(&self.entete);
                    let budget = if !self.entete.is_empty() && libre >= entete + 2 + 24 { libre - entete - 2 } else { libre };
                    // A station board by default; fixed with the steps shown or `--still` (23 Nov. 2026).
                    let vu = if self.montrer_etapes || self.still {
                        glimpse_of_thinking(&self.thinking, budget)
                    } else {
                        ticker_of_thinking(&self.thinking, budget, maintenant.saturating_duration_since(self.thinking_since))
                    };
                    if !vu.is_empty() {
                        let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
                        l.spans.push(Span::raw(" "));
                        l.spans.push(Span::styled(vu, sourdine.add_modifier(Modifier::ITALIC)));
                    }
                }
                l
            }
            None => {
                let rouge = anim::couleur(&self.theme.couleurs.texte, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default().add_modifier(Modifier::BOLD);
                let texte = self.ligne_d_etat();
                // A wide root's warning (« ⚠ … », up to the buttons) jumps to the eye: bright red, apart.
                let alerte = Style::default().fg(ratatui::style::Color::LightRed).add_modifier(Modifier::BOLD);
                let mut parts: Vec<Span<'static>> = Vec::new();
                let boutons = ["[ Oui ]", "[ Non ]"].iter().find_map(|b| texte.find(b).map(|i| (i, i + b.len())));
                let fin_du_texte = boutons.map_or(texte.len(), |(i, _)| i);
                match texte[..fin_du_texte].find(" ⚠ ") {
                    Some(w) => {
                        parts.push(Span::styled(texte[..w + 1].to_string(), rouge));
                        let avant_boutons = texte[w + 1..fin_du_texte].trim_end().len() + w + 1;
                        parts.push(Span::styled(texte[w + 1..avant_boutons].to_string(), alerte));
                        parts.push(Span::styled(texte[avant_boutons..fin_du_texte].to_string(), rouge));
                    }
                    None => parts.push(Span::styled(texte[..fin_du_texte].to_string(), rouge)),
                }
                match boutons {
                    Some((i, j)) if self.accord_en_cours().is_some() => {
                        parts.push(Span::styled(texte[i..j].to_string(), rouge.add_modifier(Modifier::REVERSED)));
                        parts.push(Span::styled(texte[j..].to_string(), rouge));
                    }
                    Some((i, _)) => parts.push(Span::styled(texte[i..].to_string(), rouge)),
                    None => {}
                }
                Line::from(parts)
            }
        };
        let occupe: usize = ligne.spans.iter().map(|s| colonnes(&s.content)).sum();
        // At the right, muted: the active context then the header, or the header alone when both do not fit.
        let avec_contexte = match (&self.context_said, self.entete.is_empty()) {
            (Some(c), true) => c.clone(),
            (Some(c), false) => format!("{c} · {}", self.entete),
            (None, _) => self.entete.clone(),
        };
        // While a tool runs, the turn's count, in words, in the muted part that the animation does not redraw
        // (23 Nov. 2026): never a bare number beside a command. On a full line the count stays: the header gives way
        // first, then the context (24 Nov. 2026: at 160 columns the header alone took its place).
        let compte = match &self.etat {
            Etat::Agit(o) if !matches!(o.as_str(), "step_done" | "report" | "edit_plan") => Some(format!("appel {} du tour", self.calls_this_turn.max(1))),
            _ => None,
        };
        let joindre = |parts: &[&str]| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        let contexte = self.context_said.clone().unwrap_or_default();
        let candidats: Vec<String> = match &compte {
            Some(c) => vec![joindre(&[c, &avec_contexte]), joindre(&[c, &contexte]), c.clone()],
            None => vec![avec_contexte.clone(), self.entete.clone()],
        };
        let droite = candidats.into_iter().find(|d| occupe + 2 + colonnes(d) <= largeur).unwrap_or_default();
        let entete = colonnes(&droite);
        if !droite.is_empty() && occupe + 2 + entete <= largeur {
            let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
            ligne.spans.push(Span::raw(" ".repeat(largeur - occupe - entete)));
            ligne.spans.push(Span::styled(droite, sourdine));
        }
        ligne
    }

    /// What the turn is doing, beside the animation: the tool and its target, or the model.
    fn suite_du_travail(&self, n: u64) -> String {
        match &self.etat {
            Etat::Agit(o) if matches!(o.as_str(), "step_done" | "report" | "edit_plan") => String::new(),
            Etat::Agit(o) => {
                let cible = self.appels.last().and_then(|a| a.cible()).map(|c| format!(" {c}")).unwrap_or_default();
                format!("{o}{cible} travaille… ({n} s)")
            }
            Etat::Attend if self.turn_in_flight && self.reviewing => format!("relecture du tour… ({n} s)"),
            Etat::Attend if self.turn_in_flight => format!("le modèle réfléchit… ({n} s)"),
            // « répond » only when text arrives, and then the text itself flows (23 Nov. 2026): until then it thinks.
            Etat::Reflechit => match &self.modele {
                Some(m) => format!("le modèle réfléchit… ({m}, {n} s)"),
                None => format!("le modèle réfléchit… ({n} s)"),
            },
            _ => String::new(),
        }
    }

    /// Dessine la zone vivante dans `zone` (trois lignes), à l'heure qu'il est.
    pub fn dessiner(&self, f: &mut Frame, zone: Rect) {
        self.dessiner_a(f, zone, Instant::now())
    }

    /// La hauteur que veut la zone vivante à `largeur` colonnes : le texte en
    /// cours, la ligne d'état, et la saisie sur au plus [`SAISIE_MAX`] lignes.
    pub fn hauteur_voulue(&self, largeur: u16) -> u16 {
        let n = self.saisie.lignes_affichees((largeur as usize).saturating_sub(2), SAISIE_MAX).lignes.len();
        2 + n as u16
    }

    /// Dessine la zone vivante telle qu'elle est à `maintenant`.
    pub fn dessiner_a(&self, f: &mut Frame, zone: Rect, maintenant: Instant) {
        let largeur = zone.width as usize;
        // La fin de la ligne en cours, si elle déborde (elle ne déborde pas : `couper`).
        let en_cours = queue(&self.en_cours, largeur);
        // La saisie sur les lignes qui restent (au plus SAISIE_MAX) ; vide, elle
        // dit comment passer à la ligne.
        let place = (zone.height as usize).saturating_sub(2).clamp(1, SAISIE_MAX);
        let a = self.saisie.lignes_affichees(largeur.saturating_sub(2), place);
        let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
        let mut saisie: Vec<Line> = Vec::new();
        if self.saisie.est_vide() {
            let aide = match (self.sous_tmux, self.maj_entree) {
                (true, _) => "sous tmux, Maj-Entrée envoie : Alt-Entrée pour la ligne (ou, dans tmux : set -g extended-keys on ; set -g extended-keys-format csi-u)",
                (false, true) => "Maj-Entrée : à la ligne",
                (false, false) => "Alt-Entrée : à la ligne",
            };
            saisie.push(Line::from(vec![Span::raw("› "), Span::styled(debut(aide, largeur.saturating_sub(3)), sourdine)]));
        } else {
            let n = a.lignes.len();
            for (i, l) in a.lignes.iter().enumerate() {
                let tete = if i == 0 && a.cachees_avant > 0 || i + 1 == n && a.cachees_apres > 0 && i > 0 {
                    "… "
                } else if i == 0 {
                    "› "
                } else {
                    "  "
                };
                saisie.push(Line::from(format!("{tete}{l}")));
            }
        }
        let haut = match (&self.propositions, &self.repli) {
            (None, _) if en_cours.is_empty() && self.discret.is_some() => {
                let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
                Line::from(Span::styled(debut(self.discret.as_deref().unwrap_or_default(), largeur), sourdine))
            }
            (Some(p), _) if en_cours.is_empty() => {
                let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
                Line::from(Span::styled(queue(p, largeur), sourdine))
            }
            (None, Some(r)) if en_cours.is_empty() => {
                let sourdine = anim::couleur(&self.theme.couleurs.sourdine, self.capacites.couleurs).map(|c| Style::default().fg(c)).unwrap_or_default();
                // La phrase et la commande ; trop étroit, la commande seule, entière.
                let tout = format!("{} : {}", r.phrase, r.commande);
                let dit = if colonnes(&tout) <= largeur { tout } else { queue(&r.commande, largeur) };
                Line::from(Span::styled(dit, sourdine))
            }
            _ => Line::from(en_cours),
        };
        let mut lignes = vec![haut, self.ligne_vivante(largeur, maintenant)];
        lignes.extend(saisie);
        f.render_widget(Paragraph::new(lignes), zone);
        let x = zone.x + ((2 + a.colonne) as u16).min(zone.width.saturating_sub(1));
        let y = zone.y + (2 + a.ligne as u16).min(zone.height.saturating_sub(1));
        f.set_cursor_position((x, y));
    }
}

/// A message exchanged with a Claude session, kept whole for Ctrl-O.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionMessage {
    pub header: String,
    pub text: String,
}

/// A token count said short, in French: `9,8 k`, `1 M`, `640`.
fn tokens_said(n: u64) -> String {
    if n >= 1_000_000 {
        let m = n as f64 / 1_000_000.0;
        if (m - m.round()).abs() < 0.1 { format!("{} M", m.round()) } else { format!("{m:.1} M").replace('.', ",") }
    } else if n >= 1000 {
        format!("{:.1} k", n as f64 / 1000.0).replace('.', ",")
    } else {
        n.to_string()
    }
}

/// **How long a text stays open after its run's end** without a new word: the relay of the run's end may pass its
/// last words (23 Nov. 2026).
const LATE_WORDS_SILENCE: Duration = Duration::from_millis(1500);

/// **A held Échap's repeats**: longer than a keyboard's first repeat delay (up to ~660 ms), shorter than two
/// deliberate presses.
const ESCAPE_REPEAT: Duration = Duration::from_millis(700);

/// **How long the ticker stays on a word**: about eight characters a second, a reading pace. Each step redraws the
/// whole window (about 50 bytes); a step by column every 200 ms cost 125.7 bytes a frame against the circle's 105.
const TICKER_MS: u128 = 700;

/// **The thinking as a station board**: a window of `budget` columns sliding over the whole thinking, one word every
/// [`TICKER_MS`], held at the end until more comes; wide characters are never cut.
fn ticker_of_thinking(t: &str, budget: usize, depuis: Duration) -> String {
    if budget < 8 {
        return String::new();
    }
    let flat = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let largeurs: Vec<(char, usize)> = flat.chars().map(|c| (c, colonnes(&c.to_string()))).collect();
    let total: usize = largeurs.iter().map(|(_, w)| w).sum();
    if total <= budget {
        return flat;
    }
    // The words' starts, in columns: the window steps from one to the next.
    let mut debuts = vec![0usize];
    let mut col = 0usize;
    for (i, (c, w)) in largeurs.iter().enumerate() {
        col += w;
        if *c == ' ' && i + 1 < largeurs.len() {
            debuts.push(col);
        }
    }
    // The last step sets the window on the text's very end, so its last words always show (a word may be cut on the
    // left, as on a station board).
    let pas = (depuis.as_millis() / TICKER_MS) as usize;
    let decalage = match debuts.get(pas) {
        Some(&d) if d < total - budget => d,
        _ => total - budget,
    };
    let (mut vu, mut avant, mut pris) = (String::new(), 0usize, 0usize);
    for (c, w) in largeurs {
        if avant < decalage {
            avant += w;
            continue;
        }
        if pris + w > budget {
            break;
        }
        pris += w;
        vu.push(c);
    }
    vu
}

/// **The glimpse of a thinking**: its last sentence on one line, its end kept when it is wider than `budget`.
fn glimpse_of_thinking(t: &str, budget: usize) -> String {
    if budget < 8 {
        return String::new();
    }
    let flat = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut phrase = flat.as_str();
    for (i, _) in flat.match_indices(['.', '!', '?', ':']).collect::<Vec<_>>().into_iter().rev() {
        let reste = flat[i + 1..].trim();
        if reste.chars().count() >= 12 {
            phrase = reste;
            break;
        }
    }
    if colonnes(phrase) <= budget {
        return phrase.to_string();
    }
    let mut fin: Vec<char> = Vec::new();
    let mut largeur = 1;
    for c in phrase.chars().rev() {
        let w = colonnes(&c.to_string());
        if largeur + w > budget {
            break;
        }
        largeur += w;
        fin.push(c);
    }
    format!("…{}", fin.into_iter().rev().collect::<String>())
}

/// What Ctrl-O can open: the index of a tool call, or of a session message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Openable {
    Call(usize),
    Message(usize),
    Document(usize),
}

/// How many characters of a session message the history shows before folding it.
const SESSION_FOLD: usize = 80;

/// The start of `text` the history shows (its first line, at most `max` characters), and whether it was cut.
fn fold(text: &str, max: usize) -> (String, bool) {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let more = lines.next().is_some();
    let start: String = first.chars().take(max).collect();
    let cut = more || first.chars().count() > max;
    (start, cut)
}

/// The delivery of a sent message, said in French; nothing when it was delivered with the sending.
fn delivery_said(l: &Value) -> Option<String> {
    match l["delivery"].as_str()? {
        "refused" => Some(match l["delivery_reason"].as_str() {
            Some(r) if !r.is_empty() => format!("refusé : {r}"),
            _ => "refusé".to_string(),
        }),
        "queued" => Some("en file".to_string()),
        "delivered" if l["kind"] == "delivery" => Some("remis".to_string()),
        _ => None,
    }
}

/// Un compte rendu sans le mot que l'hôte met devant la réponse d'un pas fini sans `step_done`
/// (« le pas N s'est terminé sans step_done ; sa réponse : … ») ; vide s'il n'y a que ce mot.
fn sans_mot_d_hote(t: &str) -> &str {
    let Some(reste) = t.strip_prefix("le pas ") else { return t };
    let Some(i) = reste.find(" s'est terminé sans step_done") else { return t };
    match reste[i..].split_once(" ; sa réponse : ") {
        Some((_, corps)) => corps,
        None => "",
    }
}

/// Deux textes égaux aux blancs près.
fn meme_texte(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}

/// Does `haystack` contain `needle`, up to whitespace?
fn contains_text(haystack: &str, needle: &str) -> bool {
    let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let needle = words(needle);
    !needle.is_empty() && words(haystack).contains(&needle)
}

/// Le début de `s` qui tient dans `max` colonnes, `…` en bout quand il est coupé : une
/// indication se lit par son début.
fn debut(s: &str, max: usize) -> String {
    if colonnes(s) <= max {
        return s.to_string();
    }
    let mut l = 0;
    let mut out = String::new();
    for c in s.chars() {
        let w = c.width().unwrap_or(0);
        if l + w + 1 > max {
            break;
        }
        l += w;
        out.push(c);
    }
    out.push('…');
    out
}

/// La fin de `s` qui tient dans `max` colonnes.
fn queue(s: &str, max: usize) -> String {
    let mut l = 0;
    let mut garde: Vec<char> = Vec::new();
    for c in s.chars().rev() {
        let w = c.width().unwrap_or(0);
        if l + w > max {
            break;
        }
        l += w;
        garde.push(c);
    }
    garde.into_iter().rev().collect()
}

/// The approval card's witnesses (lot 4 of the mode auto, 21 November 2026), in a file of their own.
#[cfg(test)]
mod card_tests;
/// Ctrl-C stops the turn, not the session (23 November 2026), in a file of its own.
#[cfg(test)]
mod ctrl_c_tests;
/// What changed is read in the view as in `--plain` (23 November 2026).
#[cfg(test)]
mod host_lines_tests;
/// The model's thinking glimpsed in the animation (23 November 2026).
#[cfg(test)]
mod thinking_tests;
/// A stopped turn says so (23 November 2026).
#[cfg(test)]
mod stopped_tests;
/// Échap stops the turn, never the session (23 November 2026).
#[cfg(test)]
mod escape_tests;
/// What a turn did, said truly (23 November 2026).
#[cfg(test)]
mod turn_calls_tests;
/// The active context, said quietly (23 November 2026).
#[cfg(test)]
mod context_tests;
/// By default the view shows what speaks to the user (23 November 2026).
#[cfg(test)]
mod quiet_tests;
/// The host's copy is never shown in a turn whose text was streamed (23 November 2026).
#[cfg(test)]
mod host_copy_tests;
#[cfg(test)]
mod repeated_conclusion_tests;
#[cfg(test)]
mod replay_order_tests;
/// The agent's text is not cut in two by its run's end (23 November 2026).
#[cfg(test)]
mod late_tokens_tests;
/// A note received during a turn is shown, marked (28 November 2026).
#[cfg(test)]
mod mid_turn_note_tests;
/// A notice for the user shows at once, apart (24 November 2026).
#[cfg(test)]
mod notice_tests;
/// Text and tool calls keep their order in the thread (23 November 2026).
#[cfg(test)]
mod interleave_tests;
/// The thinking scrolls like a station board (23 November 2026).
#[cfg(test)]
mod ticker_tests;
/// The view stays at work until the turn's ended (23 November 2026).
#[cfg(test)]
mod busy_tests;
/// The agent's text is seen as it is written (23 November 2026).
#[cfg(test)]
mod streamed_text_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::rgb;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    use ratatui::{Terminal, TerminalOptions, Viewport};
    use serde_json::json;

    /// Le texte de chaque ligne de la zone vivante et la position du curseur,
    /// relative à la zone, pour une zone de `hauteur` lignes.
    fn dessin(v: &Vue, largeur: u16, hauteur: u16) -> (Vec<String>, (u16, u16)) {
        let mut t = Terminal::with_options(TestBackend::new(largeur, hauteur + 3), TerminalOptions { viewport: Viewport::Inline(hauteur) }).unwrap();
        let instant = v.depuis;
        let mut zone = None;
        t.draw(|f| {
            zone = Some(f.area());
            v.dessiner_a(f, f.area(), instant)
        })
        .unwrap();
        let (buf, z) = (t.backend().buffer().clone(), zone.unwrap());
        let lignes = (0..z.height).map(|y| (0..z.width).map(|x| buf[(z.x + x, z.y + y)].symbol().to_string()).collect::<String>().trim_end().to_string()).collect();
        let p = t.get_cursor_position().unwrap();
        (lignes, (p.x - z.x, p.y - z.y))
    }

    fn tok(t: &str) -> Value {
        json!({ "evenement": { "kind": "Token", "text": t } })
    }

    #[test]
    fn streamed_text_validates_whole_lines_and_wraps_at_the_width() {
        let mut v = Vue::new(20, true);
        for t in ["Bonjour", " le", " monde.\nUne", " seconde", " ligne", " qui", " déborde", " de", " vingt."] {
            v.trame(&tok(t));
        }
        let lignes: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert_eq!(lignes, vec!["Bonjour le monde.", "Une seconde ligne", "qui déborde de"]);
        assert_eq!(v.en_cours, "vingt.");
        v.redimensionner(4);
        assert_eq!(v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>(), Vec::<String>::new(), "« vingt. » fait 6 colonnes, la largeur plancher est 8");
    }

    #[test]
    fn a_fenced_block_is_held_whole_until_its_closing_fence_then_validated_with_its_language() {
        let mut v = Vue::new(20, true);
        for t in ["Voici :\n```rust\nfn main() {\n", "    println!(\"une ligne bien plus longue que vingt colonnes\");\n", "}\n", "```\nFini."] {
            v.trame(&tok(t));
        }
        let lignes = v.prendre_lignes();
        assert_eq!(lignes.len(), 2, "{lignes:#?}");
        assert_eq!((lignes[0].genre, lignes[0].texte.as_str()), (Genre::Texte, "Voici :"));
        assert_eq!(lignes[1].genre, Genre::Code);
        assert_eq!(lignes[1].langue, "rust");
        assert_eq!(lignes[1].texte, "fn main() {\n    println!(\"une ligne bien plus longue que vingt colonnes\");\n}", "le code n'est pas coupé à la largeur");
        assert_eq!(v.en_cours, "Fini.");
        // Un bloc que le run laisse ouvert se valide à sa fin.
        v.trame(&tok("\n```py\nx = 1"));
        assert!(v.prendre_lignes().iter().all(|l| l.genre != Genre::Code), "ouvert : rien ne part encore");
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        let fin = v.prendre_lignes();
        assert!(fin.iter().any(|l| l.genre == Genre::Code && l.langue == "py" && l.texte == "x = 1"), "{fin:#?}");
    }

    #[test]
    fn the_states_follow_the_events_and_the_mailbox_ends() {
        let mut v = Vue::new(80, false);
        v.montrer_etapes = true; // l'historique entier, comme sous --etapes
        assert_eq!(v.genre_d_envoi(), "request");
        v.trame(&json!({ "evenement": { "kind": "LlmCall" } }));
        assert_eq!(v.etat, Etat::Reflechit);
        v.trame(&tok("salut"));
        assert_eq!(v.etat, Etat::Ecrit);
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file" } }));
        assert_eq!(v.etat, Etat::Agit("read_file".into()));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "ok": true, "ms": 3 } }));
        v.ligne_de_boite(&json!({ "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert_eq!(v.etat, Etat::Fini("fait sans plan".into()));
        let lignes: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert_eq!(lignes, vec!["salut", "» read_file", "  fait (3 ms)", "[hôte · fini] fait sans plan"]);
    }

    #[test]
    fn the_animation_follows_the_state_and_the_tool_policy() {
        let mut v = Vue::new(120, true);
        v.politiques(&json!({ "tools": [
            { "name": "read_file", "policy": { "read_files": true } },
            { "name": "edit_file", "policy": { "write_files": true } },
            { "name": "run_command", "policy": { "run_commands": true } }
        ] }));
        let t0 = Instant::now();
        let ligne = |v: &Vue, ms: u64| v.ligne_vivante(120, v.depuis + Duration::from_millis(ms)).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        assert_eq!(v.quelle(), Some(Quelle::Repos), "au repos, l'invite respire");
        assert!(ligne(&v, 0).starts_with("⁅ · ⁆ ⛧ ⁅ · ⁆ LE CERCLE T'ÉCOUTE..."), "{}", ligne(&v, 0));
        v.trame(&json!({ "evenement": { "kind": "LlmCall" } }));
        assert_eq!(v.quelle(), Some(Quelle::Reflechit));
        assert!(ligne(&v, 0).starts_with("⟪ ᚛ᚨᛒ ⛧ ᚜⸸‡ ⟫ INVOCATION DU CODE..."));
        assert!(ligne(&v, 150).starts_with("⟪ ᚨᛒᛟ ⛧ ⸸‡᚛ ⟫"), "une image toutes les 150 ms");
        assert_eq!(v.prochaine_image(v.depuis + Duration::from_millis(40)), Some(Duration::from_millis(110)));
        for (outil, attendu) in [("read_file", Quelle::Lit), ("edit_file", Quelle::Ecrit), ("run_command", Quelle::Ecrit), ("inconnu", Quelle::Lit)] {
            v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": outil } }));
            assert_eq!(v.quelle(), Some(attendu), "{outil}");
            assert!(ligne(&v, 0).ends_with(outil) || ligne(&v, 0).contains(&format!(" {outil}")), "le nom de l'outil suit l'animation : {}", ligne(&v, 0));
        }
        v.trame(&json!({ "evenement": { "kind": "Token", "text": "x" } }));
        assert_eq!(v.quelle(), Some(Quelle::Reflechit), "les tokens coulent : l'animation reste, figée");
        assert_eq!(v.prochaine_image(t0), None, "figée : aucune image de plus pendant que le texte coule");
        assert_eq!(ligne(&v, 0), ligne(&v, 900));
    }

    /// **Les couleurs du thème s'appliquent aux cellules** quand l'agent
    /// réfléchit : le cœur dans la couleur `texte` en gras, les runes dans le
    /// halo sombre, le libellé dans `texte` ; et rien de rouge de base.
    #[test]
    fn the_theme_colours_reach_the_cells_while_the_model_thinks() {
        let mut v = Vue::new(80, true);
        v.trame(&json!({ "evenement": { "kind": "LlmCall" } }));
        let mut t = Terminal::with_options(TestBackend::new(80, 6), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
        let instant = v.depuis;
        t.draw(|f| v.dessiner_a(f, f.area(), instant)).unwrap();
        let buf = t.backend().buffer().clone();
        let ligne = (0..buf.area.height).find(|y| (0..buf.area.width).any(|x| buf[(x, *y)].symbol() == "⛧")).expect("la ligne du Cercle");
        let cellule = |s: &str| (0..buf.area.width).map(|x| &buf[(x, ligne)]).find(|c| c.symbol() == s).unwrap_or_else(|| panic!("pas de {s}")).clone();
        let (texte, halo) = (rgb(&v.theme.couleurs.texte).unwrap(), rgb(v.theme.couleurs.halo.last().unwrap()).unwrap());
        assert_eq!(cellule("⛧").fg, Color::Rgb(texte.0, texte.1, texte.2), "le cœur");
        assert!(cellule("⛧").modifier.contains(Modifier::BOLD));
        assert_eq!(cellule("ᚨ").fg, Color::Rgb(halo.0, halo.1, halo.2), "une rune du cercle");
        assert_eq!(cellule("I").fg, Color::Rgb(texte.0, texte.1, texte.2), "le libellé INVOCATION");
        assert!((0..buf.area.width).all(|x| buf[(x, ligne)].fg != Color::Red), "plus de rouge de base sur la ligne du thème");
    }

    /// **La saisie s'édite au clavier** : flèches, Début et Fin, mots, effacements,
    /// historique, saut de ligne et collage d'un bloc ; et le curseur de l'écran
    /// est là où la saisie l'a mis.
    #[test]
    fn the_input_line_is_edited_with_the_keyboard_and_the_screen_cursor_follows() {
        let mut v = Vue::new(60, true);
        let tape = |v: &mut Vue, t: &str| t.chars().for_each(|c| assert_eq!(v.touche(Touche::Car(c)), None));
        tape(&mut v, "lis vue.rs");
        for _ in 0..6 {
            v.touche(Touche::Gauche);
        }
        tape(&mut v, "src/");
        v.touche(Touche::Fin);
        v.touche(Touche::MotGauche);
        v.touche(Touche::Suppr);
        tape(&mut v, "R");
        v.touche(Touche::Debut);
        v.touche(Touche::Droite);
        v.touche(Touche::Retour);
        tape(&mut v, "L");
        assert_eq!(v.saisie.texte(), "Lis src/vue.Rs");
        v.touche(Touche::Fin);
        v.touche(Touche::Saut);
        v.touche(Touche::Coller("puis\r\nrésume".into()));
        assert_eq!(v.saisie.texte(), "Lis src/vue.Rs\npuis\nrésume", "le collage garde ses sauts, rien ne part");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer("Lis src/vue.Rs\npuis\nrésume".into(), "instruction")));
        v.touche(Touche::Haut);
        assert_eq!(v.saisie.texte(), "Lis src/vue.Rs\npuis\nrésume", "↑ rappelle l'envoi");
        v.touche(Touche::EffacerDebut);
        v.touche(Touche::Haut);
        v.touche(Touche::EffacerFin);
        v.touche(Touche::EffacerMot);
        assert_eq!(v.saisie.texte(), "Lis src/vue.Rs\n\n", "Ctrl-W s'arrête au début de la ligne");
        v.touche(Touche::MotDroite);
        assert_eq!(v.touche(Touche::CtrlC), None, "Ctrl-C vide d'abord une saisie non vide");
        assert!(v.saisie.est_vide());
        // The turn sent above runs until its end: Ctrl-C stops it; once it ended, Ctrl-C is at rest again.
        assert_eq!(v.touche(Touche::CtrlC), Some(Action::Arreter), "le tour envoyé tourne : Ctrl-C l'arrête");
        v.ligne_de_boite(&serde_json::json!({ "from": "host", "kind": "ended", "text": "fait", "stopped": true, "by": "human", "landed": [] }));
        assert_eq!(v.touche(Touche::CtrlC), None, "puis, au repos, dit comment quitter");
        assert_eq!(v.touche(Touche::CtrlC), Some(Action::Quitter), "et un second quitte");

        // Le curseur de l'écran : « › » et une espace, puis la colonne de la saisie.
        let mut v = Vue::new(40, true);
        tape(&mut v, "漢字ab");
        v.touche(Touche::Gauche);
        let mut t = Terminal::with_options(TestBackend::new(40, 6), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
        let instant = v.depuis;
        let mut zone = None;
        t.draw(|f| {
            zone = Some(f.area());
            v.dessiner_a(f, f.area(), instant)
        })
        .unwrap();
        let z = zone.unwrap();
        let pos = t.get_cursor_position().unwrap();
        assert_eq!((pos.x - z.x, pos.y - z.y), (2 + 5, 2), "deux idéogrammes (4 colonnes), a, et le curseur avant b");
    }

    /// Une ligne de la boîte s'annonce en français, `[équipier · réponse]`, et
    /// son en-tête est marqué pour garder l'accent du thème.
    #[test]
    fn a_mailbox_line_is_announced_in_french_with_its_header_marked() {
        let mut v = Vue::new(80, true);
        v.ligne_de_boite(&json!({ "from": "teammate", "kind": "answer", "text": "le plan tient\net la suite" }));
        v.ligne_de_boite(&json!({ "from": "supervisor", "kind": "instruction", "text": "vas-y" }));
        v.ligne_de_boite(&json!({ "from": "teammate", "kind": "inédit", "text": "x" }));
        let l = v.prendre_lignes();
        let vus: Vec<(&str, &str)> = l.iter().map(|l| (&l.texte[..l.tete], &l.texte[l.tete..])).collect();
        assert_eq!(vus, vec![("", "le plan tient"), ("", "  et la suite"), ("[toi · consigne] ", "vas-y"), ("", "x")]);
    }

    /// **tty-9, vu à l'essai de Lucie** : une ligne de la boîte reçue deux fois
    /// (par la relecture et par le flux) ne s'écrit qu'une fois.
    #[test]
    fn a_mailbox_line_received_twice_is_written_once() {
        let mut v = Vue::new(80, true);
        let l = json!({ "id": "d/t:5", "from": "supervisor", "kind": "request", "text": "présente-toi" });
        v.ligne_de_boite(&l);
        v.trame(&json!({ "evenement": { "kind": "MailboxLine", "line": l } }));
        v.ligne_de_boite(&json!({ "id": "d/t:6", "from": "teammate", "kind": "report", "text": "voilà" }));
        let textes: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert_eq!(textes, vec!["[toi · demande] présente-toi", "voilà"]);
    }

    /// **tty-9** : la fin d'un run précédent, rejouée à l'ouverture, ne dit plus
    /// « fini » quand une demande l'a suivie : l'équipier va repartir.
    #[test]
    fn an_earlier_end_followed_by_a_request_is_no_longer_finished() {
        let mut v = Vue::new(80, true);
        v.ligne_de_boite(&json!({ "id": "d/t:4", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert!(matches!(v.etat, Etat::Fini(_)));
        v.ligne_de_boite(&json!({ "id": "d/t:5", "from": "supervisor", "kind": "request", "text": "encore" }));
        assert!(!matches!(v.etat, Etat::Fini(_)), "{}", v.ligne_d_etat());
    }

    /// **tty-9** : les genres que l'équipier écrit le plus se disent en français.
    #[test]
    fn the_teammate_kinds_are_all_in_french() {
        let mut v = Vue::new(120, true);
        v.montrer_etapes = true; // l'historique entier, comme sous --etapes
        for (i, k) in ["report", "step_done", "plan", "edit_plan", "error", "started", "note"].iter().enumerate() {
            v.ligne_de_boite(&json!({ "id": format!("d/t:{i}"), "from": "teammate", "kind": k, "text": "x" }));
        }
        let tetes: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte[..l.tete].to_string()).collect();
        assert_eq!(tetes, ["compte rendu", "étape faite", "plan", "plan revu", "erreur", "parti", "note"].iter().map(|k| format!("[équipier · {k}] ")).collect::<Vec<_>>());
    }

    /// **tty-9** : trop étroit pour la phrase, le repli garde sa commande
    /// entière plutôt qu'un bout de phrase coupé par le début.
    #[test]
    fn too_narrow_for_its_sentence_the_fallback_keeps_its_whole_command() {
        let mut v = Vue::new(110, true);
        let commande = "less /home/lucied/.local/state/rag3weaver/tty/seance-1794682347-581121.txt";
        v.repli = Some(Repli { phrase: "sous mosh, l'historique ne se relit pas au défilement".into(), commande: commande.into() });
        let mut t = Terminal::with_options(TestBackend::new(110, 6), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
        let instant = v.depuis;
        let mut zone = None;
        t.draw(|f| {
            zone = Some(f.area());
            v.dessiner_a(f, f.area(), instant)
        })
        .unwrap();
        let (buf, z) = (t.backend().buffer().clone(), zone.unwrap());
        let haut: String = (0..z.width).map(|x| buf[(z.x + x, z.y)].symbol().to_string()).collect::<String>().trim_end().to_string();
        assert!(haut.ends_with(commande), "{haut:?}");
        assert!(haut.starts_with("mosh") || haut.starts_with("less"), "rien de coupé par le début : {haut:?}");
    }

    /// **tty-10, au mot de Lucie** : la saisie s'écrit sur plusieurs lignes, la
    /// zone grandit avec elle, et le curseur de l'écran est sur la bonne ligne.
    #[test]
    fn a_multi_line_input_grows_the_live_zone_and_puts_the_cursor_on_its_line() {
        let mut v = Vue::new(40, true);
        assert_eq!(v.hauteur_voulue(40), 3, "vide : une ligne de saisie");
        "un".chars().for_each(|c| assert_eq!(v.touche(Touche::Car(c)), None));
        v.touche(Touche::Saut);
        "deux".chars().for_each(|c| assert_eq!(v.touche(Touche::Car(c)), None));
        assert_eq!(v.hauteur_voulue(40), 4);
        let (lignes, curseur) = dessin(&v, 40, 4);
        assert_eq!(&lignes[2..], &["› un".to_string(), "  deux".to_string()]);
        assert_eq!(curseur, (2 + 4, 3));
        for _ in 0..20 {
            v.touche(Touche::Saut);
        }
        assert_eq!(v.hauteur_voulue(40), 2 + SAISIE_MAX as u16, "au plus huit lignes de saisie");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer(format!("un\ndeux{}", "\n".repeat(20)), "instruction")));
        assert_eq!(v.hauteur_voulue(40), 3, "après l'envoi, la zone redescend");
    }

    /// La saisie vide dit, en sourdine, comment passer à la ligne : Maj-Entrée
    /// là où le terminal la distingue, Alt-Entrée sinon. Le curseur reste au début.
    #[test]
    fn the_empty_input_says_how_to_break_a_line() {
        let mut v = Vue::new(60, true);
        let (lignes, curseur) = dessin(&v, 60, 3);
        assert_eq!(lignes[2], "› Alt-Entrée : à la ligne");
        assert_eq!(curseur, (2, 2));
        v.maj_entree = true;
        assert_eq!(dessin(&v, 60, 3).0[2], "› Maj-Entrée : à la ligne");
        v.touche(Touche::Car('x'));
        assert_eq!(dessin(&v, 60, 3).0[2], "› x", "l'indication part dès qu'on tape");
        let mut t = Vue::new(60, true);
        t.sous_tmux = true;
        let mut t = Vue::new(140, true);
        t.sous_tmux = true;
        assert_eq!(dessin(&t, 140, 3).0[2], "› sous tmux, Maj-Entrée envoie : Alt-Entrée pour la ligne (ou, dans tmux : set -g extended-keys on ; set -g extended-keys-format csi-u)", "sous tmux, le dire, et dire le réglage qui l'ouvre");
        let mut e = Vue::new(60, true);
        e.sous_tmux = true;
        let etroit = dessin(&e, 60, 3).0[2].clone();
        assert!(etroit.starts_with("› sous tmux, Maj-Entrée envoie : Alt-Entrée") && etroit.ends_with('…'), "trop étroite, l'indication garde son début : {etroit:?}");
    }

    /// **tty-11** : un appel d'outil se numérote, garde ce qu'il a fait, et son
    /// aperçu suit sa fin dans l'historique.
    #[test]
    fn a_tool_call_is_numbered_kept_and_previewed() {
        let mut v = Vue::new(100, true);
        v.montrer_etapes = true; // l'historique entier, comme sous --etapes
        let result = "**src/a.rs** — lines 1-1 of 1\nScopes: x\n```\n00001| fn main() {}\n```";
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file", "call_id": "c1", "arguments": "{\"path\":\"src/a.rs\"}" } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "read_file", "call_id": "c1", "ok": true, "ms": 3, "bytes": 90, "result_excerpt": json!({ "result": result }).to_string() } }));
        let l = v.prendre_lignes();
        let vus: Vec<(Genre, &str, &str)> = l.iter().map(|l| (l.genre, l.langue.as_str(), l.texte.as_str())).collect();
        assert_eq!(vus, vec![(Genre::Outil, "", "» read_file src/a.rs"), (Genre::Outil, "", "  fait (3 ms)"), (Genre::Code, "rs", "fn main() {}")]);
        assert_eq!((v.appels.len(), v.appels[0].ok, v.appels[0].octets), (1, Some(true), Some(90)));
        assert_eq!(v.touche(Touche::CtrlO), Some(Action::Ouvrir));
        assert_eq!(Vue::new(80, true).touche(Touche::CtrlO), None, "sans appel, rien à ouvrir");
    }

    /// **tty-11, au mot de Lucie** : un bloc de code dans la boîte devient un bloc
    /// de code de sa langue, comme dans le texte du modèle.
    #[test]
    fn a_fenced_block_in_the_mailbox_is_a_code_block_of_its_language() {
        let mut v = Vue::new(100, true);
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "report", "text": "Voici :\n```typescript\nclass SomeClass {}\n```\nfin" }));
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "report", "text": "```rust\nfn a() {}\n```" }));
        let l = v.prendre_lignes();
        let vus: Vec<(Genre, &str, &str)> = l.iter().map(|l| (l.genre, l.langue.as_str(), l.texte.as_str())).collect();
        assert_eq!(vus, vec![
            (Genre::Boite, "", "Voici :"),
            (Genre::Code, "typescript", "class SomeClass {}"),
            (Genre::Boite, "", "  fin"),
            (Genre::Code, "rust", "fn a() {}"),
        ]);
    }

    /// **tty-13** : Entrée sur une commande `/` ou `!` la rend à la boucle,
    /// sans rien envoyer à l'équipier ; `//` part en texte, avec un seul `/`.
    #[test]
    fn enter_on_a_command_returns_it_and_sends_nothing() {
        use crate::commandes::Commande;
        let mut v = Vue::new(80, true);
        let tape = |v: &mut Vue, t: &str| t.chars().for_each(|c| { v.touche(Touche::Car(c)); });
        tape(&mut v, "/theme foret");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Commande(Commande::Theme(Some("foret".into())))));
        assert!(v.saisie.est_vide());
        tape(&mut v, "!ls -la");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Commande(Commande::Shell("ls -la".into()))));
        tape(&mut v, "//etc/hosts");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer("/etc/hosts".into(), "instruction")));
        assert!(v.prendre_lignes().iter().all(|l| !l.texte.contains("theme foret") && !l.texte.contains("ls -la")), "une commande ne s'écrit pas comme un envoi");
    }

    /// Tab demande la complétion de la saisie jusqu'au curseur ; la complétion
    /// remplace ce début, garde la suite, et ses candidats se disent sur la ligne
    /// du haut jusqu'à la touche suivante.
    #[test]
    fn tab_asks_a_completion_which_replaces_the_start_and_lists_its_candidates() {
        let mut v = Vue::new(80, true);
        "/theme cy suite".chars().for_each(|c| { v.touche(Touche::Car(c)); });
        for _ in 0.." suite".len() {
            v.touche(Touche::Gauche);
        }
        assert_eq!(v.touche(Touche::Tab), Some(Action::Completer("/theme cy".into())));
        v.appliquer_completion(crate::commandes::Completion { texte: "/theme cyb".into(), candidats: vec!["cyberpunk".into(), "cyborg".into()] });
        assert_eq!(v.saisie.texte(), "/theme cyb suite");
        assert_eq!(v.saisie.curseur(), "/theme cyb".len());
        assert_eq!(v.propositions.as_deref(), Some("cyberpunk  cyborg"));
        assert_eq!(dessin(&v, 80, 3).0[0], "cyberpunk  cyborg", "sur la ligne du haut");
        v.touche(Touche::Car('o'));
        assert_eq!(v.propositions, None, "la touche suivante les efface");
        assert_eq!(Vue::new(80, true).touche(Touche::Tab), None, "rien à compléter dans une saisie vide");
    }

    /// La sortie d'une commande `!`, revenue par la boîte en consigne, ne
    /// s'affiche pas une seconde fois : sa première ligne seule.
    #[test]
    fn the_output_of_a_bang_command_coming_back_by_the_mailbox_is_said_in_one_line() {
        let mut v = Vue::new(120, true);
        let c = crate::coquille::consigne("ls", std::path::Path::new("/tmp"), &crate::coquille::Resultat { code: Some(0), sortie: b"a\r\nb\r\n".to_vec() });
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "supervisor", "kind": "instruction", "text": c }));
        let l: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert_eq!(l, vec!["[toi · consigne] L'utilisateur a lancé la commande `ls` dans /tmp ; voici le retour (code 0) (la sortie, ci-dessus)"]);
    }

    /// **La prose à l'écran est la réponse seule** (Lucie, second essai du 15 nov.) : une étape
    /// faite, la fin du pas et les appels de plomberie (`report`, `step_done`, `suggest`) ne
    /// s'écrivent pas dans l'historique ; le dernier appel de travail se dit en sourdine sur la ligne
    /// du haut, sans verdict (Lucie : « "fait sans plan" veut rien dire pour l'user »). Le compte
    /// rendu garde sa place, et `--etapes` remontre tout.
    #[test]
    fn the_teammate_plumbing_stays_out_of_the_history_unless_asked() {
        let fil = |v: &mut Vue| {
            v.ligne_de_boite(&json!({ "id": "d/t:0", "from": "supervisor", "kind": "request", "text": "lis a.rs" }));
            v.ligne_de_boite(&json!({ "id": "d/t:0b", "from": "host", "kind": "report", "text": "tâche ouverte : branche agent/x" }));
            let result = "**src/a.rs** — lines 1-1 of 1\nScopes: x\n```\n00001| fn main() {}\n```";
            v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file", "call_id": "c0", "arguments": "{\"path\":\"src/a.rs\"}" } }));
            if !v.montrer_etapes {
                assert_eq!(v.discret.as_deref(), Some("» read_file src/a.rs"), "l'appel défile dans la zone vivante");
            }
            v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "read_file", "call_id": "c0", "ok": true, "ms": 3, "bytes": 90, "result_excerpt": json!({ "result": result }).to_string() } }));
            v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "report", "call_id": "c1", "arguments": "{\"text\":\"x\"}" } }));
            v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "report", "call_id": "c1", "ok": true, "ms": 0 } }));
            v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "report", "text": "Voici la réponse." }));
            v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "step_done", "call_id": "c2", "arguments": "{}" } }));
            v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "step_done", "call_id": "c2", "ok": true, "ms": 0 } }));
            v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "step_done", "text": "fait : rapport fait au superviseur" }));
            v.ligne_de_boite(&json!({ "id": "d/t:3", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        };
        let mut v = Vue::new(100, true);
        fil(&mut v);
        let l: Vec<String> = v.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert_eq!(l, vec!["[toi · demande] lis a.rs", "Voici la réponse."], "la demande et la réponse seules (Lucie)");
        assert_eq!(v.quelle(), Some(Quelle::Repos), "il a répondu : aucun verdict de l'hôte, l'invite respire");
        // Since a trial on 23 Nov. (« trop de bruit »), no tool line is left once the turn ended.
        assert_eq!(v.discret, None, "la ligne d'outil s'efface à la fin du tour");
        assert_eq!(v.appels.len(), 3, "les appels restent à Ctrl-O");
        assert!(!dessin(&v, 100, 3).0[0].contains("read_file"), "rien en sourdine sur la ligne du haut");

        let mut e = Vue::new(100, true);
        e.montrer_etapes = true;
        fil(&mut e);
        let l: Vec<String> = e.prendre_lignes().into_iter().map(|l| l.texte).collect();
        assert!(l.iter().any(|x| x.starts_with("» read_file")) && l.iter().any(|x| x == "fn main() {}") && l.iter().any(|x| x.starts_with("» report")) && l.iter().any(|x| x.starts_with("[équipier · étape faite]")) && l.iter().any(|x| x.starts_with("[hôte · fini]")) && l.iter().any(|x| x.starts_with("[hôte · compte rendu]")), "--etapes remontre tout : {l:?}");
    }

    /// **tty-16** : une proposition de déclarations attend un accord sur la ligne d'état ; `o`
    /// l'applique, `n` la rejette (la route de l'IDE) ; une demande d'accord de la boîte passe avant ;
    /// une proposition appliquée ou rejetée ailleurs (l'IDE) ne s'attend plus.
    #[test]
    fn a_declarations_proposal_waits_on_the_status_line_and_o_or_n_answers_it() {
        let mut v = Vue::new(120, true);
        let ev = |change: &str, id: u64| json!({ "kind": "PropositionChanged", "id": id, "change": change, "paths": ["backends/code/backend.json", "nodes/n.js"], "accepted": true });
        v.proposition("principal", &ev("proposed", 7));
        assert_eq!(v.ligne_d_etat(), "⛧ attend ton accord : proposition ⟨7⟩ (backends/code/backend.json, nodes/n.js)  [ Oui ]   Non    ← → Entrée, ou o / n");
        assert_eq!(v.touche(Touche::Car('o')), Some(Action::Proposition { backend: "principal".into(), id: 7, appliquer: true }));
        assert!(v.propositions_en_attente.is_empty(), "répondue, elle ne s'attend plus");
        v.proposition("principal", &ev("proposed", 8));
        assert_eq!(v.touche(Touche::Car('n')), Some(Action::Proposition { backend: "principal".into(), id: 8, appliquer: false }));

        v.proposition("principal", &ev("proposed", 9));
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "approval", "text": "commande en attente", "command": "cargo build" }));
        assert!(v.ligne_d_etat().contains("cargo build"), "une commande qui attend passe avant : {}", v.ligne_d_etat());
        v.proposition("principal", &ev("applied", 9));
        assert!(v.propositions_en_attente.is_empty(), "appliquée ailleurs, elle ne s'attend plus");
        assert_eq!(Vue::new(80, true).touche(Touche::Car('o')), None, "sans rien qui attende, o est une lettre");
        let mut f = Vue::new(120, true);
        f.trame(&json!({ "backend": "principal", "evenement": ev("proposed", 3) }));
        assert_eq!(f.propositions_en_attente.first().map(|p| (p.backend.as_str(), p.id)), Some(("principal", 3)), "par le flux, avec le backend de l'enveloppe");
    }

    /// Le repli (sous mosh, la commande qui relit le journal) se dit sur la
    /// ligne du texte en cours quand rien n'y passe, en sourdine, et garde sa fin
    /// (la commande) quand la largeur manque ; le texte en cours passe avant lui.
    #[test]
    fn the_fallback_shows_on_the_top_line_while_nothing_streams_and_keeps_its_command() {
        let ligne0 = |v: &Vue, largeur: u16| {
            let mut t = Terminal::with_options(TestBackend::new(largeur, 6), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
            let instant = v.depuis;
            let mut zone = None;
            t.draw(|f| {
                zone = Some(f.area());
                v.dessiner_a(f, f.area(), instant)
            })
            .unwrap();
            let (buf, z) = (t.backend().buffer().clone(), zone.unwrap());
            ((0..z.width).map(|x| buf[(z.x + x, z.y)].symbol().to_string()).collect::<String>().trim_end().to_string(), buf[(z.x, z.y)].fg)
        };
        let mut v = Vue::new(100, true);
        v.repli = Some(Repli { phrase: "sous mosh, l'historique ne se relit pas au défilement".into(), commande: "less /h/seance-1.txt".into() });
        let (texte, fg) = ligne0(&v, 100);
        assert_eq!(texte, "sous mosh, l'historique ne se relit pas au défilement : less /h/seance-1.txt");
        let s = rgb(&v.theme.couleurs.sourdine).unwrap();
        assert_eq!(fg, Color::Rgb(s.0, s.1, s.2), "en sourdine");
        assert!(ligne0(&v, 30).0.ends_with("less /h/seance-1.txt"), "{}", ligne0(&v, 30).0);
        v.trame(&tok("en cours"));
        assert_eq!(ligne0(&v, 100).0, "en cours", "le texte en cours passe avant le repli");
    }

    /// **Pour chaque thème embarqué**, ses couleurs atteignent les cellules du
    /// Cercle : son cœur dans `texte` en gras, un glyphe du cercle dans le halo
    /// sombre.
    #[test]
    fn every_theme_colours_its_circle_cells() {
        for nom in crate::theme::noms_du_depot() {
            let mut v = Vue::new(100, true);
            v.theme = crate::theme::Theme::du_depot(&nom);
            v.trame(&json!({ "evenement": { "kind": "LlmCall" } }));
            let mut t = Terminal::with_options(TestBackend::new(100, 6), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
            let instant = v.depuis;
            t.draw(|f| v.dessiner_a(f, f.area(), instant)).unwrap();
            let buf = t.backend().buffer().clone();
            let a = &v.theme.animations.reflechit;
            // Identify roles by their declared template positions, never by
            // colour/bold (the assertions below test those), or first symbol:
            // ruche uses the same ⬢ in the left halo and in the heart.
            assert_eq!(v.image(instant), 0);
            let adapt = |text: &str| text.chars().map(|c| v.theme.replis.get(&c.to_string()).cloned().unwrap_or_else(|| c.to_string())).collect::<String>();
            let coeur = adapt(&a.coeur);
            let glyphe = adapt(&a.glyphes[1]);
            let gauche = a.glyphes.iter().take(3).cloned().collect::<String>();
            let template = &a.gabarits[0];
            let prefix_coeur = template.split_once("{coeur}").expect("heart position").0.replace("{gauche}", &gauche);
            let prefix_glyphe = template.split_once("{gauche}").expect("left halo position").0.to_string() + &a.glyphes[0];
            let (x_coeur, x_glyphe) = (colonnes(&adapt(&prefix_coeur)) as u16, colonnes(&adapt(&prefix_glyphe)) as u16);
            assert_ne!(x_coeur, x_glyphe, "distinct semantic occurrences");
            let rows = (0..buf.area.height).filter(|y| buf[(x_coeur, *y)].symbol() == coeur && buf[(x_glyphe, *y)].symbol() == glyphe).collect::<Vec<_>>();
            assert_eq!(rows.len(), 1, "{nom}: unique animation row at declared positions");
            let (heart, halo_cell) = (&buf[(x_coeur, rows[0])], &buf[(x_glyphe, rows[0])]);
            eprintln!("[tty-theme-role] {}", json!({"theme":nom,"row":rows[0],"heart":{"x":x_coeur,"symbol":heart.symbol(),"fg":format!("{:?}",heart.fg)},"halo":{"x":x_glyphe,"symbol":halo_cell.symbol(),"fg":format!("{:?}",halo_cell.fg)}}));
            let (texte, halo) = (rgb(&v.theme.couleurs.texte).unwrap(), rgb(v.theme.couleurs.halo.last().unwrap()).unwrap());
            assert_eq!(heart.fg, Color::Rgb(texte.0, texte.1, texte.2), "{nom} : le cœur");
            assert!(heart.modifier.contains(Modifier::BOLD), "{nom}");
            assert_eq!(halo_cell.fg, Color::Rgb(halo.0, halo.1, halo.2), "{nom} : un glyphe du cercle");
        }
    }

    #[test]
    fn the_header_says_repo_branch_and_task_on_the_right_when_it_fits() {
        let mut v = Vue::new(80, true);
        v.entete = "rag3db · tty-3 · tâche parle".into();
        let texte = |v: &Vue, l: usize| v.ligne_vivante(l, v.depuis).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        let large = texte(&v, 80);
        assert!(large.starts_with("⁅ · ⁆ ⛧") && large.ends_with("rag3db · tty-3 · tâche parle"), "{large}");
        assert_eq!(colonnes(&large), 80);
        assert!(!texte(&v, 20).contains("rag3db"), "trop étroit : l'en-tête se tait");
        assert!(!large.contains("backend"));
    }

    /// **What the host says it waits for is named beside the animation** (tty-25, second half, 19 Nov.:
    /// the host's `Waiting {run, cause, what, since_ms, wait_ms?}` and `Resumed`). A tool that waits
    /// says « attend… » with the time it has waited, not « travaille… »; `Resumed` gives back the
    /// work. A model the provider holds back keeps the animation alive after its run has ended
    /// (« à toi » would be false) and says when it resumes.
    #[test]
    fn what_the_host_waits_for_is_named_beside_the_animation() {
        let mut v = Vue::new(120, true);
        let vivante = |v: &Vue, plus: u64| v.ligne_vivante(120, Instant::now() + Duration::from_secs(plus)).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        v.trame(&json!({ "evenement": { "kind": "RunStarted", "run": "agent-1" } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file", "call_id": "c1", "arguments": "{\"path\":\"README.md\"}" } }));
        assert!(vivante(&v, 0).contains("read_file README.md travaille…"), "{}", vivante(&v, 0));
        v.trame(&json!({ "evenement": { "kind": "Waiting", "run": "agent-1", "cause": "tool", "what": "read_file", "since_ms": 20000 } }));
        let dit = vivante(&v, 5);
        assert!(dit.contains("read_file README.md attend… (25 s)"), "the tool waits, since 20 s plus 5 : {dit}");
        v.trame(&json!({ "evenement": { "kind": "Resumed", "run": "agent-1", "cause": "tool", "waited_ms": 26000 } }));
        assert!(vivante(&v, 0).contains("read_file README.md travaille…"), "Resumed gives back the work : {}", vivante(&v, 0));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "call_id": "c1", "ok": true, "ms": 26000 } }));
        v.trame(&json!({ "evenement": { "kind": "RunFinished", "run": "agent-1", "ok": false } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        v.trame(&json!({ "evenement": { "kind": "Waiting", "run": "agent-1", "cause": "model", "what": "gemini-3.8-flash", "since_ms": 0, "wait_ms": 4000 } }));
        let dit = vivante(&v, 1);
        assert!(v.quelle().is_some() && !dit.contains("à toi"), "the animation stays while the provider holds the model back : {dit}");
        assert!(dit.contains("gemini-3.8-flash attend le fournisseur… (reprise dans 3 s)"), "{dit}");
        v.trame(&json!({ "evenement": { "kind": "Resumed", "run": "agent-1", "cause": "model", "waited_ms": 4000 } }));
        assert!(!vivante(&v, 0).contains("attend le fournisseur"), "{}", vivante(&v, 0));
    }

    /// **Un accord demandé est un état vivant** (Lucie, 15 nov. : « les accords demandés, je dois
    /// pas les voir défiler comme ça, ça doit être vivant ») : la demande se dit dans la zone
    /// vivante, même quand l'équipier s'anime, et ne s'écrit pas ; l'historique n'en garde qu'une
    /// ligne de résultat quand la réponse revient, qu'elle vienne du terminal ou d'ailleurs.
    #[test]
    fn an_approval_request_lives_in_the_live_zone_and_leaves_one_result_line() {
        let mut v = Vue::new(120, true);
        let vivante = |v: &Vue| v.ligne_vivante(120, v.depuis).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        let ecrites = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "run_command" } }));
        ecrites(&mut v);
        v.ligne_de_boite(&ligne_b(1, "teammate", "approval", json!({ "command": "git status" })));
        assert_eq!(ecrites(&mut v), Vec::<String>::new(), "la demande ne s'écrit pas");
        assert!(vivante(&v).starts_with("⛧ attend ton accord : git status  [ Oui ]"), "l'animation ne la recouvre pas : {}", vivante(&v));
        let Some(Action::Repondre { accord, .. }) = v.touche(Touche::Car('o')) else { panic!("o accorde") };
        assert_eq!(accord, Some(true));
        v.ligne_de_boite(&ligne_b(2, "supervisor", "answer", json!({ "reply_to": "a1/doc:1", "approved": true, "text": "oui" })));
        let apres = ecrites(&mut v);
        assert_eq!(apres.len(), 1, "une ligne de résultat : {apres:?}");
        assert!(apres[0].ends_with("accordé par toi : git status"), "{apres:?}");
        assert!(!vivante(&v).contains("accord"), "répondue, elle quitte la zone vivante : {}", vivante(&v));
        // Répondue ailleurs (l'IDE) : la même ligne de résultat.
        v.ligne_de_boite(&ligne_b(3, "teammate", "approval", json!({ "command": "rm -rf build" })));
        v.ligne_de_boite(&ligne_b(4, "supervisor", "answer", json!({ "reply_to": "a1/doc:3", "approved": false, "text": "non" })));
        let ailleurs = ecrites(&mut v);
        assert_eq!(ailleurs.len(), 1, "{ailleurs:?}");
        assert!(ailleurs[0].ends_with("refusé par toi : rm -rf build"), "{ailleurs:?}");
    }

    /// **Des boutons d'accord au clavier** (Lucie, 15 nov. : « faut pouvoir avoir "boutons" de
    /// validation qu'on peut accéder aux flèches du clavier, avec pré-sélectionné oui quand y a un
    /// choix ») : Oui est choisi d'avance, ← et → changent le choix, Entrée le valide ; `o` et `n`
    /// restent des raccourcis ; le bouton choisi est en vidéo inverse ; une nouvelle demande repart
    /// sur Oui. Une proposition de déclarations a les mêmes boutons.
    #[test]
    fn approval_buttons_answer_with_the_arrows_and_enter_yes_preselected() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&ligne_b(1, "teammate", "approval", json!({ "command": "cargo build" })));
        assert_eq!(v.ligne_d_etat(), "⛧ attend ton accord : cargo build  [ Oui ]   Non    ← → Entrée, ou o / n");
        let inverse = |v: &Vue| v.ligne_vivante(120, v.depuis).spans.iter().filter(|s| s.style.add_modifier.contains(Modifier::REVERSED)).map(|s| s.content.to_string()).collect::<Vec<_>>();
        assert_eq!(inverse(&v), vec!["[ Oui ]".to_string()]);
        assert_eq!(v.touche(Touche::Droite), None);
        assert!(v.ligne_d_etat().contains("  Oui   [ Non ]"), "{}", v.ligne_d_etat());
        assert_eq!(inverse(&v), vec!["[ Non ]".to_string()]);
        let Some(Action::Repondre { accord, .. }) = v.touche(Touche::Entree) else { panic!("Entrée valide le choix") };
        assert_eq!(accord, Some(false));
        v.ligne_de_boite(&ligne_b(2, "supervisor", "answer", json!({ "reply_to": "a1/doc:1", "approved": false })));
        v.ligne_de_boite(&ligne_b(3, "teammate", "approval", json!({ "command": "ls" })));
        assert!(v.ligne_d_etat().contains("[ Oui ]"), "une nouvelle demande repart sur Oui : {}", v.ligne_d_etat());
        v.ligne_de_boite(&json!({ "id": "a1/doc:3b", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert!(v.ligne_d_etat().contains("attend ton accord : ls"), "le pas fini, la demande se dit encore : {}", v.ligne_d_etat());
        v.touche(Touche::Droite);
        v.touche(Touche::Gauche);
        let Some(Action::Repondre { accord, .. }) = v.touche(Touche::Entree) else { panic!("Entrée valide le choix") };
        assert_eq!(accord, Some(true));
        v.ligne_de_boite(&ligne_b(4, "supervisor", "answer", json!({ "reply_to": "a1/doc:3", "approved": true })));
        // Une proposition : les mêmes boutons, Entrée sur Oui l'applique.
        v.proposition("principal", &json!({ "kind": "PropositionChanged", "id": 7, "change": "proposed", "paths": ["nodes/n.js"], "accepted": true }));
        assert_eq!(v.ligne_d_etat(), "⛧ attend ton accord : proposition ⟨7⟩ (nodes/n.js)  [ Oui ]   Non    ← → Entrée, ou o / n");
        assert_eq!(v.touche(Touche::Entree), Some(Action::Proposition { backend: "principal".into(), id: 7, appliquer: true }));
        // Sans rien qui attende, les flèches sont celles de la saisie.
        assert_eq!(v.touche(Touche::Entree), None);
    }

    /// **L'animation dès que l'équipier part** (Lucie, 15 nov. : « j'ai plus la petite animation de
    /// chargement ») : l'hôte n'émet `LlmCall` qu'au retour du modèle (il porte `ms` et `finish`) ;
    /// entre `RunStarted` et lui, l'équipier réfléchit déjà. Relu sur le flux de sa tâche atelier :
    /// une consigne après la fin du pas, `RunStarted`, puis rien pendant tout le premier appel.
    #[test]
    fn a_run_that_starts_plays_the_thinking_animation_until_its_first_model_answer() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "supervisor", "kind": "instruction", "text": "encore" }));
        // Since a trial on 23 Nov., a turn runs from its request to its ended, even before its run starts.
        assert_eq!(v.quelle(), Some(Quelle::Reflechit), "la consigne posée : le tour tourne");
        v.trame(&json!({ "evenement": { "kind": "RunStarted", "name": "chat:x" } }));
        assert_eq!(v.quelle(), Some(Quelle::Reflechit), "parti, il réfléchit : {}", v.ligne_d_etat());
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "step_done" } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "step_done", "ok": true } }));
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        assert_eq!(v.quelle(), Some(Quelle::Reflechit), "le run fini, le tour se relit jusqu'à son ended : {}", v.ligne_d_etat());
        v.ligne_de_boite(&json!({ "id": "d/t:3", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert_ne!(v.quelle(), Some(Quelle::Reflechit), "au ended, plus au travail : {}", v.ligne_d_etat());
    }

    /// **Jamais un mot d'état nu** (Lucie, 15 nov. : « pourquoi ça m'écrit "attend", c'est
    /// horrible, on doit jamais voir "attend" comme ça : que des animations de chargement ou bien
    /// des trucs vivants ») : quand l'équipier travaille, l'animation du thème ; quand le tour est à
    /// elle, l'animation de repos ; s'il a fini sans répondre, une phrase qui lui dit quoi faire.
    #[test]
    fn the_status_line_never_shows_a_bare_state_word() {
        let mut v = Vue::new(120, true);
        let vivante = |v: &Vue| v.ligne_vivante(120, v.depuis).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        let nu = |t: &str| ["attend", "fini", "fait sans plan", "écrit", "réfléchit"].iter().any(|m| t.contains(m));
        assert_eq!(v.quelle(), Some(Quelle::Repos), "au départ, l'invite respire : {}", vivante(&v));
        assert!(vivante(&v).contains("LE CERCLE T'ÉCOUTE") && !nu(&vivante(&v)), "{}", vivante(&v));
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "supervisor", "kind": "request", "text": "lis a.rs" }));
        v.trame(&json!({ "evenement": { "kind": "RunStarted" } }));
        v.trame(&json!({ "evenement": { "kind": "Token", "text": "Je " } }));
        assert_eq!(v.quelle(), Some(Quelle::Reflechit), "le modèle qui écrit s'anime aussi : {}", vivante(&v));
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "report", "text": "Voici." }));
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        v.ligne_de_boite(&json!({ "id": "d/t:3", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert_eq!(v.quelle(), Some(Quelle::Repos), "il a répondu : le tour est à elle, l'invite respire : {}", vivante(&v));
        assert!(!nu(&vivante(&v)), "{}", vivante(&v));
        // Fini sans rien dire : une phrase à elle, pas un mot machine.
        v.ligne_de_boite(&json!({ "id": "d/t:4", "from": "supervisor", "kind": "instruction", "text": "encore" }));
        v.trame(&json!({ "evenement": { "kind": "RunStarted" } }));
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        v.ligne_de_boite(&json!({ "id": "d/t:5", "from": "host", "kind": "ended", "text": "fait sans plan" }));
        assert_eq!(v.quelle(), None);
        assert_eq!(vivante(&v), "⛧ il a fini sans répondre : redemande-lui, ou Ctrl-O pour voir ce qu'il a fait");
        // En erreur : une phrase aussi.
        let mut e = Vue::new(120, true);
        e.etat_de_l_hote(Some("error".into()));
        assert_eq!(vivante(&e), "⛧ l'équipier s'est arrêté sur une erreur : Ctrl-O ou /journal pour voir");
    }

    /// **Ce qu'on attend, nommé à côté de l'animation** (Lucie, 15 nov. : « je veux voir
    /// l'animation et comprendre ce qu'il attend exactement ») : le modèle qui répond, avec son nom
    /// et le temps écoulé ; l'outil qui travaille, avec sa cible et son temps.
    #[test]
    fn what_is_awaited_is_named_beside_the_animation() {
        let mut v = Vue::new(160, true);
        let a = |v: &Vue, s: u64| v.ligne_vivante(160, v.attente_depuis + Duration::from_secs(s)).spans.iter().map(|s| s.content.to_string()).collect::<String>();
        v.trame(&json!({ "evenement": { "kind": "RunStarted" } }));
        assert!(a(&v, 12).ends_with(" le modèle réfléchit… (12 s)"), "{}", a(&v, 12));
        v.trame(&json!({ "evenement": { "kind": "LlmCall", "model": "google/gemini-3.8-flash", "ms": 2457 } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "run_command", "arguments": "{\"command\":\"cargo check\"}" } }));
        // The turn's count sits at the right, muted (23 Nov. 2026).
        assert!(a(&v, 40).contains(" run_command cargo check travaille… (40 s)") && a(&v, 40).ends_with("appel 1 du tour"), "{}", a(&v, 40));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "run_command", "ok": true, "ms": 40_000 } }));
        assert!(a(&v, 3).ends_with(" le modèle réfléchit… (gemini-3.8-flash, 3 s)"), "{}", a(&v, 3));
    }

    /// **La réponse s'affiche une fois** (essai de Lucie sur l'atelier, 15 nov. : trois fois le même
    /// bilan) : le texte streamé est la réponse ; les copies que l'hôte pose dans la boîte à la fin
    /// du pas (le texte nu, puis « le pas N s'est terminé sans step_done ; sa réponse : … ») ne se
    /// réaffichent pas quand elles sont identiques ; ce préfixe est un mot d'hôte, jamais à l'écran.
    #[test]
    fn the_answer_streamed_is_not_shown_again_by_the_copies_of_the_end_of_the_step() {
        let mut v = Vue::new(120, true);
        let ecrites = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "supervisor", "kind": "request", "text": "essaie tes outils" }));
        v.trame(&json!({ "evenement": { "kind": "RunStarted" } }));
        for t in ["Bilan du test", " des outils :\n", "tout passe.\n"] {
            v.trame(&json!({ "evenement": { "kind": "Token", "text": t } }));
        }
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        ecrites(&mut v);
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "report", "text": "Bilan du test des outils :\ntout passe." }));
        v.ligne_de_boite(&json!({ "id": "d/t:3", "from": "teammate", "kind": "report", "text": "le pas 2 s'est terminé sans step_done ; sa réponse : Bilan du test des outils :\ntout passe." }));
        assert_eq!(ecrites(&mut v), Vec::<String>::new(), "la réponse est déjà à l'écran");
        // The turn ends at its ended (23 Nov. 2026).
        v.ligne_de_boite(&json!({ "id": "d/t:3b", "from": "host", "kind": "ended", "text": "fait" }));
        assert_eq!(v.quelle(), Some(Quelle::Repos), "il a répondu");
        // Une réponse que le texte n'a pas dite s'écrit, sans le mot de l'hôte.
        v.ligne_de_boite(&json!({ "id": "d/t:4", "from": "teammate", "kind": "report", "text": "le pas 3 s'est terminé sans step_done ; sa réponse : Autre chose." }));
        assert_eq!(ecrites(&mut v), vec!["Autre chose.".to_string()]);
        v.ligne_de_boite(&json!({ "id": "d/t:5", "from": "teammate", "kind": "report", "text": "le pas 4 s'est terminé sans step_done ni réponse" }));
        assert_eq!(ecrites(&mut v), Vec::<String>::new(), "un mot d'hôte seul ne s'écrit pas");
    }

    /// La vue retient le dernier nom de l'agent vu sur ses lignes (`/nom` seul le dit).
    #[test]
    fn the_view_keeps_the_last_agent_name_seen() {
        let mut v = Vue::new(120, true);
        assert_eq!(v.nom_de_l_agent(), None);
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "report", "text": "x", "name": "Algareth" }));
        assert_eq!(v.nom_de_l_agent(), Some("Algareth"));
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "supervisor", "kind": "request", "text": "y", "name": "Lucie" }));
        assert_eq!(v.nom_de_l_agent(), Some("Algareth"), "seules les lignes de l'agent le nomment");
    }

    /// **Une demande s'écrit une fois** (essai réel de /nom, 16 nov.) : ce que tu envoies s'écrit tout
    /// de suite (« › … ») ; la ligne que la boîte en rend ne se réécrit pas. Une ligne de toi venue
    /// d'ailleurs (l'IDE), qui n'a pas été tapée ici, s'écrit.
    #[test]
    fn what_you_send_is_written_once_even_when_the_mailbox_gives_it_back() {
        let mut v = Vue::new(120, false);
        let ecrites = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        for c in "lis a.rs".chars() {
            v.touche(Touche::Car(c));
        }
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer("lis a.rs".into(), "request")));
        assert_eq!(ecrites(&mut v), vec!["› lis a.rs".to_string()]);
        v.ligne_de_boite(&json!({ "id": "d/t:0", "from": "supervisor", "kind": "request", "text": "lis a.rs" }));
        assert_eq!(ecrites(&mut v), Vec::<String>::new(), "la boîte la rend : déjà écrite");
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "supervisor", "kind": "instruction", "text": "depuis l'IDE" }));
        assert_eq!(ecrites(&mut v), vec!["[toi · consigne] depuis l'IDE".to_string()], "venue d'ailleurs, elle s'écrit");
    }

    /// **The host's copy is known by its field** (`origin: "host_copy"`, on master since 18 nov.): it carries the
    /// model's last answer only, so it is not shown again when the text streamed over the run contains it (the
    /// run may have said « Je lis le fichier. » before a tool and « Voici la réponse. » after); with nothing
    /// streamed (a terminal opened later), it is shown as the agent's answer.
    #[test]
    fn the_host_copy_is_known_by_its_field_and_not_shown_again_when_streamed() {
        let mut v = Vue::new(120, true);
        let written = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "supervisor", "kind": "request", "text": "lis a.rs" }));
        v.trame(&json!({ "evenement": { "kind": "RunStarted" } }));
        v.trame(&json!({ "evenement": { "kind": "Token", "text": "Je lis le fichier.\n" } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file", "arguments": "{\"path\":\"a.rs\"}" } }));
        v.trame(&json!({ "evenement": { "kind": "ToolCallFinished", "tool": "read_file", "ok": true, "ms": 3 } }));
        v.trame(&json!({ "evenement": { "kind": "Token", "text": "Voici la réponse.\n" } }));
        v.trame(&json!({ "evenement": { "kind": "RunFinished" } }));
        // The text closes after a silence once its run ended (23 Nov. 2026).
        v.tick(Instant::now() + Duration::from_secs(5));
        written(&mut v);
        v.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "report", "origin": "host_copy", "text": "Voici la réponse." }));
        assert_eq!(written(&mut v), Vec::<String>::new(), "the copy of the last answer, already streamed");
        // A terminal opened after the run: nothing streamed, the copy is the answer.
        let mut late = Vue::new(120, true);
        late.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "report", "origin": "host_copy", "text": "Voici la réponse." }));
        assert_eq!(written(&mut late), vec!["Voici la réponse.".to_string()]);
    }

    fn session_line(id: &str, direction: &str, peer: &str, text: &str, extra: Value) -> Value {
        let mut l = json!({ "id": id, "from": "session", "kind": "message", "direction": direction, "peer": peer, "text": text });
        if let (Some(o), Some(e)) = (l.as_object_mut(), extra.as_object()) {
            for (k, v) in e {
                o.insert(k.clone(), v.clone());
            }
        }
        l
    }

    /// **A message received from a Claude session is folded** (vision of 16 nov., c7's decision): one line
    /// in the history, « › Message de @<peer> : <its start>… (Ctrl-O pour tout lire) » when it is longer than
    /// that line, whole when it fits; its arrival also on the muted top line.
    #[test]
    fn a_received_session_message_is_folded_with_a_hint_to_open_it() {
        let mut v = Vue::new(120, true);
        let written = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        let long = format!("ED → c7 : la tête corrigée de l'écrivain est 5081d2281, {}\net une seconde ligne", "x".repeat(100));
        v.ligne_de_boite(&session_line("s/1", "in", "everything declarative", &long, json!({})));
        let lines = written(&mut v);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].starts_with("› Message de @everything declarative : ED → c7 : la tête corrigée"), "{lines:?}");
        assert!(lines[0].ends_with("… (Ctrl-O pour tout lire)"), "{lines:?}");
        assert_eq!(v.discret.as_deref(), Some("message de @everything declarative"));
        v.ligne_de_boite(&session_line("s/2", "in", "rag3db-5a", "à toi", json!({})));
        assert_eq!(written(&mut v), vec!["› Message de @rag3db-5a : à toi".to_string()], "short: whole, no hint");
        v.ligne_de_boite(&session_line("s/2", "in", "rag3db-5a", "à toi", json!({})));
        assert_eq!(written(&mut v), Vec::<String>::new(), "a line is written once");
    }

    /// **A message the agent sends says where it went**, then its delivery: « “<start>…” → envoyé à <peer> »,
    /// a later `delivery` line (reply_to the send) says « ⎿ refusé : <reason> » or « ⎿ en file »; delivered
    /// with the send says nothing more.
    #[test]
    fn a_sent_session_message_says_where_it_went_and_its_delivery() {
        let mut v = Vue::new(120, true);
        let written = |v: &mut Vue| v.prendre_lignes().into_iter().map(|l| l.texte).collect::<Vec<_>>();
        v.ligne_de_boite(&session_line("s/3", "out", "rag3db-5a", "prêt : cx-tty-21-4", json!({ "delivery": "delivered", "name": "Algareth" })));
        assert_eq!(written(&mut v), vec!["“prêt : cx-tty-21-4” → envoyé à rag3db-5a".to_string()]);
        assert_eq!(v.discret.as_deref(), Some("envoyé à rag3db-5a"));
        v.ligne_de_boite(&session_line("s/4", "out", "banc", &"y".repeat(200), json!({})));
        let lines = written(&mut v);
        assert!(lines[0].starts_with("“yyyy") && lines[0].ends_with("…” → envoyé à banc"), "{lines:?}");
        v.ligne_de_boite(&json!({ "id": "s/5", "from": "session", "kind": "delivery", "reply_to": "s/4", "peer": "banc", "delivery": "refused", "delivery_reason": "la session dort" }));
        assert_eq!(written(&mut v), vec!["  ⎿ refusé : la session dort".to_string()]);
        v.ligne_de_boite(&json!({ "id": "s/6", "from": "session", "kind": "delivery", "reply_to": "s/4", "peer": "banc", "delivery": "queued" }));
        assert_eq!(written(&mut v), vec!["  ⎿ en file".to_string()]);
    }

    /// **Ctrl-O opens a message whole**, like a tool call: the viewer's entries are the calls and the messages,
    /// in the order they came.
    #[test]
    fn ctrl_o_opens_the_whole_message_among_the_calls() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&session_line("s/1", "in", "everything declarative", "première ligne\nseconde ligne", json!({})));
        assert_eq!(v.touche(Touche::CtrlO), Some(Action::Ouvrir), "a message alone opens");
        v.trame(&json!({ "evenement": { "kind": "ToolCallStarted", "tool": "read_file", "arguments": "{\"path\":\"a.rs\"}" } }));
        assert_eq!(v.openable_count(), 2);
        let first: Vec<String> = v.openable_lines(0).into_iter().map(|l| l.texte).collect();
        assert!(first.iter().any(|l| l.contains("Message de @everything declarative")), "{first:?}");
        assert!(first.iter().any(|l| l == "première ligne") && first.iter().any(|l| l == "seconde ligne"), "{first:?}");
        let second: Vec<String> = v.openable_lines(1).into_iter().map(|l| l.texte).collect();
        assert!(second[0].starts_with("» read_file a.rs"), "{second:?}");
    }

    /// A document (the turns of an L1) opens in the viewer like a call, labelled by its range.
    #[test]
    fn a_document_opens_in_the_viewer_like_a_call() {
        let mut v = Vue::new(120, true);
        let lines = vec![Validee { genre: Genre::Boite, texte: "tour 12 · indexed".into(), langue: String::new(), tete: 0 }];
        v.open_document("tours 12 à 15", lines);
        assert_eq!(v.openable_count(), 1);
        assert_eq!(v.openable_label(0), "tours 12 à 15");
        assert_eq!(v.openable_lines(0)[0].texte, "tour 12 · indexed");
    }

    fn ligne_b(n: usize, from: &str, kind: &str, extra: Value) -> Value {
        let mut l = json!({ "id": format!("a1/doc:{n}"), "from": from, "kind": kind, "text": format!("texte {n}") });
        if let (Some(o), Some(e)) = (l.as_object_mut(), extra.as_object()) {
            for (k, v) in e {
                o.insert(k.clone(), v.clone());
            }
        }
        l
    }

    /// **La boîte dans la vue** (lot tty-4) : une approbation en attente se dit
    /// sur la ligne d'état avec sa commande ; `o` l'accorde, `n` la refuse, sans
    /// rien taper d'autre ; une saisie répond à ce qui attend avant d'être une
    /// instruction.
    #[test]
    fn what_the_teammate_waits_for_is_shown_and_answered_from_the_keyboard() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&ligne_b(1, "teammate", "approval", json!({ "command": "cargo build" })));
        v.ligne_de_boite(&ligne_b(2, "teammate", "question", json!({})));
        assert_eq!(v.ligne_d_etat(), "⛧ attend ton accord : cargo build  [ Oui ]   Non    ← → Entrée, ou o / n (+1)");
        let Some(Action::Repondre { attente, texte, accord }) = v.touche(Touche::Car('o')) else { panic!("o accorde") };
        assert_eq!((attente.id.as_str(), texte.as_str(), accord), ("a1/doc:1", "oui", Some(true)));
        // L'hôte rend la réponse : la boîte la voit, la question passe devant.
        v.ligne_de_boite(&ligne_b(3, "supervisor", "answer", json!({ "reply_to": "a1/doc:1", "approved": true })));
        assert_eq!(v.ligne_d_etat(), "⛧ attend ta réponse : texte 2");
        assert_eq!(v.touche(Touche::Car('o')), None, "sans approbation en attente, o est une lettre");
        v.touche(Touche::Retour);
        for c in "Petit dépôt".chars() {
            v.touche(Touche::Car(c));
        }
        let Some(Action::Repondre { attente, texte, accord }) = v.touche(Touche::Entree) else { panic!("la saisie répond") };
        assert_eq!((attente.id.as_str(), texte.as_str(), accord), ("a1/doc:2", "Petit dépôt", None));
        v.ligne_de_boite(&ligne_b(4, "supervisor", "answer", json!({ "reply_to": "a1/doc:2" })));
        v.etat_de_l_hote(Some("waiting".into()));
        assert_eq!(v.quelle(), Some(Quelle::Repos), "plus rien n'attend de toi : l'invite respire");
        v.ligne_de_boite(&ligne_b(5, "teammate", "approval", json!({ "command": "rm -rf build" })));
        let Some(Action::Repondre { accord, .. }) = v.touche(Touche::Car('n')) else { panic!("n refuse") };
        assert_eq!(accord, Some(false));
        let saisie_suivante: Vec<_> = "fais ça".chars().map(|c| v.touche(Touche::Car(c))).collect();
        assert!(saisie_suivante.iter().all(|a| a.is_none()), "{saisie_suivante:?}");
    }

    #[test]
    fn keys_type_send_stop_and_quit() {
        let mut v = Vue::new(80, false);
        for c in "fais ça".chars() {
            assert_eq!(v.touche(Touche::Car(c)), None);
        }
        v.touche(Touche::Retour);
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer("fais ç".into(), "request")), "la première saisie ouvre la tâche");
        assert_eq!(v.touche(Touche::Entree), None, "une saisie vide n'envoie rien");
        v.touche(Touche::Car('x'));
        assert_eq!(v.touche(Touche::Entree), Some(Action::Envoyer("x".into(), "instruction")), "les suivantes lui parlent");
        assert_eq!(v.touche(Touche::Echap), Some(Action::Arreter));
        assert_eq!(v.touche(Touche::CtrlG), Some(Action::Arreter), "Ctrl-G arrête, sans le délai d'Échap sous tmux");
        assert_eq!(v.touche(Touche::CtrlD), Some(Action::Quitter));
    }

    fn rendu(largeur: u16, hauteur: u16, v: &mut Vue) -> Vec<String> {
        let mut t = Terminal::with_options(TestBackend::new(largeur, hauteur), TerminalOptions { viewport: Viewport::Inline(HAUTEUR) }).unwrap();
        let lignes = v.prendre_lignes();
        if !lignes.is_empty() {
            t.insert_before(lignes.len() as u16, |buf| {
                let rendu: Vec<Line> = lignes.iter().flat_map(|x| crate::code::lignes(x, &v.theme, v.capacites, largeur as usize, None)).collect();
                Paragraph::new(rendu).render(buf.area, buf);
            })
            .unwrap();
        }
        t.draw(|f| v.dessiner(f, f.area())).unwrap();
        let buf = t.backend().buffer();
        (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>().trim_end().to_string()).collect()
    }

    use ratatui::widgets::Widget;

    #[test]
    fn the_inline_view_puts_history_above_and_the_live_zone_below_at_80x24_and_40x10() {
        for (l, h) in [(80u16, 24u16), (40, 10)] {
            let mut v = Vue::new(l, true);
            v.trame(&tok("Première ligne.\nEn cours"));
            v.trame(&json!({ "evenement": { "kind": "LlmCall" } }));
            for c in "ok".chars() {
                v.touche(Touche::Car(c));
            }
            let ecran = rendu(l, h, &mut v);
            let non_vides: Vec<&String> = ecran.iter().filter(|s| !s.is_empty()).collect();
            assert_eq!(non_vides.len(), 4, "{l}×{h} : {ecran:#?}");
            assert_eq!((non_vides[0].as_str(), non_vides[1].as_str(), non_vides[3].as_str()), ("Première ligne.", "En cours", "› ok"), "{l}×{h} : {ecran:#?}");
            assert!(non_vides[2].contains("INVOCATION DU CODE"), "le modèle réfléchit : le Cercle — {l}×{h} : {ecran:#?}");
        }
    }

    /// **A capital letter starts a message, even while an approval waits** (the night's essays, 21 Nov. 2026: « Ne
    /// commite pas… », typed while `git add` waited, refused it on its « N »). Only a lone lowercase `o`, `y` or `n`
    /// answers at once; a capital is the start of a sentence.
    #[test]
    fn a_capital_letter_starts_a_message_while_an_approval_waits() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "approval", "text": "commande en attente", "command": "git add a.py" }));
        for c in ['N', 'O', 'Y'] {
            let mut w = Vue::new(120, true);
            w.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "approval", "text": "commande en attente", "command": "git add a.py" }));
            assert_eq!(w.touche(Touche::Car(c)), None, "« {c} » starts a message");
            assert_eq!(w.saisie.texte(), c.to_string(), "« {c} » is in the input");
        }
        assert!(matches!(v.touche(Touche::Car('n')), Some(Action::Repondre { accord: Some(false), .. })), "a lone lowercase n still refuses");
    }

    /// **A message typed while an approval waits goes to the teammate as a message** (same essays: the rest of the
    /// sentence went as a text answer to the next approval, which only takes a yes or a no). The approval stays, and
    /// is still said on the status line; a question, which takes words, is still answered by the input.
    #[test]
    fn a_message_typed_while_an_approval_waits_goes_as_a_message_not_an_answer() {
        let mut v = Vue::new(120, true);
        v.ligne_de_boite(&json!({ "id": "d/t:1", "from": "teammate", "kind": "approval", "text": "commande en attente", "command": "git add a.py" }));
        v.touche(Touche::Coller("Ne commite pas toi-même".into()));
        assert!(matches!(v.touche(Touche::Entree), Some(Action::Envoyer(ref t, _)) if t == "Ne commite pas toi-même"), "a message, not an answer");
        assert!(v.ligne_d_etat().contains("git add a.py"), "the approval still waits : {}", v.ligne_d_etat());
        let mut q = Vue::new(120, true);
        q.ligne_de_boite(&json!({ "id": "d/t:2", "from": "teammate", "kind": "question", "text": "quel nom ?" }));
        q.touche(Touche::Coller("compteur".into()));
        assert!(matches!(q.touche(Touche::Entree), Some(Action::Repondre { accord: None, .. })), "a question is answered by the input");
    }

}
