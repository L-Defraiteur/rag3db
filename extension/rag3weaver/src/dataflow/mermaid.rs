//! Mermaid flowchart parser and exporter for dataflow graphs.
//!
//! Supports a subset of Mermaid syntax:
//! - `graph LR` or `graph TD` header
//! - Node declarations: `instance_name["NodeType(key='value', ...)"]`
//! - Edge declarations: `from -->|port| to` or `from -->|from_port:to_port| to`
//! - Comments: `%% ...`
//! - Template variables: `$var_name` in config values

use std::collections::HashMap;
use std::fmt;

use super::checkpoint::{EdgeDef, GraphDefinition, NodeDef};

// ─── Error ───────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub enum MermaidError {
    MissingHeader,
    InvalidNodeDecl { line: usize, detail: String },
    InvalidEdge { line: usize, detail: String },
    UnknownVariable { line: usize, var: String },
    UnparsableLine { line: usize, content: String },
}

impl fmt::Display for MermaidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader => write!(f, "missing 'graph LR' or 'graph TD' header"),
            Self::InvalidNodeDecl { line, detail } => {
                write!(f, "line {line}: invalid node declaration: {detail}")
            }
            Self::InvalidEdge { line, detail } => {
                write!(f, "line {line}: invalid edge: {detail}")
            }
            Self::UnknownVariable { line, var } => {
                write!(f, "line {line}: unknown variable ${var}")?;
                // A group of a regular expression, written as a variable of the tool (29 November 2026).
                if !var.is_empty() && var.chars().all(|c| c.is_ascii_digit()) {
                    write!(f, " — a group of a regular expression is written \"${{{var}}}\" in a tool sheet, between double quotes (between backticks, Rhai reads ${{{var}}} as an interpolation), never ${var}")?;
                }
                Ok(())
            }
            Self::UnparsableLine { line, content } => {
                write!(f, "line {line}: cannot parse: {content}")
            }
        }
    }
}

// ─── Parser ──────────────────────────────────────────────────────────────────

/// Parse a Mermaid flowchart string into a GraphDefinition.
pub fn parse_mermaid(input: &str) -> Result<GraphDefinition, MermaidError> {
    parse_mermaid_template(input, &HashMap::new())
}

/// Parse a Mermaid flowchart with variable substitution.
///
/// Variables in config values (`$var_name`) are replaced by entries in `vars`.
pub fn parse_mermaid_template(
    input: &str,
    vars: &HashMap<String, String>,
) -> Result<GraphDefinition, MermaidError> {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut header_found = false;

    for (line_idx, raw_line) in input.lines().enumerate() {
        let line_num = line_idx + 1;

        // Strip comments
        let line = match raw_line.find("%%") {
            Some(pos) => &raw_line[..pos],
            None => raw_line,
        };
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        // Header
        if !header_found {
            if line.starts_with("graph ") {
                header_found = true;
                continue;
            }
            return Err(MermaidError::MissingHeader);
        }

        // Try edge first (contains -->)
        if line.contains("-->") {
            // **Les nœuds peuvent être déclarés dans la ligne d'arête.**
            // `a["A()"] -->|p| b["B()"]` est du Mermaid courant, et c'est ce
            // qu'un modèle écrit spontanément — mesuré le 30 août 2026, où
            // gemini a produit deux arêtes et zéro nœud déclaré, donc un
            // graphe inutilisable. Les chercher ici coûte une ligne et évite
            // d'exiger une forme que nous seuls connaissons.
            for morceau in [
                line.split("-->").next().unwrap_or(""),
                line.split("-->").nth(1).unwrap_or(""),
            ] {
                let morceau = morceau.trim().trim_start_matches('|');
                let morceau = match morceau.find('|') {
                    Some(i) => morceau[i + 1..].trim(),
                    None => morceau,
                };
                // La forme à tirets laisse l'étiquette collée au nœud source.
                let morceau = match morceau.rfind("--") {
                    Some(i) if morceau[..i].contains("[\"") => morceau[..i].trim(),
                    _ => morceau,
                };
                if morceau.contains("[\"") {
                    let node = parse_node(morceau, line_num, vars)?;
                    if !nodes.iter().any(|n: &NodeDef| n.name == node.name) {
                        nodes.push(node);
                    }
                }
            }
            let edge = parse_edge(line, line_num)?;
            edges.push(edge);
            continue;
        }

        // Try node declaration (contains [")
        if line.contains("[\"") {
            let node = parse_node(line, line_num, vars)?;
            nodes.push(node);
            continue;
        }

        return Err(MermaidError::UnparsableLine {
            line: line_num,
            content: line.to_string(),
        });
    }

    if !header_found {
        return Err(MermaidError::MissingHeader);
    }

    Ok(GraphDefinition { nodes, edges })
}

