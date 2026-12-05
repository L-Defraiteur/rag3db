//! Domain-independent chat application services. Frontends do not own the agent loop.
use crate::{
    agent::{Agent, AgentLimits, AgentRun, ToolBox, ToolOutputLimit},
    llm::{Flow, GenOptions, Llm, TokenSink, ToolCall, Turn},
    tools::ToolDef,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

pub type EventHandler = Arc<dyn Fn(Value) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatConfig {
    pub name: String,
    pub system_prompt: String,
    /// La déclaration d'avant du modèle de langage. Gardée : c'est un alias
    /// de `models.llm` — l'une ou l'autre, pas les deux.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llm: Option<LlmProvider>,
    /// **Les modèles, par capacité** : la même déclaration que dans un
    /// manifeste de backend (`crate::model_source::ModelSource`). Le chat
    /// lit `models.llm`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub models: crate::model_source::Modeles,
    /// An independently running JSON-lines backend host, not a shell command.
    #[serde(default)]
    pub backend_command: Vec<String>,
    /// None exposes the manifest's tools; [] exposes no backend tools.
    #[serde(default)]
    pub allowed_tools: Option<Vec<String>>,
    pub state_dir: PathBuf,
    #[serde(default)]
    pub completion_tool: Option<String>,
    #[serde(default = "iterations")]
    pub max_iterations: usize,
    #[serde(default = "tokens")]
    pub max_output_tokens: usize,
    /// A reply cut at max_tokens is relaunched with this text, at most this many times
    /// ([`crate::agent::AgentLimits::cut_relaunch`]); none by default.
    #[serde(default)]
    pub cut_relaunch: Option<(String, usize)>,
    /// The teammate's step this turn is (its task and number), said in the run's `RunStarted`.
    #[serde(default)]
    pub step: Option<crate::events::StepRef>,
    /// Sampling is provider-independent; models need not share the greedy default.
    #[serde(default)]
    pub temperature: f32,
    #[serde(default = "top_p")]
    pub top_p: f32,
    #[serde(default = "tool_output_bytes")]
    pub max_tool_output_bytes: usize,
}
fn tool_output_bytes() -> usize {
    32768
}
fn top_p() -> f32 {
    1.0
}
fn iterations() -> usize {
    12
}
fn tokens() -> usize {
    4096
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LlmProvider {
    /// `openai` (défaut) : un endpoint OpenAI-compatible à `base_url`, avec
    /// au besoin un Bearer statique (`api_key_env`). `vertex` : Gemini par
    /// Vertex AI — l'URL se construit depuis `project` et `location`, le
    /// jeton OAuth vient de [`crate::gcp_auth::TokenSource`]
    /// (`GOOGLE_APPLICATION_CREDENTIALS`), jamais d'une variable à la main.
    /// Limite avouée : le jeton est pris à la connexion et dure une heure —
    /// assez pour une passe ; une session plus longue recevra des 401.
    #[serde(default = "openai")]
    pub provider: String,
    #[serde(default)]
    pub base_url: Option<String>,
    pub model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
    /// Vertex seulement : le projet GCP ; à défaut, `GOOGLE_CLOUD_PROJECT`.
    #[serde(default)]
    pub project: Option<String>,
    /// Vertex seulement : `global` (défaut) ou une région.
    #[serde(default = "global")]
    pub location: String,
    #[serde(default = "context")]
    pub context_tokens: usize,
}
fn context() -> usize {
    32768
}
fn openai() -> String {
    "openai".into()
}
fn global() -> String {
    "global".into()
}
impl ChatConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut c: Self = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        if c.name.trim().is_empty()
            || c.system_prompt.trim().is_empty()
            || c.max_iterations == 0
            || c.max_iterations > 100
            || c.max_output_tokens == 0
            || c.max_tool_output_bytes < 1024
            || c.llm_source()?.context_tokens == Some(0)
            || !c.temperature.is_finite()
            || !(0.0..=2.0).contains(&c.temperature)
            || !c.top_p.is_finite()
            || c.top_p <= 0.0
            || c.top_p > 1.0
        {
            return Err("chat name/prompt and positive bounded agent limits are required".into());
        }
        if c.state_dir.is_relative() {
            c.state_dir = path.parent().unwrap_or(Path::new(".")).join(&c.state_dir);
        }
        Ok(c)
    }
}
impl ChatConfig {
    /// **Le modèle de langage de ce chat** : `models.llm`, ou la section
    /// `llm` d'avant. Les deux à la fois, ou aucune, c'est une erreur dite au
    /// chargement.
    pub fn llm_source(&self) -> Result<crate::model_source::ModelSource, String> {
        match (self.models.get(&crate::model_source::Capability::Llm), &self.llm) {
            (Some(_), Some(_)) => Err("`models.llm` et `llm` déclarent tous deux le modèle de langage : gardez-en un".into()),
            (Some(source), None) => Ok(source.clone()),
            (None, Some(legacy)) => Ok(legacy.source()),
            (None, None) => Err("ce chat ne déclare pas de modèle de langage : `models.llm` (ou `llm`) est requis".into()),
        }
    }

