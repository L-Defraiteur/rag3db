//! A declared service binding is not a provider connection. Admission belongs to its factory.
use super::ModelSource;
use crate::llm::{Finish, GenOptions, Llm, LlmError, TokenSink, Turn, Usage};
use std::sync::Arc;

/// The same source factory serves named roles and a backend's declared LLM.
pub type LlmFactory = Arc<dyn Fn(&ModelSource) -> Result<Arc<dyn Llm>, String> + Send + Sync>;

/// No factory is called until generate. In particular neither an opening nor reading metadata
/// acquires credentials. Do not cache a resolved client here: admission and scope belong to each invocation.
pub fn bind_llm(source: &ModelSource, factory: LlmFactory) -> Arc<dyn Llm> {
    Arc::new(BoundModel {
        source: source.clone(),
        factory,
    })
}
struct BoundModel {
    source: ModelSource,
    factory: LlmFactory,
}
impl Llm for BoundModel {
    fn name(&self) -> &str {
        &self.source.model
    }
    fn context_len(&self) -> usize {
        // The standard compatible client default, also used by configure_client when no override is declared.
        self.source.context_tokens.unwrap_or(128_000)
    }
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(Finish, Usage), LlmError> {
        let model = (self.factory)(&self.source).map_err(LlmError::Model)?;
        model.generate(turns, opts, sink)
    }
}