/// Parse `instance_name["NodeType(key='value', key=123)"]`
fn parse_node(
    line: &str,
    line_num: usize,
    vars: &HashMap<String, String>,
) -> Result<NodeDef, MermaidError> {
    let err = |detail: &str| MermaidError::InvalidNodeDecl {
        line: line_num,
        detail: detail.to_string(),
    };

    // Split at ["
    let bracket_pos = line.find("[\"").ok_or_else(|| err("missing [\""))?;
    let name = line[..bracket_pos].trim();
    if name.is_empty() {
        return Err(err("empty node name"));
    }

    // Find closing "]
    let close = line.rfind("\"]").ok_or_else(|| err("missing \"]"))?;
    let inner = &line[bracket_pos + 2..close];

    // Split NodeType(params) or just NodeType
    let (node_type, config) = if let Some(paren_pos) = inner.find('(') {
        let close_paren = inner.rfind(')').ok_or_else(|| err("missing closing )"))?;
        let ntype = inner[..paren_pos].trim();
        let params_str = &inner[paren_pos + 1..close_paren];
        let config = parse_config_params(params_str, line_num, vars)?;
        (ntype, config)
    } else {
        (inner.trim(), serde_json::json!({}))
    };

    if node_type.is_empty() {
        return Err(err("empty node type"));
    }

    Ok(NodeDef {
        name: name.to_string(),
        node_type: node_type.to_string(),
        config,
    })
}

/// Parse `key='value', key=123, key=true` into JSON object.
fn parse_config_params(
    params: &str,
    line_num: usize,
    vars: &HashMap<String, String>,
) -> Result<serde_json::Value, MermaidError> {
    let mut map = serde_json::Map::new();
    let params = params.trim();
    if params.is_empty() {
        return Ok(serde_json::Value::Object(map));
    }

    // Split by commas, respecting quoted strings
    let parts = split_params(params);

    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }

        let eq_pos = part.find('=').ok_or_else(|| MermaidError::InvalidNodeDecl {
            line: line_num,
            detail: format!("missing '=' in param: {part}"),
        })?;

        let key = part[..eq_pos].trim();
        let raw_value = part[eq_pos + 1..].trim();

        let value = parse_value(raw_value, line_num, vars)?;
        map.insert(key.to_string(), value);
    }

    Ok(serde_json::Value::Object(map))
}

/// Split params by comma, but not inside quotes.
pub(crate) fn split_params(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut in_quote = false;
    let mut quote_char = '\'';
    let mut depth = 0usize;
    let mut escaped = false;

    for (i, ch) in input.char_indices() {
        if escaped { escaped = false; continue; }
        if in_quote && ch == '\\' { escaped = true; continue; }
        if !in_quote && (ch == '\'' || ch == '"') {
            in_quote = true;
            quote_char = ch;
        } else if in_quote && ch == quote_char {
            in_quote = false;
        } else if !in_quote && (ch == '{' || ch == '[') {
            depth += 1;
        } else if !in_quote && (ch == '}' || ch == ']') {
            depth = depth.saturating_sub(1);
        } else if !in_quote && depth == 0 && ch == ',' {
            parts.push(&input[start..i]);
            start = i + 1;
        }
    }
    parts.push(&input[start..]);
    parts
}

