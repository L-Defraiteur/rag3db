//! **Le régime de travail** : un nom pour une composition de choix.
//!
//! Trois réglages décident si le poste reste utilisable pendant qu'on
//! travaille — la carte, le rapport cyclique, la longueur d'une rafale. Ils
//! existent chacun de leur côté, chacun avec sa variable d'environnement, et
//! personne ne se rappelle les trois.
//!
//! Un régime les nomme ensemble :
//!
//! | | `confort`, deux cartes | `confort`, une carte | `plein` (défaut) |
//! |---|---|---|---|
//! | carte des modèles locaux | la moins chargée, **à fond** | la seule | celle du système |
//! | rapport cyclique | 100 % | 60 % | 100 % |
//! | rafale | 8 192 caractères | 2 048 | 8 192 |
//!
//! **Le confort, c'est l'autre carte, pas une carte bridée.** Les mots de
//! Lucie (issue 06) : *« gemini + embedding et autres modèles locaux dans
//! deuxième gpu »*. Le rapport cyclique et les rafales courtes n'existent que
//! pour laisser passer le compositeur **quand il partage la carte** ; sur une
//! carte qu'il n'utilise pas, ils ne protègent personne et coûtent quatre fois
//! le temps. Le 6 septembre 2026, trente fichiers ont mis quatorze minutes à
//! s'indexer sur une carte libre, deux chunks par appel et une pause après
//! chacun — c'est ce que ce tableau corrige.
//!
//! # La précédence, la même que partout
//!
//! **Le code l'emporte sur la variable, qui l'emporte sur le régime, qui
//! l'emporte sur le défaut.** Un régime ne force rien : il fournit ce que
//! personne n'a dit. `RAG3WEAVER_GPU_DUTY=90` avec `RAG3WEAVER_REGIME=confort`
//! donne 90, et c'est ce qu'on attend d'un réglage explicite.
//!
//! # Le quatrième réglage : d'où vient l'inférence
//!
//! `confort` envoie aussi l'agentique vers un fournisseur distant, pour que
//! l'inférence ne prenne aucune carte locale. Ce n'est pas une méthode de plus
//! sur `Regime` — le module en avait refusé une, à raison, parce que le choix
//! du `Llm` se fait chez l'appelant et qu'une intention que personne ne lit
//! est un mécanisme construit-et-jamais-appelé. C'est [`modele_agentique`], et
//! elle est appelée par les cinq suites qui recopiaient le même motif.
//!
//! ## L'exception à la précédence, et pourquoi
//!
//! Partout ailleurs, une variable l'emporte sur le régime. Ici non, et c'est
//! délibéré : `RAG3WEAVER_LOCAL_LLM` **traîne dans un profil**, elle n'est pas
//! posée pour la passe en cours. Si elle gagnait, `confort` reprendrait la
//! carte qu'il vient de libérer — la promesse serait tenue à trois quarts, en
//! silence, et il faudrait se rappeler de la retirer. C'est exactement ce
//! qu'un régime existe pour éviter.
//!
//! La distinction n'est donc pas « variable contre régime » mais **« ce qui
//! traîne » contre « ce qu'on demande maintenant »**. [`VARIABLE_LLM`]
//! (`RAG3WEAVER_LLM=local`) dit une intention pour cette passe, et elle gagne.
//!
//! ## Aucun repli silencieux
//!
//! Si `confort` veut le nuage et que le jeton manque, [`modele_agentique`]
//! rend `None` **en disant laquelle des trois conditions a manqué**. Elle ne
//! retombe pas sur le local : ce serait reprendre la carte que le régime
//! voulait libérer, au moment précis où l'on croit avoir demandé le contraire.

use std::path::Path;

#[cfg(feature = "openai-llm")]
use crate::openai_llm::OpenAiLlm;

/// À quel régime on travaille.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Regime {
    /// La machine reste utilisable pendant qu'on travaille.
    Confort,
    /// On prend ce qu'il y a. **Le défaut** : un changement de comportement ne
    /// doit pas arriver parce qu'on a ajouté un module.
    #[default]
    Plein,
}

/// La variable qui choisit le régime.
pub const VARIABLE: &str = "RAG3WEAVER_REGIME";

/// La variable qui choisit d'où vient l'inférence, **pour cette passe** :
/// `local` ou `distant`. Elle l'emporte sur le régime ; `RAG3WEAVER_LOCAL_LLM`
/// non — voir l'en-tête du module.
pub const VARIABLE_LLM: &str = "RAG3WEAVER_LLM";

impl Regime {
    /// Le régime courant, depuis l'environnement. Une valeur illisible n'est
    /// pas une raison de s'arrêter : on le dit et on prend le défaut.
    pub fn courant() -> Self {
        Self::explicit().unwrap_or_default()
    }

    /// Le régime **écrit** dans l'environnement, ou `None` si rien n'est dit.
    /// La distinction compte pour un seul défaut : le rythme de la carte quand
    /// elle porte aussi l'affichage (`crate::burst::applies`).
    pub fn explicit() -> Option<Self> {
        match std::env::var(VARIABLE) {
            Err(_) => None,
            Ok(v) => match v.trim().to_ascii_lowercase().as_str() {
                "" => None,
                "confort" => Some(Self::Confort),
                "plein" | "plein-regime" | "plein_regime" => Some(Self::Plein),
                autre => {
                    eprintln!("[rag3weaver] {VARIABLE}='{autre}' inconnu (confort | plein) — plein");
                    Some(Self::Plein)
                }
            },
        }
    }

