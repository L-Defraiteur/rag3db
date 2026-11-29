//! **The models a template names by role** (Lucie, 28 Nov 2026: « large → gemini-3.8-flash, small → qwen… », so that
//! the templates speak in technical identifiers without imposing a stack of providers). `templates/models/roles.json`
//! gives each role an ordered list of model names, the first one declared winning: the folder's manifest
//! (`models.llm`) first, at an equal name, else `templates/models/catalog.json`, which holds whole sources. The user's
//! own files of these names under her configuration take their place, a role or an entry at a time, read again at
//! each use; the folder's manifest (its key `roles`) takes the place of both for the roles it names. `large` with no name is the teammate's own model; a role with no model declared falls back to `large`,
//! and the fallback is said. A name that is no role is looked up as a model name of the manifest, as before roles.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::model_source::{ModelSource, Modeles};

use super::DaemonHost;

const USER_MODELS: &str = "templates/models";
const SHIPPED_ROLES: &str = include_str!("../../templates/models/roles.json");

#[derive(Deserialize)]
struct RolesFile {
    roles: BTreeMap<String, Vec<String>>,
}


/// What a list of roles or names resolves to: the source to call, `None` for the teammate's own model, and the
/// fallback to say, if one happened.
#[derive(Debug, Default)]
pub(crate) struct Resolved {
    pub source: Option<ModelSource>,
    pub said: Option<String>,
}

