//! The person's own servers: VLESS + REALITY nodes they run themselves. They are always in use, first in the set, and
//! the watcher never replaces them; it only says when one fails. They go to the PC tunnel and the router like any
//! node. own-nodes.json holds each node's user id and key: it stays on this PC, like the configs.

use crate::node::Node;
use crate::node_feed::FPS;
use crate::node_manager::SLOTS;
use crate::paths::Paths;
use crate::python_compat;
use crate::validate;
use serde_json::Value;
use std::collections::HashSet;

/// At most this many own servers: they share the SLOTS with the public nodes, and one public slot stays as a backup.
pub const MAX: usize = SLOTS - 1;

// One field checked, with a sentence that says what is wrong
fn check(n: &Node) -> Result<(), String> {
    if !validate::public_ip(&n.server) {
        return Err(format!(
            "{}: the address must be a public IPv4 address (no host names or LAN addresses)",
            n.server
        ));
    }
    if !validate::uuid_ok(&n.uuid) {
        return Err("the user id (UUID) must be 36 characters: hex digits and dashes".into());
    }
    if !validate::pbk_ok(&n.pbk) {
        return Err("the REALITY public key must be 43 characters: letters, digits, _ and -".into());
    }
    if !validate::sid_ok(&n.sid) {
        return Err("the short id must be 0 to 16 hex digits, an even number".into());
    }
    if !validate::host_ok(&n.sni) || !n.sni.contains('.') {
        return Err("the SNI must be a host name such as www.example.com".into());
    }
    if !FPS.contains(&n.fp.as_str()) {
        return Err(format!("the fingerprint must be one of: {}", FPS.join(", ")));
    }
    Ok(())
}

/// One node from its fields; the fingerprint defaults to chrome. Err says which field is wrong.
pub fn from_fields(server: &str, uuid: &str, pbk: &str, sid: &str, sni: &str, fp: &str) -> Result<Node, String> {
    let t = |s: &str| s.trim().to_string();
    let fp = if fp.trim().is_empty() { "chrome".to_string() } else { t(fp) };
    let n = Node { server: t(server), uuid: t(uuid), pbk: t(pbk), sid: t(sid), sni: t(sni), fp };
    check(&n)?;
    Ok(n)
}

/// One vless:// share link as a node. Only what Reality Hop runs: REALITY with the vision flow on port 443.
pub fn parse_link(l: &str) -> Result<Node, String> {
    let l = l.trim();
    if !l.starts_with("vless://") {
        return Err("a link must start with vless://".into());
    }
    let u = python_compat::urlsplit(l).map_err(|_| "the link is not a valid URL".to_string())?;
    let q = python_compat::parse_qs_first(&u.query);
    let get = |k: &str| q.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str()).unwrap_or("");
    if get("security") != "reality" {
        return Err("only REALITY links work (security=reality)".into());
    }
    if get("flow") != "xtls-rprx-vision" {
        return Err("only the vision flow works (flow=xtls-rprx-vision)".into());
    }
    if !matches!(get("type"), "" | "tcp") {
        return Err(format!("only TCP works, not {}", get("type")));
    }
    if !matches!(u.port(), Ok(None | Some(443))) {
        return Err("only port 443 works: the router and PC configs use 443 for every node".into());
    }
    from_fields(
        &u.hostname().unwrap_or_default(),
        u.username().unwrap_or(""),
        get("pbk"),
        get("sid"),
        get("sni"),
        get("fp"),
    )
}

/// The own servers saved on this PC, in the order they were added.
pub fn load(paths: &Paths) -> Vec<Node> {
    let v = crate::data_files::read_json(&paths.own_nodes).unwrap_or(Value::Null);
    let list: Vec<Node> = serde_json::from_value(v).unwrap_or_default();
    list.into_iter().filter(|n| check(n).is_ok()).collect()
}

fn save(paths: &Paths, list: &[Node]) -> Result<(), String> {
    let v = serde_json::to_value(list).map_err(|e| e.to_string())?;
    crate::data_files::jsave(&paths.own_nodes, &v, Some(1)).map_err(|e| e.to_string())
}

/// Add the nodes in text: one vless:// link per line. All or nothing: a bad line adds none and says which line.
/// The nodes that were new; one already saved is skipped.
pub fn add_links(paths: &Paths, text: &str) -> Result<Vec<Node>, String> {
    let mut new = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        new.push(parse_link(l).map_err(|e| format!("line {}: {e}", i + 1))?);
    }
    if new.is_empty() {
        return Err("paste one vless:// link per line".into());
    }
    add(paths, new)
}

/// Add nodes, skipping any already saved (same address). Err when the list would pass MAX.
pub fn add(paths: &Paths, nodes: Vec<Node>) -> Result<Vec<Node>, String> {
    let mut list = load(paths);
    let mut added = Vec::new();
    for n in nodes {
        if !list.iter().chain(&added).any(|o: &Node| o.server == n.server) {
            added.push(n);
        }
    }
    if list.len() + added.len() > MAX {
        return Err(format!("at most {MAX} own servers; one slot stays for a public node as a backup"));
    }
    list.extend(added.iter().cloned());
    save(paths, &list)?;
    Ok(added)
}

/// Remove an own server by address; false when it was not saved.
pub fn remove(paths: &Paths, server: &str) -> Result<bool, String> {
    let mut list = load(paths);
    let before = list.len();
    list.retain(|n| n.server != server);
    if list.len() == before {
        return Ok(false);
    }
    save(paths, &list)?;
    Ok(true)
}

/// The addresses of the own servers.
pub fn servers(paths: &Paths) -> HashSet<String> {
    load(paths).into_iter().map(|n| n.server).collect()
}

/// A node set with the own servers first (their test results kept when the set had them), then the rest without
/// them, cut to SLOTS: the slowest public node makes room.
pub fn with_own(own: &[Node], best: &[Value]) -> Vec<Value> {
    let server = |n: &Value| n.get("server").and_then(Value::as_str).unwrap_or_default().to_string();
    let mut out: Vec<Value> = own
        .iter()
        .map(|o| {
            best.iter()
                .find(|n| server(n) == o.server)
                .cloned()
                .unwrap_or_else(|| serde_json::to_value(o).unwrap_or_default())
        })
        .collect();
    let mine: HashSet<&str> = own.iter().map(|o| o.server.as_str()).collect();
    out.extend(best.iter().filter(|n| !mine.contains(server(n).as_str())).cloned());
    out.truncate(SLOTS.max(own.len()));
    out
}