    /// Le rapport cyclique voulu, en pourcentage.
    pub fn duty(self) -> u32 {
        self.duty_si(self.carte_partagee())
    }

    /// Le rapport cyclique, sachant si la carte est partagée avec le
    /// compositeur. Pur, pour les tests.
    pub fn duty_si(self, carte_partagee: bool) -> u32 {
        match self {
            Self::Confort if carte_partagee => 60,
            Self::Confort | Self::Plein => 100,
        }
    }

    /// La longueur d'une rafale, en caractères de texte par appel GPU.
    ///
    /// 2 048 quand la carte est partagée : le débit y perd — l'optimum mesuré
    /// est vers 8 192 — mais une rafale quatre fois plus courte, c'est quatre
    /// fois plus d'occasions pour le compositeur de passer. Sur une carte à
    /// soi, l'optimum.
    pub fn budget_caracteres(self) -> usize {
        self.budget_caracteres_si(self.carte_partagee())
    }

    /// La rafale, sachant si la carte est partagée. Pur, pour les tests.
    pub fn budget_caracteres_si(self, carte_partagee: bool) -> usize {
        match self {
            Self::Confort if carte_partagee => 2_048,
            Self::Confort | Self::Plein => crate::embedder::EMBED_CHAR_BUDGET,
        }
    }

    /// **La carte des modèles est-elle celle du compositeur ?**
    ///
    /// Sous `plein`, la question ne se pose pas : on prend ce qu'il y a, sans
    /// ménagement. Sous `confort`, elle se pose une fois : s'il y a une
    /// deuxième carte, les modèles y vont et le compositeur garde la sienne —
    /// rien à ménager. S'il n'y en a qu'une, elle est partagée, et c'est là
    /// que le rapport cyclique et les rafales courtes servent.
    ///
    /// Mesuré **une fois** par processus, comme le choix de carte de
    /// `burn_device.rs` : une carte occupée à l'instant du démarrage sera
    /// écartée à tort, et `RAG3WEAVER_GPU_DUTY` / `RAG3WEAVER_EMBED_CHAR_BUDGET`
    /// reprennent la main.
    pub fn carte_partagee(self) -> bool {
        match self {
            Self::Plein => false,
            Self::Confort => carte_libre_du_poste().is_none(),
        }
    }

    /// La carte de l'embarqueur, sous la forme que `BurnDevice::parse` lit
    /// (`gpu:1`). `None` : rien à dire, on laisse le défaut.
    ///
    /// Alias historique de [`Self::carte_locale`], gardé parce que
    /// `burn_device.rs` le nommait ainsi.
    pub fn carte_embedder(self) -> Option<String> {
        self.carte_locale()
    }

    /// **La carte que tout modèle local devrait prendre.**
    ///
    /// Elle valait pour l'embarqueur seul, avec une raison d'efficacité : il
    /// tient le modèle des heures durant, tandis qu'un reranker ou un OCR
    /// prennent la carte le temps d'un appel.
    ///
    /// Cette raison reste vraie et cesse de décider sous `confort`, parce que
    /// le régime ne parle pas d'efficacité mais de **ne pas être dérangée** :
    /// un OCR qui prend la carte du compositeur le temps d'un appel fait
    /// exactement le tort que le régime existe pour éviter. Sous `plein`,
    /// personne n'est déplacé et l'arbitrage d'efficacité reprend.
    pub fn carte_locale(self) -> Option<String> {
        match self {
            Self::Plein => None,
            Self::Confort => carte_libre_du_poste().map(|i| format!("gpu:{i}")),
        }
    }
}

/// D'où l'on veut que vienne l'inférence agentique.
///
/// Le choix se lit sans la feature `openai-llm` — c'est une **intention**, pas
/// un client ; seule la fabrique qui la matérialise en dépend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origine {
    /// Un serveur compatible OpenAI sur le poste — llama.cpp, Ollama.
    Locale,
    /// Vertex AI. Aucune carte locale prise.
    Distante,
}

impl Origine {
    /// Ce qu'on veut, en lisant l'environnement **et** le régime.
    ///
    /// L'ordre est celui de l'en-tête du module : l'intention de la passe
    /// (`RAG3WEAVER_LLM`) d'abord, le régime ensuite, et `RAG3WEAVER_LOCAL_LLM`
    /// seulement en dernier — parce qu'elle traîne dans un profil au lieu
    /// d'être posée pour ce qu'on fait maintenant.
    pub fn voulue(regime: Regime) -> Self {
        Self::voulue_si(regime, std::env::var(VARIABLE_LLM).ok().as_deref(), std::env::var("RAG3WEAVER_LOCAL_LLM").is_ok())
    }

    /// [`Self::voulue`], l'environnement en paramètres : `llm` est la valeur
    /// de `RAG3WEAVER_LLM`, `local_llm` dit si `RAG3WEAVER_LOCAL_LLM` est
    /// posée. Pur — un test n'a pas à toucher aux variables du processus.
    pub fn voulue_si(regime: Regime, llm: Option<&str>, local_llm: bool) -> Self {
        if let Some(v) = llm {
            match v.trim().to_ascii_lowercase().as_str() {
                "local" | "locale" => return Self::Locale,
                "distant" | "distante" | "cloud" | "vertex" => return Self::Distante,
                "" => {}
                autre => eprintln!(
                    "[rag3weaver] {VARIABLE_LLM}='{autre}' inconnu (local | distant) — on ignore"
                ),
            }
        }
        match regime {
            Regime::Confort => Self::Distante,
            Regime::Plein if local_llm => Self::Locale,
            Regime::Plein => Self::Distante,
        }
    }
}