    /// Le client du modèle de langage déclaré, et d'où il calcule.
    #[cfg(feature = "openai-llm")]
    pub fn connect_llm(&self) -> Result<(std::sync::Arc<dyn crate::llm::Llm>, crate::model_source::Origin), String> {
        crate::model_source::connect_llm(&self.llm_source()?)
    }
}
impl LlmProvider {
    /// La même chose, dans la déclaration commune.
    pub fn source(&self) -> crate::model_source::ModelSource {
        use crate::model_source::{Addresses, ModelSource, Provider};
        let mut params = std::collections::BTreeMap::new();
        if self.provider == "vertex" {
            if let Some(project) = &self.project {
                params.insert("project".to_string(), project.clone());
            }
            params.insert("location".to_string(), self.location.clone());
        }
        ModelSource {
            provider: Provider::Compatible,
            address: Addresses::parse(self.base_url.as_deref().unwrap_or_default()),
            protocol: Some(self.provider.clone()),
            api_key_env: self.api_key_env.clone(),
            context_tokens: Some(self.context_tokens),
            params,
            ..ModelSource::local(self.model.clone())
        }
    }

    /// Gardé pour ses appelants : la connexion passe par la déclaration
    /// commune ([`crate::model_source::connect_llm`]).
    #[cfg(feature = "openai-llm")]
    pub fn connect(&self) -> Result<std::sync::Arc<dyn crate::llm::Llm>, String> {
        crate::model_source::connect_llm(&self.source()).map(|(llm, _)| llm)
    }
}

/// A serializable conversation; provider credentials do not belong here.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ChatSession {
    pub turns: Vec<Turn>,
    /// **The tokens counted over this conversation** (23 Nov 2026): kept with it, so a `--continue` or a restart of
    /// the host goes on counting; a conversation saved before starts at 0.
    #[serde(default)]
    pub tokens: crate::events::ConversationTokens,
    /// **The images of the next user turn** (24 Nov 2026): taken by [`ChatSession::run_with`], never saved.
    #[serde(skip)]
    pub pending_images: Vec<crate::llm::TurnImage>,
}
/// Ce qu'un tour publié prend en plus d'un tour d'atelier
/// ([`ChatSession::run_with`]) ; tout absent : un bus privé, un id généré.
#[derive(Default)]
pub struct ChatRunOptions<'a> {
    pub bus: Option<crate::events::EventBus>,
    pub run_id: Option<String>,
    pub meter: Option<Arc<crate::meter::Meter>>,
    pub stopped_by: Option<Arc<std::sync::Mutex<Option<String>>>>,
    /// Les outils dont l'appel réussi finit le tour ([`Agent::with_terminal_tools`]).
    pub terminal_tools: Vec<String>,
    /// Le budget des reculs du modèle pour ce tour ; absent :
    /// [`crate::llm::BUDGET_DES_RECULS_DU_CHAT`].
    pub retry_budget: Option<std::time::Duration>,
    /// **What a too-large tool output becomes** ([`crate::agent::ToolOutputSpill`]); absent, the plain bound
    /// (`max_tool_output_bytes`).
    pub tool_output_spill: Option<&'a (dyn crate::agent::ToolOutputSpill + Sync)>,
    /// **Where a cut tool output is kept whole** ([`crate::tool_outputs::OutputKeep`], 2 December 2026): the cut names
    /// its handle and `read_result` reads it; absent, the cut is a plain cut.
    pub tool_output_keep: Option<&'a crate::tool_outputs::OutputKeep>,
    /// The backend's ranking capability for whole tool outputs, after masking.
    pub tool_output_search: Option<&'a dyn crate::tool_outputs::OutputSearch>,
    /// **What the message's turn says of itself** (D3b, 30 November 2026): `{"origin": "host_instruction"}` when the
    /// host wrote it (a teammate's step), so that a reader never shows it as a person's message.
    pub user_metadata: Option<serde_json::Value>,
    /// **The menus of references** ([`crate::ref_menus`], 5 December 2026): `show_menu` and `act` over the turn's
    /// tools; absent, neither is offered.
    pub ref_menus: Option<&'a crate::ref_menus::Menus>,
}