/// Parse a single config value: 'string', $var, number, bool.
fn parse_value(
    raw: &str,
    line_num: usize,
    vars: &HashMap<String, String>,
) -> Result<serde_json::Value, MermaidError> {
    if raw.starts_with('{') || raw.starts_with('[') {
        return serde_json::from_str(raw).map_err(|e| MermaidError::InvalidNodeDecl {
            line: line_num, detail: format!("configuration JSON invalide : {e}")
        });
    }
    // Quoted string
    if (raw.starts_with('\'') && raw.ends_with('\''))
        || (raw.starts_with('"') && raw.ends_with('"'))
    {
        let inner = &raw[1..raw.len() - 1];
        let resolved = substitute_vars(inner, line_num, vars)?;
        return Ok(serde_json::Value::String(resolved));
    }

    // Bare $variable — typed by inference, exactly like a bare literal would be.
    //
    // Before the 25 August 2026 fix this always produced a JSON string, so
    // `limit=$limit` with `limit = "10"` gave `{"limit": "10"}`, every consumer
    // doing `.as_u64()` got `None`, and the default silently applied: the
    // `limit` and `gpu_batch_size` of every shipped template were never
    // honoured. A *quoted* `'$var'` still yields a string — the quotes are the
    // author saying "this is text", and a query that happens to be `42` must
    // stay `"42"`.
    if raw.starts_with('$') {
        let var_name = &raw[1..];
        // **Un chemin pointé** (`$element.title`, ForEachNode, 25 octobre
        // 2026) : sa racine doit être une variable ; le chemin suit sa valeur, et
        // la substitution de l'appel le résout dans l'objet.
        if let (None, Some((racine, chemin))) = (vars.get(var_name), var_name.split_once('.')) {
            let val = vars.get(racine).ok_or_else(|| MermaidError::UnknownVariable { line: line_num, var: racine.to_string() })?;
            return Ok(serde_json::Value::String(format!("{val}.{chemin}")));
        }
        let val = vars.get(var_name).ok_or_else(|| MermaidError::UnknownVariable {
            line: line_num,
            var: var_name.to_string(),
        })?;
        return Ok(infer_scalar(val));
    }

    Ok(infer_scalar(raw))
}

/// Type a bare token the way Mermaid config literals are typed:
/// `true`/`false` → bool, integer → i64, float → f64, anything else → string.
fn infer_scalar(raw: &str) -> serde_json::Value {
    if raw == "true" {
        return serde_json::Value::Bool(true);
    }
    if raw == "false" {
        return serde_json::Value::Bool(false);
    }
    if let Ok(n) = raw.parse::<i64>() {
        return serde_json::json!(n);
    }
    if let Ok(n) = raw.parse::<f64>() {
        return serde_json::json!(n);
    }
    serde_json::Value::String(raw.to_string())
}