/// **Le modèle Vertex par défaut**, quand `VERTEX_MODEL` n'est pas posée.
///
/// `gemini-3.8-flash` depuis le 18 octobre 2026, à la demande de Lucie (avant :
/// `gemini-3.5-flash`). Aucun prix ici : `meter.rs` compte par slug
/// (`llm.gemini-3.8-flash`), la tarification s'applique à la lecture.
pub const MODELE_VERTEX_PAR_DEFAUT: &str = "google/gemini-3.8-flash";

/// **Le raisonnement du modèle par défaut de l'hôte** (page 19-11-2026/06 de rag3weaver-archi) :
/// sans borne, Gemini 3.x réfléchit jusqu'à remplir `max_tokens` et tronque la vraie réponse. Un hôte
/// nu borne donc à `low` ; `models.llm.reasoning` (réglages du défaut) l'emporte, et
/// `VERTEX_REASONING`, de la même forme que `VERTEX_MODEL`, règle l'hôte lui-même.
pub fn raisonnement_du_defaut(declare: Option<crate::llm::ReasoningEffort>, lire: impl Fn(&str) -> Option<String>) -> crate::llm::ReasoningEffort {
    declare
        .or_else(|| lire("VERTEX_REASONING").and_then(|v| serde_json::from_value(serde_json::Value::String(v)).ok()))
        .unwrap_or(crate::llm::ReasoningEffort::Low)
}

/// **Le modèle agentique, en un seul endroit.**
///
/// Rend `None` avec une raison **écrite** plutôt qu'un silence : cinq suites
/// recopiaient ce motif, et deux d'entre elles avalaient leurs erreurs avec un
/// `.ok()?` nu — « pas de modèle configuré » y était indiscernable de « jeton
/// invalide », ce qui transforme une panne d'identifiants en suite ignorée.
///
/// `etiquette` préfixe les messages : c'est ce que la suite appelante mettait
/// à la main (`[cloud-agent]`, `[avis]`, `[mermaid]`, `[fil]`).
#[cfg(feature = "openai-llm")]
pub fn modele_agentique(etiquette: &str) -> Option<OpenAiLlm> {
    modele_agentique_nomme(etiquette).map(|(llm, _)| llm)
}

/// Comme [`modele_agentique`], mais rend aussi le nom du modèle — ce dont une
/// suite a besoin pour titrer son rapport.
#[cfg(feature = "openai-llm")]
pub fn modele_agentique_nomme(etiquette: &str) -> Option<(OpenAiLlm, String)> {
    match Origine::voulue(Regime::courant()) {
        Origine::Locale => {
            let base = std::env::var("RAG3WEAVER_LOCAL_LLM")
                .map_err(|_| {
                    eprintln!("[{etiquette}] origine locale demandée mais RAG3WEAVER_LOCAL_LLM n'est pas posée")
                })
                .ok()?;
            let nom = std::env::var("RAG3WEAVER_LOCAL_MODEL").unwrap_or_else(|_| "local".into());
            eprintln!("[{etiquette}] {nom} @ {base}");
            // Un modèle local n'a pas de quota mais il est lent : la politique
            // de réessai du nuage (60 s après un 429) n'a rien à faire ici.
            Some((OpenAiLlm::new(base, nom.clone()), nom))
        }
        Origine::Distante => {
            let projet = std::env::var("GOOGLE_CLOUD_PROJECT")
                .map_err(|_| eprintln!("[{etiquette}] GOOGLE_CLOUD_PROJECT n'est pas posée"))
                .ok()?;
            let source = crate::gcp_auth::TokenSource::from_env()
                .map_err(|e| eprintln!("[{etiquette}] identifiants Vertex introuvables : {e}"))
                .ok()?;
            let jeton = source
                .token()
                .map_err(|e| eprintln!("[{etiquette}] le jeton Vertex n'a pas pu être obtenu : {e}"))
                .ok()?;
            let lieu = std::env::var("GOOGLE_CLOUD_LOCATION").unwrap_or_else(|_| "global".into());
            let nom = std::env::var("VERTEX_MODEL").unwrap_or_else(|_| MODELE_VERTEX_PAR_DEFAUT.into());
            eprintln!("[{etiquette}] {nom} @ {lieu} · projet {projet}");
            // Its capacity read in the delivered catalogue, never guessed from its name (24 Nov. 2026).
            let vision = crate::model_source::declared_vision(&nom);
            Some((OpenAiLlm::vertex(&projet, &lieu, jeton, nom.clone()).with_vision(vision), nom))
        }
    }
}

/// **The regime's model, metered** (21 November 2026, the spending ledger): what the product hands out of
/// [`modele_agentique_nomme`] goes through the user's ledger, like every model `connect_llm` builds. Vertex is paid;
/// the local model is free when it is served at a private address and the prices say so.
#[cfg(feature = "openai-llm")]
pub fn metered(llm: OpenAiLlm, nom: &str) -> std::sync::Arc<dyn crate::llm::Llm> {
    let (provider, private) = match Origine::voulue(Regime::courant()) {
        Origine::Locale => {
            let base = std::env::var("RAG3WEAVER_LOCAL_LLM").unwrap_or_default();
            let private = crate::usage_ledger::is_private_address(&base);
            (base, private)
        }
        Origine::Distante => ("vertex".to_string(), false),
    };
    std::sync::Arc::new(crate::usage_ledger::MeteredLlm::new(
        std::sync::Arc::new(llm),
        crate::usage_ledger::user_ledger(),
        nom,
        &provider,
        private,
    ))
}