impl ChatSession {
    pub fn new(prompt: &str) -> Self {
        Self {
            turns: vec![Turn::system(prompt)],
            tokens: Default::default(),
            pending_images: Vec::new(),
        }
    }
    pub fn run(
        &mut self,
        message: &str,
        llm: &dyn Llm,
        tools: &(dyn ToolBox + Sync),
        config: &ChatConfig,
        events: EventHandler,
        cancelled: Arc<AtomicBool>,
    ) -> Result<AgentRun, String> {
        self.run_with(message, llm, tools, config, events, cancelled, ChatRunOptions::default())
    }

    /// [`run`](Self::run), le tour **publié** : sur `options.bus` (celui du
    /// backend, que le flux de l'IDE relaie) au lieu d'un bus privé, sous
    /// `options.run_id`, compté par `options.meter`, et dit arrêté par qui
    /// remplit `options.stopped_by` (le chat de l'IDE, page 11).
    #[allow(clippy::too_many_arguments)]
    pub fn run_with(
        &mut self,
        message: &str,
        llm: &dyn Llm,
        tools: &(dyn ToolBox + Sync),
        config: &ChatConfig,
        events: EventHandler,
        cancelled: Arc<AtomicBool>,
        options: ChatRunOptions<'_>,
    ) -> Result<AgentRun, String> {
        if message.trim().is_empty() || message.len() > 128 * 1024 {
            return Err("message must contain 1..131072 bytes".into());
        }
        let mut user = Turn::user(message);
        // Its arrival (D3b, 30 Nov 2026): a thread orders by real times.
        user.at_ms = Some(crate::events::maintenant_ms());
        user.images = std::mem::take(&mut self.pending_images);
        if let Some(m) = &options.user_metadata {
            user.metadata = Some(m.clone());
        }
        self.turns.push(user);
        if let Some(name) = &config.completion_tool {
            if !tools.tool_defs().iter().any(|t| &t.name == name) {
                return Err(format!("completion tool {name} is not exposed"));
            }
        }
        let completion =
            crate::harness::CompletionTools::new(tools, config.completion_tool.as_deref());
        let bounded = ToolOutputLimit { search: options.tool_output_search,
            inner: &completion,
            max_bytes: config.max_tool_output_bytes,
            spill: options.tool_output_spill,
            keep: options.tool_output_keep,
        };
        // The menus over the bounded tools: `act` plays an action's tool by them, the way a direct call goes.
        let menus = options.ref_menus.map(|m| crate::ref_menus::RefMenus { inner: &bounded, menus: m, keep: options.tool_output_keep });
        let observed = ObservedTools {
            inner: match &menus {
                Some(m) => m as &(dyn ToolBox + Sync),
                None => &bounded as &(dyn ToolBox + Sync),
            },
            events: events.clone(),
            cancelled: cancelled.clone(),
        };
        let observed_llm = ObservedLlm {
            inner: llm,
            events: events.clone(),
        };
        let mut sink = ChatSink { events, cancelled };
        // Le bus du run : c'est par lui qu'un outil en mode fond rend tout de
        // suite et poste sa fin (la boucle le passe aux outils dans
        // `ToolInvocation`), et c'est la boîte (`with_inbox`) qui ramène cette
        // fin dans la conversation au tour suivant. Personne d'autre n'y est
        // abonné : s'il déborde, le plus ancien tombe, le chat ne ralentit pas.
        let retry_budget = options.retry_budget.unwrap_or(crate::llm::BUDGET_DES_RECULS_DU_CHAT);
        let bus = options.bus.unwrap_or_else(|| crate::events::EventBus::new(64));
        let mut agent = Agent::new(&observed_llm, &observed);
        if let Some(run_id) = options.run_id {
            agent = agent.with_run_id(run_id);
        }
        if let Some(meter) = options.meter {
            agent = agent.with_meter(meter);
        }
        if let Some(stopped_by) = options.stopped_by {
            agent = agent.with_stopped_by(stopped_by);
        }
        if !options.terminal_tools.is_empty() {
            agent = agent.with_terminal_tools(options.terminal_tools);
        }
        agent
            .with_conversation_tokens(self.tokens)
            .with_events(bus)
            .with_inbox()
            .with_completion_check(
                config
                    .completion_tool
                    .as_ref()
                    .map(|_| &completion as &dyn crate::agent::CompletionCheck),
            )
            .with_name(&config.name)
            .with_step(config.step.clone())
            .with_limits(AgentLimits {
                max_iterations: config.max_iterations,
                cut_relaunch: config.cut_relaunch.clone(),
                ..Default::default()
            })
            .with_gen_options(
                GenOptions::default()
                    .with_max_tokens(config.max_output_tokens)
                    .with_temperature(config.temperature)
                    .with_top_p(config.top_p)
                    .with_retry_budget(retry_budget),
            )
            .run(&mut self.turns, &mut sink)
            .map(|r| {
                self.tokens = r.conversation_tokens;
                r
            })
            .map_err(|e| e.to_string())
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let temporary = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        let mut file = fs::File::create(&temporary).map_err(|e| e.to_string())?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        fs::rename(temporary, path).map_err(|e| e.to_string())
    }
}
/// Per-generation measurements for any frontend or benchmark, regardless of provider.
struct ObservedLlm<'a> {
    inner: &'a dyn Llm,
    events: EventHandler,
}
impl Llm for ObservedLlm<'_> {
    fn context_len(&self) -> usize {
        self.inner.context_len()
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(crate::llm::Finish, crate::llm::Usage), crate::llm::LlmError> {
        (self.events)(json!({"event":"generation_start","model":self.name(),"turns":turns.len()}));
        let start = std::time::Instant::now();
        let result = self.inner.generate(turns, opts, sink);
        match &result {
            Ok((finish, usage)) => (self.events)(
                json!({"event":"generation_end","elapsed_ms":start.elapsed().as_millis(),"context_window":self.inner.context_len(),"finish":format!("{:?}",finish.reason),"prompt_tokens":usage.prompt_tokens,"completion_tokens":usage.completion_tokens,"cached_prompt_tokens":usage.cached_prompt_tokens,"retries":usage.retries}),
            ),
            Err(e) => (self.events)(
                json!({"event":"generation_end","elapsed_ms":start.elapsed().as_millis(),"error":e.to_string()}),
            ),
        }
        result
    }
}
struct ChatSink {
    events: EventHandler,
    cancelled: Arc<AtomicBool>,
}
impl TokenSink for ChatSink {
    fn on_reasoning(&mut self, delta: &str) -> Flow {
        if self.cancelled.load(Ordering::Relaxed) {
            return Flow::Stop;
        }
        (self.events)(json!({"event":"reasoning","text":delta}));
        Flow::Continue
    }
    fn on_token(&mut self, delta: &str) -> Flow {
        if self.cancelled.load(Ordering::Relaxed) {
            return Flow::Stop;
        }
        (self.events)(json!({"event":"token","text":delta}));
        Flow::Continue
    }
    fn on_retry(&mut self, event: &crate::llm::RetryEvent<'_>) -> Flow {
        if self.cancelled.load(Ordering::Relaxed) {
            return Flow::Stop;
        }
        if matches!(event.phase, crate::llm::RetryPhase::Scheduled) {
            (self.events)(json!({"event":"status","text":format!(
                "recul n° {} du modèle : {}, attente {} s (déjà {} s)",
                event.attempt,
                event.reason,
                event.wait.as_secs(),
                event.elapsed.as_secs()
            )}));
        }
        Flow::Continue
    }
}
struct ObservedTools<'a> {
    inner: &'a (dyn ToolBox + Sync),
    events: EventHandler,
    cancelled: Arc<AtomicBool>,
}
impl ToolBox for ObservedTools<'_> {
    fn tool_defs(&self) -> Vec<ToolDef> {
        self.inner.tool_defs()
    }
    fn call(&self, call: &ToolCall) -> Turn {
        self.call_in(call, "chat")
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        (self.events)(
            json!({"event":"tool_start","id":call.id,"name":call.name,"arguments":call.arguments}),
        );
        let result = if self.cancelled.load(Ordering::Relaxed) {
            Turn::tool_result(
                &call.id,
                &call.name,
                "{\"error\":\"cancelled before tool execution\"}",
            )
        } else {
            self.inner.call_in(call, run)
        };
        (self.events)(
            json!({"event":"tool_end","id":call.id,"name":call.name,"content":result.content}),
        );
        result
    }
}