/// Replace `$var` occurrences inside a string.
fn substitute_vars(
    input: &str,
    line_num: usize,
    vars: &HashMap<String, String>,
) -> Result<String, MermaidError> {
    if !input.contains('$') {
        return Ok(input.to_string());
    }

    let mut result = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();

    while let Some((i, ch)) = chars.next() {
        if ch == '$' {
            // Collect variable name (alphanumeric + underscore)
            let var_start = i + 1;
            let mut var_end = var_start;
            while let Some(&(j, c)) = chars.peek() {
                if c.is_alphanumeric() || c == '_' {
                    var_end = j + c.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            let var_name = &input[var_start..var_end];
            if var_name.is_empty() {
                result.push('$');
                continue;
            }
            let val = vars.get(var_name).ok_or_else(|| MermaidError::UnknownVariable {
                line: line_num,
                var: var_name.to_string(),
            })?;
            result.push_str(val);
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

/// Parse `from -->|port| to`, `from -->|from_port:to_port| to`, ou la seconde
/// orthographe de Mermaid : `from -- port --> to`.
///
/// **Les deux formes sont du Mermaid valide**, et un modèle écrit l'une ou
/// l'autre. Mesuré le 30 août 2026 : à qui on demandait un graphe étiqueté,
/// `gemini-3.5-flash` a produit `source["…"] -- results --> filtre["…"]` — du
/// Mermaid correct que notre parseur refusait. Le défaut était chez nous, pas
/// chez lui : n'accepter qu'une des deux orthographes d'une langue qu'on n'a
/// pas inventée, c'est demander à l'autre de deviner laquelle.
fn parse_edge(line: &str, line_num: usize) -> Result<EdgeDef, MermaidError> {
    let err = |detail: &str| MermaidError::InvalidEdge {
        line: line_num,
        detail: detail.to_string(),
    };

    let arrow_pos = line.find("-->").ok_or_else(|| err("missing -->"))?;
    let mut from_node = line[..arrow_pos].trim();

    // `from -- port --> to` : l'étiquette est entre le tiret et la flèche.
    // On la déplace là où le reste de la fonction l'attend.
    let mut etiquette_avant: Option<String> = None;
    if let Some(tiret) = from_node.rfind("--") {
        let (avant, apres) = from_node.split_at(tiret);
        let etiquette = apres[2..].trim();
        if !etiquette.is_empty() && !avant.trim().is_empty() {
            etiquette_avant = Some(etiquette.to_string());
            from_node = avant.trim();
        }
    }
    if from_node.is_empty() {
        return Err(err("empty source node"));
    }

    let apres_flèche = line[arrow_pos + 3..].trim();
    let recompose;
    let after_arrow = match &etiquette_avant {
        Some(e) => {
            recompose = format!("|{e}| {apres_flèche}");
            recompose.as_str()
        }
        None => apres_flèche,
    };

    // -->|port| to  or  -->|from:to| to
    if after_arrow.starts_with('|') {
        let pipe_close = after_arrow[1..]
            .find('|')
            .ok_or_else(|| err("missing closing |"))?;
        let port_spec = &after_arrow[1..pipe_close + 1];
        let to_node = after_arrow[pipe_close + 2..].trim();
        if to_node.is_empty() {
            return Err(err("empty target node"));
        }

        let (from_port, to_port) = if let Some(colon_pos) = port_spec.find(':') {
            (
                port_spec[..colon_pos].trim().to_string(),
                port_spec[colon_pos + 1..].trim().to_string(),
            )
        } else {
            (port_spec.trim().to_string(), port_spec.trim().to_string())
        };

        Ok(EdgeDef {
            from_node: from_node.to_string(),
            from_port,
            to_node: to_node.to_string(),
            to_port,
        })
    } else {
        // Ni `-->|port|` ni `-- port -->` : il n'y a pas d'étiquette, et un
        // port est obligatoire — une arête sans port ne dit pas quoi relier.
        Err(err(
            "missing port label — write `a -->|port| b` or `a -- port --> b`",
        ))
    }
}

// ─── Export ──────────────────────────────────────────────────────────────────

/// Render a GraphDefinition as a Mermaid flowchart string.
pub fn to_mermaid(def: &GraphDefinition) -> String {
    let mut out = String::from("graph LR\n");

    // Nodes
    for node in &def.nodes {
        out.push_str("    ");
        out.push_str(&node.name);
        out.push_str("[\"");
        out.push_str(&node.node_type);

        let config = node.config.as_object();
        if let Some(obj) = config {
            if !obj.is_empty() {
                out.push('(');
                let params: Vec<String> = obj
                    .iter()
                    .map(|(k, v)| format!("{}={}", k, format_value(v)))
                    .collect();
                out.push_str(&params.join(", "));
                out.push(')');
            }
        }

        out.push_str("\"]\n");
    }

    if !def.nodes.is_empty() && !def.edges.is_empty() {
        out.push('\n');
    }

    // Edges
    for edge in &def.edges {
        out.push_str("    ");
        out.push_str(&edge.from_node);
        out.push_str(" -->|");
        if edge.from_port == edge.to_port {
            out.push_str(&edge.from_port);
        } else {
            out.push_str(&edge.from_port);
            out.push(':');
            out.push_str(&edge.to_port);
        }
        out.push_str("| ");
        out.push_str(&edge.to_node);
        out.push('\n');
    }

    out
}

/// Format a JSON value for Mermaid config params.
fn format_value(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => format!("'{s}'"),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Object(_) | serde_json::Value::Array(_) => v.to_string(),
        other => format!("'{other}'"),
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// **Les deux orthographes de Mermaid, et pourquoi il faut les deux.**
    ///
    /// `a -->|p| b` et `a -- p --> b` sont toutes deux valides, et un modèle
    /// écrit l'une ou l'autre sans qu'on puisse choisir pour lui. Le 30 août
    /// 2026, à qui on demandait un graphe étiqueté, gemini a produit la
    /// seconde — que ce parseur refusait. C'était notre défaut.
    #[test]
    fn les_deux_orthographes_d_une_arete_etiquetee_se_valent() {
        let avec_barres = "graph LR\n    a[\"A()\"] -->|results| b[\"B()\"]\n";
        let avec_tirets = "graph LR\n    a[\"A()\"] -- results --> b[\"B()\"]\n";
        let d1 = parse_mermaid(avec_barres).expect("forme à barres");
        let d2 = parse_mermaid(avec_tirets).expect("forme à tirets");
        let forme = |d: &GraphDefinition| -> Vec<(String, String, String, String)> {
            d.edges
                .iter()
                .map(|e| {
                    (e.from_node.clone(), e.from_port.clone(), e.to_node.clone(), e.to_port.clone())
                })
                .collect()
        };
        assert_eq!(forme(&d1), forme(&d2), "les deux doivent produire la même arête");
        assert_eq!(d1.edges[0].from_port, "results");
        assert_eq!(d1.edges[0].to_port, "results");
    }

    /// **Un nœud déclaré dans la ligne d'arête compte comme déclaré.**
    ///
    /// `a["A()"] -->|p| b["B()"]` est du Mermaid courant, et c'est la forme
    /// qu'un modèle écrit spontanément. Le 30 août 2026, gemini a produit deux
    /// arêtes et **zéro** nœud : un graphe qui parsait et ne se construisait
    /// pas.
    #[test]
    fn les_noeuds_declares_dans_l_arete_sont_trouves() {
        for ligne in [
            "    a[\"A()\"] -->|results| b[\"B()\"]",
            "    a[\"A()\"] -- results --> b[\"B()\"]",
        ] {
            let d = parse_mermaid(&format!("graph LR\n{ligne}\n")).expect(ligne);
            let mut noms: Vec<&str> = d.nodes.iter().map(|n| n.name.as_str()).collect();
            noms.sort_unstable();
            assert_eq!(noms, vec!["a", "b"], "pour `{ligne}`");
            assert_eq!(d.edges.len(), 1);
        }
    }

    /// Et un nœud déjà déclaré sur sa propre ligne n'est pas dupliqué.
    #[test]
    fn un_noeud_deja_declare_n_est_pas_ajoute_deux_fois() {
        let d = parse_mermaid(
            "graph LR\n    a[\"A()\"]\n    b[\"B()\"]\n    a -->|results| b\n",
        )
        .expect("déclarations séparées");
        assert_eq!(d.nodes.len(), 2, "pas de doublon : {:?}", d.nodes.iter().map(|n| &n.name).collect::<Vec<_>>());
    }

    /// Et la forme à tirets accepte aussi `de:vers`, comme l'autre.
    #[test]
    fn la_forme_a_tirets_accepte_deux_ports() {
        let d = parse_mermaid("graph LR\n    a[\"A()\"] -- results:entree --> b[\"B()\"]\n")
            .expect("deux ports");
        assert_eq!(d.edges[0].from_port, "results");
        assert_eq!(d.edges[0].to_port, "entree");
    }

    /// **Une arête sans étiquette reste refusée**, et le message dit les deux
    /// façons de la corriger.
    #[test]
    fn une_arete_sans_port_dit_les_deux_facons_de_l_ecrire() {
        let e = parse_mermaid("graph LR\n    a[\"A()\"] --> b[\"B()\"]\n").expect_err("sans port");
        let m = e.to_string();
        assert!(m.contains("-->|port|"), "{m}");
        assert!(m.contains("-- port -->"), "{m}");
    }

    #[test]
    fn parse_simple_graph() {
        let input = r#"
graph LR
    a["ComposeNode"]
    b["RenderResultsNode"]

    a -->|results| b
"#;
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes.len(), 2);
        assert_eq!(def.edges.len(), 1);
        assert_eq!(def.nodes[0].name, "a");
        assert_eq!(def.nodes[0].node_type, "ComposeNode");
        assert_eq!(def.nodes[1].name, "b");
        assert_eq!(def.edges[0].from_node, "a");
        assert_eq!(def.edges[0].from_port, "results");
        assert_eq!(def.edges[0].to_port, "results");
        assert_eq!(def.edges[0].to_node, "b");
    }

    #[test]
    fn parse_node_with_config() {
        let input = r#"
graph LR
    f["FetchRelatedNode(relation='HAS_FILE', direction='Outgoing', limit=10)"]
"#;
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes.len(), 1);
        let cfg = &def.nodes[0].config;
        assert_eq!(cfg["relation"], "HAS_FILE");
        assert_eq!(cfg["direction"], "Outgoing");
        assert_eq!(cfg["limit"], 10);
    }

    #[test]
    fn parse_node_no_config() {
        let input = "graph LR\n    x[\"ComposeNode\"]";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes[0].config, serde_json::json!({}));
    }

    #[test]
    fn parse_edge_explicit_ports() {
        let input = "graph LR\n    a -->|results:children| b";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.edges[0].from_port, "results");
        assert_eq!(def.edges[0].to_port, "children");
    }

    #[test]
    fn parse_edge_shorthand_port() {
        let input = "graph LR\n    a -->|query| b";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.edges[0].from_port, "query");
        assert_eq!(def.edges[0].to_port, "query");
    }

    #[test]
    fn parse_with_comments_and_blanks() {
        let input = r#"
graph LR
    %% This is a comment
    a["ComposeNode"]

    %% Another comment
    b["RenderResultsNode"]
"#;
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes.len(), 2);
    }

    #[test]
    fn parse_inline_comment() {
        let input = "graph LR\n    a[\"ComposeNode\"] %% inline comment";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes.len(), 1);
    }

    #[test]
    fn parse_template_variables() {
        let mut vars = HashMap::new();
        vars.insert("kb".to_string(), "TreeKB".to_string());
        vars.insert("q".to_string(), "hello world".to_string());

        let input = r#"
graph LR
    qs["KBQuerySourceNode(kb_name='$kb', query='$q')"]
"#;
        let def = parse_mermaid_template(input, &vars).unwrap();
        assert_eq!(def.nodes[0].config["kb_name"], "TreeKB");
        assert_eq!(def.nodes[0].config["query"], "hello world");
    }

    /// Un `$var` nu est typé par inférence ; un `'$var'` quoté reste une chaîne.
    /// Régression du 25 août 2026 : `limit=$limit` rendait `"10"`, jamais `10`.
    #[test]
    fn parse_template_bare_var_is_typed_quoted_var_is_string() {
        let mut vars = HashMap::new();
        vars.insert("limit".to_string(), "10".to_string());
        vars.insert("ratio".to_string(), "0.5".to_string());
        vars.insert("flag".to_string(), "true".to_string());
        vars.insert("q".to_string(), "42".to_string());

        let input = r#"
graph LR
    n["FetchRelatedNode(limit=$limit, ratio=$ratio, flag=$flag, query='$q', label=$q)"]
"#;
        let cfg = &parse_mermaid_template(input, &vars).unwrap().nodes[0].config;
        assert_eq!(cfg["limit"], 10);
        assert_eq!(cfg["limit"].as_u64(), Some(10));
        assert_eq!(cfg["ratio"], 0.5);
        assert_eq!(cfg["flag"], true);
        assert_eq!(cfg["query"], "42", "quoted stays a string");
        assert_eq!(cfg["label"], 42, "bare is inferred");
    }

    #[test]
    fn parse_template_unknown_var_errors() {
        let input = "graph LR\n    qs[\"KBQuerySourceNode(kb_name='$missing')\"]";
        let err = parse_mermaid_template(input, &HashMap::new()).unwrap_err();
        assert!(matches!(err, MermaidError::UnknownVariable { var, .. } if var == "missing"));
    }

    #[test]
    fn parse_missing_header_errors() {
        let err = parse_mermaid("a[\"Foo\"]").unwrap_err();
        assert!(matches!(err, MermaidError::MissingHeader));
    }

    #[test]
    fn parse_empty_errors() {
        let err = parse_mermaid("").unwrap_err();
        assert!(matches!(err, MermaidError::MissingHeader));
    }

    #[test]
    fn parse_edge_without_port_errors() {
        let input = "graph LR\n    a --> b";
        let err = parse_mermaid(input).unwrap_err();
        assert!(matches!(err, MermaidError::InvalidEdge { .. }));
    }

    #[test]
    fn parse_bool_and_float_config() {
        let input = "graph LR\n    n[\"EmbedNode(gpu_batch_size=64, enabled=true)\"]";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes[0].config["gpu_batch_size"], 64);
        assert_eq!(def.nodes[0].config["enabled"], true);
    }

    #[test]
    fn to_mermaid_roundtrip() {
        let input = r#"graph LR
    query_source["KBQuerySourceNode(kb_name='TreeKB', query='test')"]
    primary_search["SearchTool(query='test', target='TreeKB')"]
    fetch_0["FetchRelatedNode(direction='Outgoing', limit=10, relation='HAS_FILE')"]
    compose["ComposeNode"]

    query_source -->|query| primary_search
    primary_search -->|results| fetch_0
    primary_search -->|results| compose
    fetch_0 -->|children| compose
"#;
        let def = parse_mermaid(input).unwrap();
        let exported = to_mermaid(&def);
        let def2 = parse_mermaid(&exported).unwrap();

        assert_eq!(def.nodes.len(), def2.nodes.len());
        assert_eq!(def.edges.len(), def2.edges.len());
        for (a, b) in def.nodes.iter().zip(def2.nodes.iter()) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.node_type, b.node_type);
            assert_eq!(a.config, b.config);
        }
        for (a, b) in def.edges.iter().zip(def2.edges.iter()) {
            assert_eq!(a.from_node, b.from_node);
            assert_eq!(a.from_port, b.from_port);
            assert_eq!(a.to_node, b.to_node);
            assert_eq!(a.to_port, b.to_port);
        }
    }

    #[test]
    fn to_mermaid_explicit_ports() {
        let def = GraphDefinition {
            nodes: vec![],
            edges: vec![EdgeDef {
                from_node: "a".into(),
                from_port: "results".into(),
                to_node: "b".into(),
                to_port: "children".into(),
            }],
        };
        let mmd = to_mermaid(&def);
        assert!(mmd.contains("-->|results:children|"));
    }

    #[test]
    fn from_definition_with_registry() {
        use crate::dataflow::graph::DataflowGraph;
        use crate::dataflow::node_factories::register_builtins;
        use crate::dataflow::node_registry::NodeRegistry;

        let input = r#"
graph LR
    inserts["InsertRecordNode"]
    links["LinkRecordNode"]

    inserts -->|done:trigger| links
"#;
        let def = parse_mermaid(input).unwrap();

        let mut registry = NodeRegistry::new();
        register_builtins(&mut registry);

        let graph = DataflowGraph::from_definition(&def, &registry).unwrap();
        assert_eq!(graph.node_names().len(), 2);

        let order = graph.topological_sort().unwrap();
        assert_eq!(order, vec!["inserts", "links"]);
    }

    #[test]
    fn parse_graph_td_header() {
        let input = "graph TD\n    a[\"ComposeNode\"]";
        let def = parse_mermaid(input).unwrap();
        assert_eq!(def.nodes.len(), 1);
    }

    // ── Built-in template tests ──────────────────────────────────────

    use crate::dataflow::node::Node;

    fn builtin_registry() -> crate::dataflow::node_registry::NodeRegistry {
        let mut registry = crate::dataflow::node_registry::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        registry
    }

    #[test]
    fn template_search_expansion_parses_and_builds() {
        let mmd = include_str!("../../templates/search_expansion.mmd");
        let mut vars = HashMap::new();
        vars.insert("kb_name".into(), "TestKB".into());
        vars.insert("query".into(), "hello".into());
        vars.insert("relation".into(), "HAS_FILE".into());
        vars.insert("direction".into(), "Outgoing".into());
        vars.insert("limit".into(), "10".into());

        let def = parse_mermaid_template(mmd, &vars).unwrap();
        assert_eq!(def.nodes.len(), 4);
        assert_eq!(def.edges.len(), 4);
        let fetch = def.nodes.iter().find(|n| n.name == "fetch_related_0").unwrap();
        assert_eq!(fetch.config["limit"].as_u64(), Some(10), "limit must reach the node typed");

        // Les fournis **plus** `SearchTool` : `primary_search` est le
        // sous-graphe search_base promu nœud (pas C du doc 02).
        let (registry, _outils) = crate::dataflow::graph_tool::builtin_graph_tools().unwrap();
        let graph = crate::dataflow::graph::DataflowGraph::from_definition(&def, &registry).unwrap();
        graph.validate().unwrap();

        let order = graph.topological_sort().unwrap();
        assert_eq!(order[0], "query_source");
        assert_eq!(order[1], "primary_search");
    }

    /// Le gabarit pondéré : trois branches en fan-in sur `fuse.signals`,
    /// poids nommés substitués dans une chaîne, rerank sur la tête.
    #[test]
    fn template_weighted_search_parses_and_builds() {
        let mmd = include_str!("../../templates/weighted_search.mmd");
        let mut vars = HashMap::new();
        for (k, v) in [
            ("target", "Product"), ("query", "hello"), ("limit", "10"),
            ("title_field", "name"), ("content_field", "description"),
            ("title_weight", "2.0"), ("content_weight", "1.0"), ("vector_weight", "0.7"),
            ("rrf_k", "60"), ("candidates", "20"),
        ] {
            vars.insert(k.into(), v.into());
        }
        let def = parse_mermaid_template(mmd, &vars).unwrap();
        assert_eq!(def.nodes.len(), 7);
        let fuse = def.nodes.iter().find(|n| n.name == "fuse").unwrap();
        assert_eq!(fuse.config["weights"], "title:2.0,content:1.0,vector:0.7");
        assert_eq!(fuse.config["rrf_k"].as_f64(), Some(60.0));
        assert_eq!(def.edges.iter().filter(|e| e.to_node == "fuse" && e.to_port == "signals").count(), 3);

        let registry = builtin_registry();
        let graph = crate::dataflow::graph::DataflowGraph::from_definition(&def, &registry).unwrap();
        graph.validate().unwrap();
        let order = graph.topological_sort().unwrap();
        let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
        assert!(pos("fuse") < pos("rerank") && pos("rerank") < pos("resolve"));
    }

    /// Un sous-graphe d'ingestion monté en `GraphNode` : les ports libres
    /// remontent préfixés du nom du nœud, entrée requise comprise.
    #[test]
    fn ingestion_subgraph_as_graph_node() {
        let mmd = "graph LR\n\
            inserts[\"InsertRecordNode\"]\n\
            embeds[\"EmbedNode(gpu_batch_size=$gpu_batch_size)\"]\n\
            inserts -->|inserted:entities| embeds\n\
            flush_fts[\"FlushNode(table='$flush_table')\"]\n\
            embeds -->|done:trigger| flush_fts";
        let mut vars = HashMap::new();
        vars.insert("gpu_batch_size".into(), "32".into());
        vars.insert("flush_table".into(), "Test_Chunk".into());

        let def = parse_mermaid_template(mmd, &vars).unwrap();
        assert_eq!(def.nodes.len(), 3);
        let embeds = def.nodes.iter().find(|n| n.name == "embeds").unwrap();
        assert_eq!(embeds.config["gpu_batch_size"].as_u64(), Some(32));

        let registry = std::sync::Arc::new(builtin_registry());
        let gn = crate::dataflow::graph_node::GraphNode::from_definition(
            "ingest_sub", def, registry,
        ).unwrap();

        // L'entrée libre requise : les entités à insérer.
        let ports_input_names = gn.inputs();
        let input_names: Vec<&str> = ports_input_names.iter().map(|p| &*p.name).collect();
        assert!(input_names.contains(&"inserts.entities"), "inputs: {:?}", input_names);

        // Les sorties libres : les entités plongées et la fin du flush.
        // `embeds.done` est consommé par `flush_fts.trigger`, donc pas libre.
        let ports_output_names = gn.outputs();
        let output_names: Vec<&str> = ports_output_names.iter().map(|p| &*p.name).collect();
        assert!(output_names.contains(&"embeds.embedded"), "outputs: {:?}", output_names);
        assert!(!output_names.contains(&"embeds.done"), "outputs: {:?}", output_names);
        assert!(output_names.contains(&"flush_fts.done"), "outputs: {:?}", output_names);
    }
}
