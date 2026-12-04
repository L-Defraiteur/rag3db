//! Pure advice over facts already checked by the source owner and the FINAL tool catalog.
//! No file access, detection, reception, tool call, backend selection or prompt ranking.
//! The borrowed values are host-side facts, not an HTTP DTO or an authorization mechanism.
use crate::tools::ToolDef;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatFact {
    /// TTY's metadata recognition only; worksheet validity is NOT established.
    XlsxContainer,
    /// Includes unknown/incomplete/over-budget and ordinary text/CSV: no XLSX advice.
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    Attachment,
    TextRead,
}
/// A view of an ALREADY resolved task reference. Does not resolve or validate storage.
pub struct Occurrence<'a> {
    pub scope: &'a str,
    pub handle: &'a str,
    pub path: &'a str,
    pub sha256: &'a str,
}
/// A separately authorized mapping to a reader. Never derived from a backend enum.
/// The owner must have established that this call can reach this occurrence/version.
pub struct DirectRead<'a> {
    pub occurrence_handle: &'a str,
    pub sha256: &'a str,
    pub tool: &'a str,
    pub arguments: &'a Value,
    pub contract_sha256: &'a str,
}
#[derive(Debug, PartialEq)]
pub struct Action {
    pub tool: String,
    pub arguments: Value,
    pub contract_sha256: String,
}
#[derive(Debug, PartialEq)]
pub struct Hint {
    pub text: String,
    pub action: Action,
    pub occurrence_handle: String,
    pub sha256: String,
}
/// Names, descriptions AND parameter contracts are tied to the offered snapshot.
pub fn contract_sha256(def: &ToolDef) -> String {
    let bytes = serde_json::to_vec(
        &json!({"name":def.name,"description":def.description,"parameters":def.parameters}),
    )
    .expect("JSON values serialize");
    format!("{:x}", Sha256::digest(bytes))
}
fn unique<'a>(catalog: &'a [ToolDef], name: &str) -> Option<&'a ToolDef> {
    let mut found = catalog.iter().filter(|d| d.name == name);
    let d = found.next()?;
    if found.next().is_some() {
        None
    } else {
        Some(d)
    }
}
fn valid_action(def: &ToolDef, args: &Value) -> bool {
    // Catalog schemas are already supplied by the host. Unknown/invalid references fail closed.
    serde_json::to_vec(args).is_ok_and(|b| b.len() <= 2048)
        && jsonschema::validator_for(&def.parameters).is_ok_and(|v| v.is_valid(args))
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn reference_shape(r: &Occurrence<'_>, scope: &str) -> bool {
    if scope.is_empty() || r.scope != scope || !digest(r.sha256) {
        return false;
    }
    let Some(id) = r.handle.strip_prefix("attachment:") else {
        return false;
    };
    if id.len() != 32
        || !id
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return false;
    }
    let Some(name) = r.path.strip_prefix(&format!("pieces/{id}/file-")) else {
        return false;
    };
    !name.is_empty()
        && name.len() <= 255
        && !matches!(name, "." | "..")
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\'))
}
/// Recompute for each final catalog snapshot. A Hint is advice, never a capability:
/// the real tool's guards and version check still apply at execution.
pub fn for_occurrence(
    r: &Occurrence<'_>,
    scope: &str,
    observed_sha256: &str,
    fact: FormatFact,
    trigger: Trigger,
    catalog: &[ToolDef],
    direct: Option<&DirectRead<'_>>,
) -> Option<Hint> {
    if fact != FormatFact::XlsxContainer
        || !reference_shape(r, scope)
        || r.sha256 != observed_sha256
    {
        return None;
    }
    let action = direct.and_then(|binding| {
        if binding.occurrence_handle != r.handle
            || binding.sha256 != r.sha256
            || !matches!(binding.tool, "describe_document" | "read_document")
        {
            return None;
        }
        let def = unique(catalog, binding.tool)?;
        let path = binding.arguments.get("path")?.as_str()?;
        // A mapping may name another authorized relative path, but never invent an absolute one.
        if path.is_empty()
            || !std::path::Path::new(path)
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
            || path.contains('\\')
            || binding.arguments["sha256"] != r.sha256
            || contract_sha256(def) != binding.contract_sha256
            || !valid_action(def, binding.arguments)
        {
            return None;
        }
        Some(Action {
            tool: def.name.clone(),
            arguments: binding.arguments.clone(),
            contract_sha256: binding.contract_sha256.into(),
        })
    });
    let (action,next) = match action {
        Some(a) => (a,"Un lecteur est actuellement offert ; l'appel indiqué reste soumis à ses gardes et à la version du fichier."),
        None => {
            let def = unique(catalog,"backend_templates")?;
            // Literal phrase present in the shipped donnees README, not a goal-dependent recommendation.
            let args = json!({"query":"classeur"});
            if !valid_action(def,&args) { return None; }
            (Action {tool:def.name.clone(),arguments:args,contract_sha256:contract_sha256(def)},
             "La découverte de capacités est offerte ; elle n'est pas un lecteur déjà appelable. Aucun import ni backend n'est requis pour recevoir ou conserver ce fichier.")
        }
    };
    let intro = match trigger {
        Trigger::Attachment => "Conteneur XLSX reconnu dans le workspace de la tâche (métadonnées, pas validation des cellules).",
        Trigger::TextRead => "Conteneur XLSX reconnu : une lecture texte n'est pas adaptée à ce fichier structuré (cellules non validées).",
    };
    let text = format!("{intro} {next} Aucune action automatique.");
    if text.chars().count() > 512 {
        return None;
    }
    Some(Hint {
        text,
        action,
        occurrence_handle: r.handle.into(),
        sha256: r.sha256.into(),
    })
}