/// Product-neutral artifacts. Callers grant one directory, never an arbitrary path.
pub struct ArtifactTools {
    pub root: PathBuf,
}
pub fn safe_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 120
        || name.starts_with('.')
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("use a simple filename containing letters, digits, '.', '-' or '_'".into());
    }
    Ok(())
}
impl ArtifactTools {
    fn execute(&self, call: &ToolCall) -> Result<Value, String> {
        if call.name != "save_artifact" {
            return Err("unknown artifact tool".into());
        }
        let args: Value = serde_json::from_str(&call.arguments).map_err(|e| e.to_string())?;
        let name = args["name"].as_str().ok_or("name missing")?;
        safe_name(name)?;
        let content = args["content"].as_str().ok_or("content missing")?;
        if content.len() > 2 * 1024 * 1024 {
            return Err("artifact exceeds 2 MiB".into());
        }
        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let path = self.root.join(name);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| {
                format!("cannot create artifact (existing files are not overwritten): {e}")
            })?;
        file.write_all(content.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(json!({"artifact":name,"bytes":content.len()}))
    }
}
impl ToolBox for ArtifactTools {
    fn call(&self, call: &ToolCall) -> Turn {
        let value = self.execute(call).unwrap_or_else(|e| json!({"error":e}));
        Turn::tool_result(&call.id, &call.name, value.to_string())
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        vec![ToolDef{name:"save_artifact".into(),description:"Save a user-requested text/JSON/deck export in the designated artifacts directory. Existing files are never overwritten; choose a new versioned filename.".into(),parameters:json!({"type":"object","additionalProperties":false,"required":["name","content"],"properties":{"name":{"type":"string"},"content":{"type":"string"}}})}]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::MockLlm;
    #[test]
    fn artifact_is_confined_and_never_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools {
            root: dir.path().into(),
        };
        let call = |name: &str| {
            ToolCall::new(
                "id",
                "save_artifact",
                json!({"name":name,"content":"Deck\n2 Forest"}).to_string(),
            )
        };
        assert!(tools.call(&call("../escape.txt")).content.contains("error"));
        assert!(!tools.call(&call("deck.txt")).content.contains("error"));
        assert!(tools.call(&call("deck.txt")).content.contains("error"));
    }
    fn config() -> ChatConfig {
        serde_json::from_value(json!({"name":"notebook","system_prompt":"Help with notes","llm":{"base_url":"http://localhost/v1","model":"test"},"state_dir":"unused"})).unwrap()
    }
    #[test]
    fn same_agent_runs_without_code_tools_and_session_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools {
            root: dir.path().into(),
        };
        let mut session = ChatSession::new("Help with notes");
        let run = session
            .run(
                "Hello",
                &MockLlm::new("Hello from notebook"),
                &tools,
                &config(),
                Arc::new(|_| {}),
                Arc::new(AtomicBool::new(false)),
            )
            .unwrap();
        assert_eq!(run.text, "Hello from notebook");
        let path = dir.path().join("session.json");
        session.save(&path).unwrap();
        let restored: ChatSession = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(restored.turns, session.turns);
    }
    /// **The host's instruction says it is the host's** (D3b, 30 November 2026): a turn run with the user turn's
    /// metadata keeps it on that turn, and in the saved session.
    #[test]
    fn a_turn_keeps_what_its_message_says_of_itself() {
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools { root: dir.path().into() };
        let mut session = ChatSession::new("Help with notes");
        session
            .run_with(
                "[Pas 1]\n\nBoîte aux lettres",
                &MockLlm::new("ok"),
                &tools,
                &config(),
                Arc::new(|_| {}),
                Arc::new(AtomicBool::new(false)),
                ChatRunOptions { user_metadata: Some(json!({ "origin": "host_instruction" })), ..Default::default() },
            )
            .unwrap();
        let user = session.turns.iter().find(|t| t.role == "user").expect("the user turn");
        assert_eq!(user.metadata, Some(json!({ "origin": "host_instruction" })));
    }
    /// **Every turn has its real time** (D3b, 30 November 2026: a task's thread merges the mailbox and the chat in the
    /// order of time, never guessed): the person's turn at its arrival, the assistant's when its answer came.
    #[test]
    fn every_turn_has_its_real_time() {
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools { root: dir.path().into() };
        let mut session = ChatSession::new("Help with notes");
        let before = crate::events::maintenant_ms();
        session.run("Hello", &MockLlm::new("Hi"), &tools, &config(), Arc::new(|_| {}), Arc::new(AtomicBool::new(false))).unwrap();
        let after = crate::events::maintenant_ms();
        for t in session.turns.iter().filter(|t| t.role == "user" || t.role == "assistant") {
            let at = t.at_ms.unwrap_or_else(|| panic!("the {} turn has no time", t.role));
            assert!(before <= at && at <= after, "the {} turn's time is real: {at}", t.role);
        }
    }
    #[test]
    fn cancellation_prevents_artifact_side_effects() {
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools {
            root: dir.path().into(),
        };
        let observed = ObservedTools {
            inner: &tools,
            events: Arc::new(|_| {}),
            cancelled: Arc::new(AtomicBool::new(true)),
        };
        let out = observed.call(&ToolCall::new(
            "id",
            "save_artifact",
            r#"{"name":"x.txt","content":"no"}"#,
        ));
        assert!(out.content.contains("cancelled"));
        assert!(!dir.path().join("x.txt").exists());
    }

    #[test]
    fn sampling_and_generation_metrics_are_shared_with_any_provider() {
        struct Inspect;
        impl Llm for Inspect {
            fn context_len(&self) -> usize {
                32768
            }
            fn generate(
                &self,
                turns: &[Turn],
                opts: &GenOptions,
                sink: &mut dyn TokenSink,
            ) -> Result<(crate::llm::Finish, crate::llm::Usage), crate::llm::LlmError> {
                assert_eq!(opts.temperature, 1.0);
                assert_eq!(opts.top_p, 0.95);
                assert_eq!(sink.on_reasoning("Provider reflection"), Flow::Continue);
                MockLlm::new("Configured response").generate(turns, opts, sink)
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let tools = ArtifactTools {
            root: dir.path().into(),
        };
        let events = Arc::new(std::sync::Mutex::new(Vec::new()));
        let observed = events.clone();
        let mut config = config();
        config.temperature = 1.0;
        config.top_p = 0.95;
        ChatSession::new("Hello")
            .run(
                "Hi",
                &Inspect,
                &tools,
                &config,
                Arc::new(move |e| observed.lock().unwrap().push(e)),
                Arc::new(AtomicBool::new(false)),
            )
            .unwrap();
        let events = events.lock().unwrap();
        assert!(events
            .iter()
            .any(|e| e["event"] == "reasoning" && e["text"] == "Provider reflection"));
        assert!(!events
            .iter()
            .any(|e| e["event"] == "token" && e["text"] == "Provider reflection"));
        assert_eq!(
            events
                .iter()
                .filter(|e| e["event"] == "generation_start")
                .count(),
            1
        );
        let end = events
            .iter()
            .find(|e| e["event"] == "generation_end")
            .unwrap();
        assert!(end["completion_tokens"].as_u64().unwrap() > 0);
        assert!(end["elapsed_ms"].is_number());
    }

    /// **No tool output is lost** (2 December 2026): with a keep, the cut stays within the bound and names a handle;
    /// `read_result` on it reads a line from the middle; a keep on the same folder, as after a restart, reads it too.
    #[test]
    fn a_cut_output_names_its_handle_and_read_result_reads_it_after_a_restart() {
        struct Large;
        impl ToolBox for Large {
            fn call(&self, call: &ToolCall) -> Turn {
                Turn::tool_result(&call.id, &call.name, (1..=10_000).map(|i| format!("ligne {i}\n")).collect::<String>())
            }
        }
        let d = tempfile::tempdir().unwrap();
        let keep = crate::tool_outputs::OutputKeep::new(d.path().join("tool-outputs"), "chat/b1");
        let tools = ToolOutputLimit { search: None, inner: &Large, max_bytes: 4096, spill: None, keep: Some(&keep) };
        assert!(tools.tool_defs().iter().any(|t| t.name == "read_result"), "read_result is offered");
        let cut = tools.call_in(&ToolCall::new("c1", "run_command", "{}"), "run-1").content;
        assert!(cut.len() <= 4096 && cut.starts_with("ligne 1\n") && !cut.contains("ligne 5000\n"), "{cut}");
        let handle = cut.split("handle=\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or_else(|| panic!("a handle: {cut}")).to_string();
        assert!(handle.starts_with("output:chat/b1/"), "{handle}");
        let read = |t: &ToolOutputLimit| t.call_in(&ToolCall::new("c2", "read_result", &serde_json::json!({ "handle": handle, "offset": 4999, "limit": 1 }).to_string()), "run-1").content;
        let first = read(&tools);
        assert!(first.lines().nth(1) == Some("ligne 5000") && first.contains("of 10000"), "{first}");
        let again = crate::tool_outputs::OutputKeep::new(d.path().join("tool-outputs"), "chat/b1");
        let after = ToolOutputLimit { search: None, inner: &Large, max_bytes: 4096, spill: None, keep: Some(&again) };
        assert_eq!(read(&after), first, "the handle survives a new keep on the same folder");
        let unknown = after.call_in(&ToolCall::new("c3", "read_result", r#"{"handle": "output:chat/b1/run-1/nothing"}"#), "run-1").content;
        assert!(unknown.contains("unknown or expired") && unknown.contains("output:chat/b1/run-1/nothing"), "{unknown}");
    }

    #[test]
    fn oversized_tool_output_preserves_prefix_and_marks_omitted_lines() {
        struct Large;
        impl ToolBox for Large {
            fn call(&self, call: &ToolCall) -> Turn {
                Turn::tool_result(
                    &call.id,
                    &call.name,
                    "élément de collection\n".repeat(10000),
                )
            }
        }
        let tools = ToolOutputLimit { search: None,
            inner: &Large,
            max_bytes: 1024,
            spill: None,
            keep: None,
        };
        let result = tools.call(&ToolCall::new("stable-id", "read", "{}"));
        assert_eq!(result.tool_call_id.as_deref(), Some("stable-id"));
        assert_eq!(result.tool_name.as_deref(), Some("read"));
        assert!(result.content.starts_with("élément de collection\n"));
        assert!(result.content.len() <= 1024);
        let shown = result.content.matches("élément de collection\n").count();
        assert!(result
            .content
            .contains(&format!("{} more lines (output truncated)", 10000 - shown)));
        let long_line = "🙂".repeat(10000);
        let bounded = crate::agent::truncate_tool_output(&long_line, 1024);
        assert!(bounded.len() <= 1024);
        assert!(bounded.contains("more bytes"));
        assert_eq!(crate::agent::truncate_tool_output("small", 1024), "small");
    }

    /// The cut keeps a share of the room for the head and the rest for the tail, on whole lines, and says what it
    /// left out.
    #[test]
    fn a_cut_keeps_the_head_and_the_tail_on_whole_lines() {
        let text: String = (1..=1000).map(|i| format!("line-{i:04}\n")).collect();
        let cut = crate::agent::cut_tool_output(&text, 1100, 0.2);
        assert!(cut.len() <= 1100, "{}", cut.len());
        assert!(cut.starts_with("line-0001\n") && cut.ends_with("line-1000\n"), "{cut}");
        assert!(!cut.contains("line-0500"), "the middle is left out");
        let head = cut.lines().take_while(|l| l.starts_with("line-")).count();
        let tail = cut.lines().rev().take_while(|l| l.starts_with("line-")).count();
        assert!(head > 0 && tail > 2 * head, "a fifth for the head: {head} and {tail}");
        assert!(cut.contains(&format!("{} lines", 1000 - head - tail)) && cut.contains("head and tail kept"), "{cut}");
        assert_eq!(crate::agent::cut_tool_output("small", 1100, 0.2), "small");
        assert_eq!(crate::agent::cut_tool_output(&text, 1100, 1.0), crate::agent::truncate_tool_output(&text, 1100));
    }
}

#[cfg(all(test, feature = "code"))]
mod output_search_tests;