impl DaemonHost {
    /// **Sets a role, on the user's yes** (`POST /ide/roles {role, models}`, « À intervenir », 29 Nov 2026): the role's
    /// key of her own `roles.json` becomes `models` (an empty list gives the role back to its default), the rest of the
    /// file kept, written beside and renamed; refused when the call does not carry the user's title, nothing written.
    pub fn set_role(&self, by: &serde_json::Value, body: &serde_json::Value) -> Result<serde_json::Value, String> {
        if by["kind"] != "human" {
            return Err("a role is set on the user's yes only: this call does not carry the user's title".into());
        }
        let role = body["role"].as_str().map(str::trim).filter(|r| !r.is_empty()).ok_or("a role needs `role`, its name")?;
        let models: Vec<String> = body["models"].as_array().ok_or("`models` is a list of model names")?.iter().map(|m| m.as_str().map(str::to_string).ok_or("`models` holds names, strings")).collect::<Result<_, _>>()?;
        let roots = self.racines_de_code()?;
        let path = roots.config.join(USER_MODELS).join("roles.json");
        let mut v: serde_json::Value = match std::fs::read_to_string(&path) {
            Ok(t) if !t.trim().is_empty() => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))?,
            _ => serde_json::json!({}),
        };
        let roles = v.as_object_mut().ok_or("roles.json is not an object")?.entry("roles").or_insert_with(|| serde_json::json!({}));
        roles.as_object_mut().ok_or("`roles` is not an object")?.insert(role.to_string(), serde_json::json!(models));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let tmp = path.with_extension("json.new");
        std::fs::write(&tmp, serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(serde_json::json!({ "role": role, "models": models, "roles": path }))
    }

    /// **The roles that name models none of which resolves** (« À intervenir », 29 Nov 2026): for each, its names and
    /// the names that do resolve (the catalog's and those the registered folders' manifests declare).
    pub(crate) fn unresolved_roles(&self) -> Vec<serde_json::Value> {
        let mut resolvable: std::collections::BTreeSet<String> = self.model_catalog().iter().map(|s| Modeles::nom(s).to_string()).collect();
        if let Ok(roots) = self.racines_de_code() {
            for m in roots.registered_manifests() {
                let Some(v) = std::fs::read_to_string(&m).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { continue };
                let llm = &v["models"]["llm"];
                let list: Vec<&serde_json::Value> = llm.as_array().map(|a| a.iter().collect()).unwrap_or_else(|| vec![llm]);
                resolvable.extend(list.iter().filter_map(|s| s["name"].as_str().or(s["model"].as_str()).map(str::to_string)));
            }
        }
        self.model_roles()
            .into_iter()
            .filter(|(_, names)| !names.is_empty() && !names.iter().any(|n| resolvable.contains(n)))
            .map(|(role, names)| serde_json::json!({ "role": role, "names": names, "resolvable": resolvable.iter().collect::<Vec<_>>() }))
            .collect()
    }

    fn user_models_file(&self, file: &str) -> Option<String> {
        let roots = self.racines_de_code().ok()?;
        std::fs::read_to_string(roots.config.join(USER_MODELS).join(file)).ok().filter(|t| !t.trim().is_empty())
    }

    /// The roles: the shipped ones, each role the user's file names in its place.
    pub(crate) fn model_roles(&self) -> BTreeMap<String, Vec<String>> {
        let mut roles = serde_json::from_str::<RolesFile>(SHIPPED_ROLES).map(|f| f.roles).unwrap_or_default();
        if let Some(t) = self.user_models_file("roles.json") {
            match serde_json::from_str::<RolesFile>(&t) {
                Ok(f) => roles.extend(f.roles),
                Err(e) => eprintln!("[rôles] roles.json de l'utilisatrice illisible ({e}) : les rôles livrés restent"),
            }
        }
        roles
    }

    /// The catalog: the shipped sources, each one the user's file names in its place, the others added.
    pub(crate) fn model_catalog(&self) -> Vec<ModelSource> {
        // One fusion for the host and the places without one (29 Nov 2026): `model_source::catalog_from`.
        crate::model_source::catalog_from(self.user_models_file("catalog.json").as_deref())
    }

    /// A model name: the manifest's own at that name, else the catalog's.
    fn declared(manifest: &Modeles, catalog: &[ModelSource], name: &str) -> Option<ModelSource> {
        manifest.modele_de_langage(name).ok().cloned().or_else(|| catalog.iter().find(|c| Modeles::nom(c) == name).cloned())
    }

    /// **The model for `wanted`**, roles or names, in order: the first one that resolves. The folder's own roles
    /// (its manifest's key `roles`) take the place of the shipped and the user's ones of the same name. A role none of
    /// whose models is declared falls back to `large`, said.
    pub(crate) fn resolve_model(&self, manifest: &Modeles, folder_roles: &BTreeMap<String, Vec<String>>, wanted: &[String]) -> Resolved {
        let (mut roles, catalog) = (self.model_roles(), self.model_catalog());
        roles.extend(folder_roles.iter().map(|(k, v)| (k.clone(), v.clone())));
        let large = |said: Option<String>| Resolved {
            source: roles.get("large").into_iter().flatten().find_map(|n| Self::declared(manifest, &catalog, n)),
            said,
        };
        for w in wanted {
            match roles.get(w) {
                Some(names) if w == "large" && names.is_empty() => return Resolved::default(),
                Some(names) => match names.iter().find_map(|n| Self::declared(manifest, &catalog, n)) {
                    Some(source) => return Resolved { source: Some(source), said: None },
                    None => {
                        let tried = if names.is_empty() { "aucun".to_string() } else { names.join(", ") };
                        let fallback = if w == "large" { "le modèle par défaut du manifeste sert" } else { "repli sur le rôle « large »" };
                        return large(Some(format!("le rôle « {w} » n'a aucun modèle déclaré ({tried}) : {fallback}")));
                    }
                },
                None => {
                    if let Ok(source) = manifest.modele_de_langage(w) {
                        return Resolved { source: Some(source.clone()), said: None };
                    }
                }
            }
        }
        Resolved::default()
    }

    /// **The model that reads images for a task** (24 Nov 2026): the role `vision`, resolved as the templates' roles
    /// are; the teammate's own model when it resolves to none. A fallback is said in the task's mailbox.
    pub(crate) fn vision_model(&self, t: &super::taches::Tache, files: &super::teammate::TeammateFiles) -> Result<(String, std::sync::Arc<dyn crate::llm::Llm>), String> {
        self.with_backend_id(&t.id, |b| {
            let p = b.prepared();
            let resolved = self.resolve_model(&p.manifest.models, &p.manifest.roles, &["vision".to_string()]);
            if let Some(said) = &resolved.said {
                let _ = files.append_with("host", "role", None, said, &serde_json::json!({ "for": "read_image", "wanted": ["vision"] }));
            }
            match &resolved.source {
                Some(source) => Ok((Modeles::nom(source).to_string(), (self.modele_nomme)(source)?)),
                None => Ok(("large".to_string(), self.llm_du_chat(&t.manifest, &p)?)),
            }
        })?
    }
}