/// [`least_watched_card`] sur le vrai `/sys/class/drm`, mesurée une fois.
fn carte_libre_du_poste() -> Option<usize> {
    static CARTE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CARTE.get_or_init(|| least_watched_card(Path::new("/sys/class/drm")))
}

/// **La carte que personne ne regarde** — ou le moins de monde.
///
/// L'heuristique est de Lucie (6 septembre 2026) : *« un bureau a souvent
/// deux écrans, une télé supplémentaire un seul »*. On compte les connecteurs
/// **actifs** (`enabled`) de chaque carte, on prend celle qui en a le moins ;
/// à égalité, celle qui a le moins de VRAM prise. L'index rendu est celui
/// que wgpu donne, c'est-à-dire l'ordre PCI.
///
/// Avant, c'était « la moins chargée en VRAM », et ça se retournait : dès
/// qu'un modèle occupait la carte libre, la moins chargée devenait celle du
/// bureau, et le banc d'essai suivant figeait l'écran. Un écran, ça ne bouge
/// pas quand on charge un modèle.
///
/// # Ce que ça suppose, et ce que ça ne suppose pas
///
/// - L'ordre PCI est celui que wgpu énumère. Vérifié ici (bus 04 → `gpu:0`,
///   bus 07 → `gpu:1`, VRAM à l'appui) ; c'est ce que fait le chargeur Vulkan.
/// - Un connecteur `enabled` est un écran que le compositeur dessine. Une
///   télé branchée mais éteinte (`disabled`) ne compte pas — c'est voulu.
/// - La mesure est prise **une fois, au démarrage**.
///   `RAG3WEAVER_BURN_DEVICE_EMBEDDER` reprend la main.
/// - Une seule carte : rien à choisir, on ne dit rien.
/// **La carte, résumée pour l'heuristique du premier index** : dédiée,
/// faible, ou absente (`embedding_choice::CardClass`).
///
/// Même lecture que [`least_watched_card`] — une vraie carte a un compteur
/// d'occupation, le reste est du décor — plus une valeur qu'on ne lisait pas
/// encore et qui est gratuite au même endroit : `mem_info_vram_total`. On
/// prend la plus grosse carte : c'est celle que l'embarqueur prendra.
///
/// Une carte dont le total est illisible compte comme dédiée sans chiffre —
/// on ne déclare pas « faible » ce qu'on n'a pas pu mesurer.
///
/// `integrated` : **ce que le pilote dit** de la carte à cette adresse PCI —
/// `Some(true)` intégrée, `Some(false)` dédiée, `None` s'il ne dit rien.
/// `/sys` ne le sait pas : la VRAM d'une carte intégrée est une réservation
/// du BIOS (4 096 Mo sur le Z13, pile sur l'ancien plancher), pas une mesure.
/// Une carte dédiée, s'il y en a une, l'emporte : c'est elle qu'on prendra.
pub fn card_class(racine: &Path, integrated: &dyn Fn(&str) -> Option<bool>) -> crate::embedding_choice::CardClass {
    use crate::embedding_choice::CardClass;
    let Ok(entrees) = std::fs::read_dir(racine) else { return CardClass::None };
    let mut dediee = false;
    let mut integree = false;
    let mut max_total: Option<u64> = None;
    for e in entrees.flatten() {
        let nom = e.file_name();
        let nom = nom.to_string_lossy();
        if !nom.starts_with("card") || nom.contains('-') {
            continue;
        }
        let device = e.path().join("device");
        if !device.join("gpu_busy_percent").exists() {
            continue;
        }
        let adresse = std::fs::read_link(&device)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_default();
        if integrated(&adresse) == Some(true) {
            integree = true;
            continue;
        }
        dediee = true;
        if let Some(total) = std::fs::read_to_string(device.join("mem_info_vram_total"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
        {
            max_total = Some(max_total.map_or(total, |m| m.max(total)));
        }
    }
    match (dediee, max_total) {
        (false, _) if integree => CardClass::Integrated,
        (false, _) => CardClass::None,
        (true, None) => CardClass::Dedicated { vram_bytes: 0 },
        (true, Some(t)) => CardClass::from_vram(Some(t)),
    }
}

/// [`card_class`] sur ce poste : le vrai `/sys/class/drm`, et le pilote.
pub fn card_class_of_this_machine() -> crate::embedding_choice::CardClass {
    let types = driver_card_types();
    card_class(Path::new("/sys/class/drm"), &|adresse| {
        types.iter().find(|(a, _)| a.eq_ignore_ascii_case(adresse)).map(|(_, integree)| *integree)
    })
}

/// **Ce que le pilote dit de chaque carte** : son adresse PCI, et si elle est
/// intégrée (`VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU`, par wgpu). Vide quand
/// il ne dit rien — pas de Vulkan, pas d'adresse PCI : la classe retombe
/// alors sur ce que `/sys` sait lire, sans se plaindre.
#[cfg(feature = "burn-embedder")]
fn driver_card_types() -> Vec<(String, bool)> {
    use std::future::Future;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    // Sur un poste natif la réponse est prête au premier tour ; une boucle
    // d'attente suffit, pas besoin d'un exécuteur pour une énumération.
    let mut future = std::pin::pin!(instance.enumerate_adapters(wgpu::Backends::VULKAN));
    let mut contexte = std::task::Context::from_waker(std::task::Waker::noop());
    let cartes = loop {
        match future.as_mut().poll(&mut contexte) {
            std::task::Poll::Ready(cartes) => break cartes,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    };
    cartes
        .iter()
        .map(|carte| carte.get_info())
        .filter(|info| !info.device_pci_bus_id.is_empty())
        .filter(|info| matches!(info.device_type, wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::DiscreteGpu))
        .map(|info| (info.device_pci_bus_id, info.device_type == wgpu::DeviceType::IntegratedGpu))
        .collect()
}

/// Sans l'embarqueur burn, pas de pilote à interroger : on ne sait pas.
#[cfg(not(feature = "burn-embedder"))]
fn driver_card_types() -> Vec<(String, bool)> {
    Vec::new()
}

/// [`sole_card_drives_display`] sur le vrai `/sys/class/drm`, lue une fois.
pub fn sole_card_of_this_machine_drives_display() -> bool {
    static SOLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SOLE.get_or_init(|| sole_card_drives_display(Path::new("/sys/class/drm")))
}

/// **La seule carte du poste porte-t-elle l'affichage ?**
///
/// Une carte, et au moins un connecteur actif dessus : tout ce que les
/// modèles soumettent passe devant le compositeur. C'est le portable à iGPU,
/// et c'est aussi la tour à une seule carte dédiée — ce qui compte n'est pas
/// le genre de la carte, c'est qu'il n'y en ait pas d'autre.
///
/// Même lecture que [`least_watched_card`] : une vraie carte a un compteur
/// d'occupation, un connecteur `enabled` est un écran qu'on dessine. Un
/// serveur sans écran ne ménage rien.
pub fn sole_card_drives_display(racine: &Path) -> bool {
    let Ok(entrees) = std::fs::read_dir(racine) else { return false };
    let entrees: Vec<_> = entrees.flatten().collect();
    let cartes: Vec<String> = entrees
        .iter()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|nom| nom.starts_with("card") && !nom.contains('-'))
        .filter(|nom| racine.join(nom).join("device").join("gpu_busy_percent").exists())
        .collect();
    let [carte] = cartes.as_slice() else { return false };
    let prefixe = format!("{carte}-");
    entrees
        .iter()
        .filter(|c| c.file_name().to_string_lossy().starts_with(&prefixe))
        .any(|c| std::fs::read_to_string(c.path().join("enabled")).map(|v| v.trim() == "enabled").unwrap_or(false))
}

pub fn least_watched_card(racine: &Path) -> Option<usize> {
    // (adresse PCI, écrans actifs, VRAM prise)
    let mut cartes: Vec<(String, usize, u64)> = Vec::new();
    let Ok(entrees) = std::fs::read_dir(racine) else { return None };
    let entrees: Vec<_> = entrees.flatten().collect();
    for e in &entrees {
        let nom = e.file_name();
        let nom = nom.to_string_lossy().to_string();
        // `card0`, pas `card0-DP-1` : les connecteurs sont des entrées sœurs.
        if !nom.starts_with("card") || nom.contains('-') {
            continue;
        }
        let device = e.path().join("device");
        // Une vraie carte a un compteur d'occupation. Le reste est du décor.
        if !device.join("gpu_busy_percent").exists() {
            continue;
        }
        let vram = std::fs::read_to_string(device.join("mem_info_vram_used"))
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(u64::MAX);
        // L'adresse PCI, pour l'ordre : `device` est un lien vers elle
        // (`../../../0000:04:00.0`). `read_link` et pas `canonicalize` :
        // canonicaliser rendrait « device » pour toutes les cartes, et l'ordre
        // serait décidé par autre chose.
        let adresse = std::fs::read_link(&device)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| nom.clone());
        let prefixe = format!("{nom}-");
        let ecrans = entrees
            .iter()
            .filter(|c| c.file_name().to_string_lossy().starts_with(&prefixe))
            .filter(|c| {
                std::fs::read_to_string(c.path().join("enabled"))
                    .map(|v| v.trim() == "enabled")
                    .unwrap_or(false)
            })
            .count();
        cartes.push((adresse, ecrans, vram));
    }
    if cartes.len() < 2 {
        return None;
    }
    // **L'ordre, sur l'adresse seule** : c'est l'index wgpu. Le choix, après.
    cartes.sort_by(|a, b| a.0.cmp(&b.0));
    let meilleure = cartes.iter().map(|(_, e, v)| (*e, *v)).min()?;
    cartes.iter().position(|(_, e, v)| (*e, *v) == meilleure)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_hosts_default_model_reasons_within_a_bound() {
        use crate::llm::ReasoningEffort::*;
        assert_eq!(raisonnement_du_defaut(None, |_| None), Low, "a bare host is bounded");
        assert_eq!(raisonnement_du_defaut(None, |k| (k == "VERTEX_REASONING").then(|| "medium".into())), Medium);
        assert_eq!(raisonnement_du_defaut(Some(Minimal), |k| (k == "VERTEX_REASONING").then(|| "medium".into())), Minimal, "the declaration wins");
        assert_eq!(raisonnement_du_defaut(None, |k| (k == "VERTEX_REASONING").then(|| "beaucoup".into())), Low, "an unknown word keeps the bound");
    }

    use super::*;

    #[test]
    fn le_defaut_ne_change_rien() {
        let r = Regime::default();
        assert_eq!(r, Regime::Plein);
        assert_eq!(r.duty(), 100, "100 % : on n'attend pas");
        assert_eq!(r.carte_embedder(), None, "aucune carte imposée");
    }

    /// **Le confort ne bride que ce qui est partagé.** Sur une carte à soi,
    /// l'embarqueur tourne comme sous `plein` ; sur la carte du compositeur,
    /// il laisse des trous et raccourcit ses rafales. Le 6 septembre 2026,
    /// le bridage s'appliquait aussi sur la carte libre : quatorze minutes
    /// pour trente fichiers.
    #[test]
    fn le_confort_ne_bride_que_la_carte_partagee() {
        let r = Regime::Confort;
        assert_eq!(r.duty_si(true), 60);
        assert!(r.budget_caracteres_si(true) < Regime::Plein.budget_caracteres_si(false));
        assert_eq!(r.duty_si(false), 100, "une carte à soi ne se ménage pas");
        assert_eq!(r.budget_caracteres_si(false), Regime::Plein.budget_caracteres_si(false));
        assert!(!Regime::Plein.carte_partagee(), "plein ne se pose pas la question");
    }

    /// Un faux `/sys/class/drm` : des cartes, leur adresse PCI, leur VRAM
    /// occupée en octets.
    fn faux_sysfs(cartes: &[(&str, &str, u64)]) -> tempfile::TempDir {
        faux_sysfs_avec_ecrans(&cartes.iter().map(|(c, p, v)| (*c, *p, *v, 0usize)).collect::<Vec<_>>())
    }

    /// Le même, avec des connecteurs : `ecrans` actifs (`enabled`), plus un
    /// connecteur branché mais éteint sur chaque carte — la télé du siège.
    fn faux_sysfs_avec_ecrans(cartes: &[(&str, &str, u64, usize)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tempdir");
        for (carte, pci, vram, ecrans) in cartes {
            for i in 0..*ecrans {
                let c = d.path().join(format!("{carte}-DP-{i}"));
                std::fs::create_dir_all(&c).unwrap();
                std::fs::write(c.join("status"), "connected\n").unwrap();
                std::fs::write(c.join("enabled"), "enabled\n").unwrap();
            }
            let tv = d.path().join(format!("{carte}-HDMI-A-9"));
            std::fs::create_dir_all(&tv).unwrap();
            std::fs::write(tv.join("status"), "connected\n").unwrap();
            std::fs::write(tv.join("enabled"), "disabled\n").unwrap();
            // Le vrai `device` est un **lien** vers l'adresse PCI : on en
            // pose un, sinon le test ne dirait rien de l'ordre réel.
            let cible = d.path().join(pci);
            std::fs::create_dir_all(&cible).unwrap();
            std::fs::write(cible.join("gpu_busy_percent"), "0\n").unwrap();
            std::fs::write(cible.join("mem_info_vram_used"), format!("{vram}\n")).unwrap();
            std::fs::create_dir_all(d.path().join(carte)).unwrap();
            std::os::unix::fs::symlink(&cible, d.path().join(carte).join("device")).unwrap();
        }
        d
    }

    /// **Le cas du poste, le vrai.** Deux écrans actifs sur la carte du
    /// bureau, une télé éteinte sur l'autre — et un modèle déjà chargé sur
    /// l'autre, qui la rend *plus* occupée en VRAM. L'ancienne règle prenait
    /// alors le bureau et figeait l'écran ; celle-ci compte les écrans.
    #[test]
    fn la_carte_des_modeles_est_celle_qu_on_regarde_le_moins() {
        let d = faux_sysfs_avec_ecrans(&[
            ("card2", "0000:04:00.0", 1_500_000_000, 2),
            ("card0", "0000:07:00.0", 6_900_000_000, 0),
        ]);
        assert_eq!(least_watched_card(d.path()), Some(1), "bus 07, sans écran actif, malgré ses 6,9 Go");
        // Siège allumé : la télé compte, mais un écran reste moins que deux.
        std::fs::write(d.path().join("card0-HDMI-A-9").join("enabled"), "enabled\n").unwrap();
        assert_eq!(least_watched_card(d.path()), Some(1));
    }

    /// Sans écran nulle part, la VRAM départage : la seconde carte est presque
    /// vide, la première porte les tampons du compositeur.
    #[test]
    fn la_moins_chargee_est_celle_qui_a_le_moins_de_vram_prise() {
        let d = faux_sysfs(&[
            ("card0", "0000:04:00.0", 1_950_000_000),
            ("card2", "0000:07:00.0", 90_000_000),
        ]);
        assert_eq!(least_watched_card(d.path()), Some(1));
    }

    /// **L'index suit l'ordre PCI, pas l'ordre des noms.** `card2` avant
    /// `card10` alphabétiquement, mais c'est le bus qui décide.
    #[test]
    fn l_index_suit_l_adresse_pci() {
        let d = faux_sysfs(&[
            ("card10", "0000:04:00.0", 90_000_000),
            ("card2", "0000:07:00.0", 1_950_000_000),
        ]);
        assert_eq!(least_watched_card(d.path()), Some(0), "bus 04 est la première");
    }

    /// **Une seule carte : rien à choisir.** Rendre `Some(0)` reviendrait à
    /// imposer la carte du compositeur en croyant bien faire.
    #[test]
    fn une_seule_carte_ne_propose_rien() {
        let d = faux_sysfs(&[("card0", "0000:04:00.0", 1_950_000_000)]);
        assert_eq!(least_watched_card(d.path()), None);
    }

    #[test]
    fn un_dossier_qui_n_existe_pas_ne_panique_pas() {
        assert_eq!(least_watched_card(Path::new("/n/existe/pas")), None);
    }

    // ── La classe de carte, pour l'heuristique du premier index ─────────

    /// **Le défaut du 3 octobre** : le Z13 annonce 4 096 Mo de VRAM — une
    /// réservation du BIOS, pile sur le plancher — et passait pour une carte
    /// dédiée. C'est le pilote qui dit ce qu'elle est.
    #[test]
    fn une_carte_integree_se_reconnait_a_ce_que_dit_le_pilote() {
        use crate::embedding_choice::CardClass;
        let d = faux_sysfs_total(&[("card1", 4 * GIB)]);
        assert_eq!(card_class(d.path(), &|_| Some(true)), CardClass::Integrated);
        // 512 Mo réservés : intégrée aussi, pas « faible ».
        let petit = faux_sysfs_total(&[("card1", GIB / 2)]);
        assert_eq!(card_class(petit.path(), &|_| Some(true)), CardClass::Integrated);
        // Le pilote ne dit rien : ce que `/sys` sait lire, comme avant.
        assert_eq!(card_class(d.path(), &|_| None), CardClass::Dedicated { vram_bytes: 4 * GIB });
        // Un portable à deux cartes : la dédiée l'emporte, à son adresse.
        let deux = faux_sysfs_total(&[("card0", GIB / 2), ("card1", 8 * GIB)]);
        assert_eq!(card_class(deux.path(), &|adresse| Some(adresse == "0000:00:00.0")), CardClass::Dedicated { vram_bytes: 8 * GIB });
    }

    /// Sur le vrai poste : ce que le pilote dit, tel quel. Ignoré — il
    /// interroge Vulkan, et son résultat dépend de la machine.
    #[test]
    #[ignore]
    fn ce_poste_dit_sa_carte() {
        eprintln!("pilote : {:?}", driver_card_types());
        eprintln!("classe : {:?}", card_class_of_this_machine());
        eprintln!("seule carte et affichage : {}", sole_card_of_this_machine_drives_display());
        eprintln!("rafales : {:?}", crate::burst::active());
    }

    /// Le Z13 : une carte, deux écrans. Et ce qui n'est pas ce cas.
    #[test]
    fn la_seule_carte_du_poste_porte_l_affichage() {
        let z13 = faux_sysfs_avec_ecrans(&[("card1", "0000:c4:00.0", 0, 2)]);
        assert!(sole_card_drives_display(z13.path()));
        // Une carte sans écran actif — la télé éteinte ne compte pas.
        let serveur = faux_sysfs_avec_ecrans(&[("card0", "0000:04:00.0", 0, 0)]);
        assert!(!sole_card_drives_display(serveur.path()));
        // Deux cartes : il y en a une autre où aller, c'est l'affaire de `confort`.
        let tour = faux_sysfs_avec_ecrans(&[("card0", "0000:04:00.0", 0, 2), ("card1", "0000:07:00.0", 0, 0)]);
        assert!(!sole_card_drives_display(tour.path()));
        assert!(!sole_card_drives_display(Path::new("/n/existe/pas")));
    }

    /// Un faux `/sys/class/drm` : des cartes et leur VRAM totale en octets.
    fn faux_sysfs_total(cartes: &[(&str, u64)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tempdir");
        for (i, (carte, total)) in cartes.iter().enumerate() {
            let cible = d.path().join(format!("0000:0{i}:00.0"));
            std::fs::create_dir_all(&cible).unwrap();
            std::fs::write(cible.join("gpu_busy_percent"), "0\n").unwrap();
            std::fs::write(cible.join("mem_info_vram_used"), "0\n").unwrap();
            std::fs::write(cible.join("mem_info_vram_total"), format!("{total}\n")).unwrap();
            std::fs::create_dir_all(d.path().join(carte)).unwrap();
            std::os::unix::fs::symlink(&cible, d.path().join(carte).join("device")).unwrap();
        }
        d
    }

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn deux_cartes_de_31_go_donnent_une_carte_dediee() {
        use crate::embedding_choice::CardClass;
        let d = faux_sysfs_total(&[("card0", 31 * GIB), ("card2", 31 * GIB)]);
        assert_eq!(card_class(d.path(), &|_| None), CardClass::Dedicated { vram_bytes: 31 * GIB });
    }

    /// La plus grosse carte décide : c'est celle que l'embarqueur prendra.
    #[test]
    fn la_plus_grosse_carte_decide() {
        use crate::embedding_choice::CardClass;
        let d = faux_sysfs_total(&[("card0", 2 * GIB), ("card1", 8 * GIB)]);
        assert_eq!(card_class(d.path(), &|_| None), CardClass::Dedicated { vram_bytes: 8 * GIB });
    }

    #[test]
    fn une_petite_carte_est_faible_et_aucune_carte_est_absente() {
        use crate::embedding_choice::CardClass;
        let d = faux_sysfs_total(&[("card0", 2 * GIB)]);
        assert_eq!(card_class(d.path(), &|_| None), CardClass::Weak { vram_bytes: 2 * GIB });
        let vide = tempfile::tempdir().unwrap();
        assert_eq!(card_class(vide.path(), &|_| None), CardClass::None);
        assert_eq!(card_class(Path::new("/n/existe/pas"), &|_| None), CardClass::None);
    }

    /// Un total illisible ne rend pas la carte « faible » : on ne déclare pas
    /// ce qu'on n'a pas mesuré.
    #[test]
    fn un_total_illisible_reste_une_carte_dediee_sans_chiffre() {
        use crate::embedding_choice::CardClass;
        let d = faux_sysfs(&[("card0", "0000:04:00.0", 90_000_000)]);
        assert_eq!(card_class(d.path(), &|_| None), CardClass::Dedicated { vram_bytes: 0 });
    }

    // ── Les quatre promesses ────────────────────────────────────────────
    //
    // `confort` en tenait trois sur quatre, et rien ne disait que la
    // quatrième manquait. Un régime dont une promesse s'évapore en silence
    // est pire qu'un régime absent : on croit avoir libéré le poste.

    /// **Les quatre, ensemble.** Ce test existe pour qu'une promesse ne puisse
    /// pas disparaître sans que quelque chose casse.
    #[test]
    fn confort_tient_ses_quatre_promesses() {
        let r = Regime::Confort;
        // 1 · le rapport cyclique laisse passer le compositeur — **sur sa
        //     carte** ; sur une autre, il n'a rien à laisser passer
        assert_eq!(r.duty_si(true), 60);
        assert_eq!(r.duty_si(false), 100);
        // 2 · les rafales sont courtes, donc interruptibles souvent — même
        //     condition
        assert_eq!(r.budget_caracteres_si(true), 2_048);
        assert_eq!(r.budget_caracteres_si(false), crate::embedder::EMBED_CHAR_BUDGET);
        // 3 · la carte : on ne peut pas exiger un index sans sysfs, mais on
        //     peut exiger que le régime *demande* à en choisir une — sous
        //     `plein` la réponse est `None` sans même regarder.
        assert!(
            Regime::Plein.carte_locale().is_none(),
            "plein n'impose aucune carte"
        );
        // 4 · l'inférence part au loin, et c'est celle qui manquait
        assert_eq!(
            Origine::voulue(Regime::Confort),
            Origine::Distante,
            "confort n'a pas de quatrième promesse s'il garde l'inférence locale"
        );
    }

    /// **La carte vaut pour les trois rôles, pas pour l'embarqueur seul.**
    /// L'ancien arbitrage — un OCR ne prend la carte que le temps d'un appel —
    /// est un raisonnement d'efficacité, et `confort` parle d'autre chose.
    #[test]
    fn la_carte_ne_distingue_plus_les_roles() {
        // Même source pour tous : `carte_embedder` n'est plus qu'un alias.
        assert_eq!(Regime::Confort.carte_embedder(), Regime::Confort.carte_locale());
        assert_eq!(Regime::Plein.carte_embedder(), Regime::Plein.carte_locale());
    }
}

/// **La précédence de l'origine, isolée de l'environnement réel.**
///
/// L'origine de l'inférence, sur des valeurs passées en paramètres : aucun
/// de ces tests ne touche aux variables du processus (3 octobre 2026 — deux
/// tests qui posent la même variable en parallèle finissent par se marcher
/// dessus, verrou de module ou non, dès qu'un troisième la lit).
#[cfg(test)]
mod tests_origine {
    use super::*;

    /// **Le cœur de la décision du 3 septembre.** `RAG3WEAVER_LOCAL_LLM` traîne
    /// dans un profil ; elle ne dit pas ce qu'on veut *maintenant*. Si elle
    /// gagnait, `confort` reprendrait la carte qu'il vient de libérer.
    #[test]
    fn sous_confort_une_variable_qui_traine_ne_reprend_pas_la_carte() {
        let o = Origine::voulue_si(Regime::Confort, None, true);
        assert_eq!(o, Origine::Distante);
    }

    /// Mais une intention posée **pour cette passe** gagne, elle : c'est la
    /// règle du module, appliquée à la bonne variable.
    #[test]
    fn une_intention_explicite_reprend_la_main() {
        let o = Origine::voulue_si(Regime::Confort, Some("local"), true);
        assert_eq!(o, Origine::Locale, "RAG3WEAVER_LLM=local doit pouvoir reprendre la carte");
    }

    /// Sous `plein`, rien ne change pour qui que ce soit : c'est la condition
    /// pour que ce travail n'ait aucun effet de bord.
    #[test]
    fn sous_plein_la_variable_decide_comme_avant() {
        let avec_locale = Origine::voulue_si(Regime::Plein, None, true);
        assert_eq!(avec_locale, Origine::Locale);
        let sans = Origine::voulue_si(Regime::Plein, None, false);
        assert_eq!(sans, Origine::Distante, "sans local, on va au nuage comme avant");
    }

    /// Une valeur inconnue se dit et ne décide pas — la même règle que pour le
    /// régime lui-même.
    #[test]
    fn une_valeur_illisible_ne_decide_rien() {
        let o = Origine::voulue_si(Regime::Plein, Some("nuageux"), true);
        assert_eq!(o, Origine::Locale, "on retombe sur la règle normale, pas sur un choix arbitraire");
    }
}
