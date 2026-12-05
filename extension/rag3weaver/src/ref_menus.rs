//! **The menus of a reference** (5 December 2026, the catalogue's rule; design in
//! `docs/rag3weaver-archi/05-12-2026/05-show-menu-et-act.md`): two tools with a fixed schema, `show_menu {ref}` and
//! `act {ref, action, args}`. A genre's menu is a template, `templates/teammate/menus/<genre>.json`; an action names
//! an existing tool, which `act` calls by the same way as a direct call.
use crate::agent::ToolBox;
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use std::path::Path;

pub const SHOW_MENU: &str = "show_menu";
pub const ACT: &str = "act";
/// Where the menus live, under `templates/`.
pub const MENUS_DIR: &str = "teammate/menus/";

/// The menus in force.
#[derive(Debug, Default)]
pub struct Menus {}

impl Menus {
    pub fn load(_config: Option<&Path>) -> Result<Menus, String> {
        Ok(Menus::default())
    }
}

/// The tools of a turn, with the two of the menus.
pub struct RefMenus<'a> {
    pub inner: &'a (dyn ToolBox + Sync),
    pub menus: &'a Menus,
    pub keep: Option<&'a crate::tool_outputs::OutputKeep>,
}

impl ToolBox for RefMenus<'_> {
    fn call(&self, call: &ToolCall) -> Turn {
        self.inner.call(call)
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        self.inner.call_in(call, run)
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &crate::agent::ToolInvocation) -> Turn {
        self.inner.call_with(call, run, inv)
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        self.inner.tool_defs()
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
}

#[cfg(test)]
#[path = "ref_menus_tests.rs"]
mod tests;
