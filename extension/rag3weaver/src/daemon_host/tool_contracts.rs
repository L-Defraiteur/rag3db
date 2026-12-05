//! Model-facing contracts for native step tools. Only the host chooses which
//! tools to offer. A personal template may replace their wording at each step.
use super::DaemonHost;
use crate::tools::ToolDef;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    description: String,
    parameters: Value,
}

type Contracts = BTreeMap<String, Contract>;

fn delivered() -> &'static Contracts {
    static ALL: OnceLock<Contracts> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../../templates/teammate/prompts/tools.json"))
            .expect("invalid shipped teammate/prompts/tools.json")
    })
}

pub(super) fn shipped(name: &str) -> ToolDef {
    let contract = &delivered()[name];
    ToolDef {
        name: name.into(),
        description: contract.description.clone(),
        parameters: contract.parameters.clone(),
    }
}

// The names (including a property literally named "description"), types,
// required fields and choices a native handler accepts stay unchanged.
fn shape(schema: &Value) -> Value {
    let mut shape = schema.clone();
    if let Some(obj) = shape.as_object_mut() {
        obj.remove("description");
        if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
            for prop in props.values_mut() {
                *prop = self::shape(prop);
            }
        }
        if let Some(items) = obj.get_mut("items") {
            *items = self::shape(items);
        }
    }
    shape
}

fn valid_descriptions(schema: &Value) -> bool {
    schema.get("description").is_none_or(Value::is_string)
        && schema
            .get("properties")
            .and_then(Value::as_object)
            .is_none_or(|props| props.values().all(valid_descriptions))
        && schema.get("items").is_none_or(valid_descriptions)
}

#[derive(Default, Debug, Clone)]
pub(super) struct Overrides(Contracts);

impl Overrides {
    pub(super) fn apply(&self, offered: &mut [ToolDef]) {
        for def in offered {
            if let Some(contract) = self.0.get(&def.name) {
                def.description.clone_from(&contract.description);
                def.parameters.clone_from(&contract.parameters);
            }
        }
    }
}

impl DaemonHost {
    pub(super) fn tool_wording(&self) -> Overrides {
        let Some(file) = self.user_prompt_file("tools.json") else {
            return Overrides::default();
        };
        let mut overrides = match serde_json::from_str::<Contracts>(&file) {
            Ok(contracts) => contracts,
            Err(error) => {
                eprintln!("[équipier] tools.json illisible ({error}), contrats livrés conservés");
                return Overrides::default();
            }
        };
        overrides.retain(|name, contract| {
            let valid = !contract.description.trim().is_empty() && valid_descriptions(&contract.parameters) && delivered().get(name)
                .is_some_and(|builtin| shape(&contract.parameters) == shape(&builtin.parameters));
            if !valid { eprintln!("[équipier] tools.json : nom ou schéma incompatible pour {name}, entrée ignorée"); }
            valid
        });
        Overrides(overrides)
    }
}
