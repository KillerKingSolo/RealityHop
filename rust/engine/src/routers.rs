//! More than one router. Settings, this-pc.json and router-config.json always hold the router in use; routers.json
//! keeps what belongs to the others, and a switch swaps the two. Each router has a key of its own. The router here is
//! the one whose address answers with its saved MAC address and pinned host key and lets its key in.
//! With one router there is no routers.json, and everything is as before.

use crate::activity_log::say;
use crate::data_files::{jload, jsave, read_json};
use crate::paths::Paths;
use crate::process::{run, system_tool};
use crate::settings::{self, Settings};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Settings and this-pc.json fields that belong to one router.
const SETTINGS: [&str; 4] = ["router_host", "router_key", "devices", "router_singbox"];
const THIS_PC: [&str; 6] = ["router_mac", "router_md5", "router_local", "router_core", "rc_later", "rc_told"];

/// One router for the Settings list.
#[derive(Debug, Clone, PartialEq)]
pub struct Router {
    pub id: String,
    pub name: String,
    pub host: String,
    pub in_use: bool,
    /// The key's type and size, as "ED25519 256"; None before there is a key.
    pub key: Option<KeyInfo>,
}

/// An SSH key as ssh-keygen describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyInfo {
    pub kind: String,
    pub bits: u32,
}

impl KeyInfo {
    // From `ssh-keygen -l`: "<bits> SHA256:<hash> <comment> (<type>)"
    pub fn parse(line: &str) -> Option<KeyInfo> {
        let line = line.trim();
        let kind = line.strip_suffix(')')?.rsplit_once('(')?.1.to_uppercase();
        Some(KeyInfo { kind, bits: line.split_whitespace().next()?.parse().ok()? })
    }

    // Below 128-bit strength: DSA, and RSA under 3072 bits
    pub fn weak(&self) -> bool {
        match self.kind.trim_end_matches("-CERT") {
            "RSA" => self.bits < 3072,
            k if k.starts_with("ED25519") || k.starts_with("ECDSA") => self.bits < 256,
            _ => true,
        }
    }
}

// The type and size of a key file; None when ssh-keygen cannot read it
pub fn key_info(file: &Path) -> Option<KeyInfo> {
    let tool = system_tool("ssh-keygen");
    let r =
        run(&[tool.as_os_str(), "-l".as_ref(), "-f".as_ref(), file.as_os_str()], None, Duration::from_secs(10), None);
    KeyInfo::parse(r.ok().filter(|r| r.code == Some(0))?.stdout.lines().next()?)
}

fn file(paths: &Paths) -> PathBuf {
    paths.data.join("routers.json")
}

fn save(paths: &Paths, all: &Map<String, Value>) -> Result<(), String> {
    jsave(&file(paths), &Value::Object(all.clone()), Some(1)).map_err(|e| e.to_string())
}

// The saved routers; an id goes into file names, so only a number passes
fn entries(all: &Map<String, Value>) -> Vec<Value> {
    let good = |e: &&Value| {
        e["id"].as_str().is_some_and(|i| !i.is_empty() && i.len() < 6 && i.bytes().all(|b| b.is_ascii_digit()))
    };
    all.get("routers").and_then(Value::as_array).into_iter().flatten().filter(good).cloned().collect()
}

fn find<'a>(list: &'a [Value], id: &str) -> Option<&'a Value> {
    list.iter().find(|e| e["id"] == id)
}

fn text(e: &Value, part: &str, k: &str) -> String {
    e[part][k].as_str().unwrap_or_default().to_string()
}

fn id_of(all: &Map<String, Value>) -> String {
    let id = all.get("in_use").and_then(Value::as_str).unwrap_or_default();
    if find(&entries(all), id).is_some() { id.into() } else { "1".into() }
}

// A file of one router: the first router keeps the names used before there could be several
fn named(first: &Path, id: &str) -> PathBuf {
    if id == "1" {
        return first.to_path_buf();
    }
    let mut n = first.as_os_str().to_owned();
    n.push(format!("-{id}"));
    n.into()
}

fn with_pub(key: &Path) -> PathBuf {
    let mut n = key.as_os_str().to_owned();
    n.push(".pub");
    n.into()
}

/// Reality Hop's key for the router in use.
pub fn key_file(paths: &Paths) -> PathBuf {
    named(&paths.router_key, &id_of(&jload(&file(paths))))
}

/// The pinned host key of the router in use.
pub fn known_hosts(paths: &Paths) -> PathBuf {
    named(&paths.known_hosts, &id_of(&jload(&file(paths))))
}

// Where the config of a router that is not in use waits
fn kept_cfg(paths: &Paths, id: &str) -> PathBuf {
    paths.router_dir.join(format!("router-config-{id}.json"))
}

/// The configs of the routers that are not in use (they hold secrets a problem report must leave out).
pub fn kept_cfgs(paths: &Paths) -> Vec<PathBuf> {
    entries(&jload(&file(paths))).iter().filter_map(|e| e["id"].as_str()).map(|i| kept_cfg(paths, i)).collect()
}

// The settings and state of the router in use, as an entry keeps them
fn live(paths: &Paths) -> (Value, Value) {
    let s = serde_json::to_value(Settings::read(paths).unwrap_or_default()).unwrap_or_default();
    let t = settings::this_pc(paths);
    let mut pc: Map<String, Value> = THIS_PC.iter().filter_map(|k| Some((k.to_string(), t.get(*k)?.clone()))).collect();
    if let Some(p) = crate::clash_api::pin_of(paths, "router") {
        pc.insert("pin".into(), json!(p));
    }
    (SETTINGS.iter().map(|k| (k.to_string(), s[*k].clone())).collect::<Map<_, _>>().into(), pc.into())
}

// Never reached: no MAC address, nothing pushed (the setup was left before the connection worked)
fn never_reached(e: &Value) -> bool {
    text(e, "pc", "router_mac").is_empty() && text(e, "pc", "router_md5").is_empty()
}

/// The routers, in the order they were added; empty with one router.
pub fn list(paths: &Paths) -> Vec<Router> {
    let all = jload(&file(paths));
    let id = id_of(&all);
    let (set, _) = live(paths);
    entries(&all)
        .iter()
        .map(|e| {
            let i = e["id"].as_str().unwrap_or_default();
            let s = if i == id { &set } else { &e["set"] };
            Router {
                id: i.into(),
                name: e["name"].as_str().unwrap_or_default().into(),
                host: s["router_host"].as_str().unwrap_or_default().into(),
                in_use: i == id,
                key: key_info(&key_of(paths, i, s)),
            }
        })
        .collect()
}

// The key a router is reached with: the person's own file, or Reality Hop's
fn key_of(paths: &Paths, id: &str, set: &Value) -> PathBuf {
    match set["router_key"].as_str() {
        Some(k) if !k.is_empty() => k.into(),
        _ => named(&paths.router_key, id),
    }
}

/// The name of the router in use; None with one router.
pub fn name(paths: &Paths) -> Option<String> {
    let all = jload(&file(paths));
    let list = entries(&all);
    if list.len() < 2 {
        return None;
    }
    find(&list, &id_of(&all)).and_then(|e| e["name"].as_str()).map(str::to_string)
}

// A name for the list: one line, at most 40 characters
fn clean(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(40).collect()
}

// name, or "name 2", "name 3"... when another router has it
fn free_name(list: &[Value], id: &str, name: &str) -> String {
    let taken = |n: &str| list.iter().any(|e| e["id"] != id && e["name"] == n);
    if !taken(name) {
        return name.into();
    }
    (2..).map(|i| format!("{name} {i}")).find(|n| !taken(n)).unwrap_or_default()
}

pub fn rename(paths: &Paths, id: &str, name: &str) -> Result<(), String> {
    let name = clean(name);
    if name.is_empty() {
        return Err("the name is empty".into());
    }
    edit(paths, id, |list, e| {
        e["name"] = json!(free_name(list, id, &name));
        e["named"] = json!(true);
    })
}

// Change one entry of routers.json
fn edit(paths: &Paths, id: &str, f: impl Fn(&[Value], &mut Value)) -> Result<(), String> {
    let mut all = jload(&file(paths));
    let mut list = entries(&all);
    let before = list.clone();
    let e = list.iter_mut().find(|e| e["id"] == id).ok_or("no such router")?;
    f(&before, e);
    all.insert("routers".into(), list.into());
    save(paths, &all)
}

// The router in use answered over SSH for the first time in the setup: an Err when it is another router of the list,
// else its model becomes its name unless the person gave one
pub fn connected(paths: &Paths, model: &str) -> Result<(), String> {
    let all = jload(&file(paths));
    let (id, list) = (id_of(&all), entries(&all));
    let mac = settings::this_pc(paths).get("router_mac").and_then(Value::as_str).unwrap_or_default().to_string();
    if !mac.is_empty()
        && let Some(e) = list.iter().find(|e| e["id"] != id.as_str() && text(e, "pc", "router_mac") == mac)
    {
        return Err(format!("this router is in the list already, as {}", e["name"].as_str().unwrap_or("?")));
    }
    if find(&list, &id).is_some_and(|e| e["named"] != true) && !["", "?"].contains(&model) {
        edit(paths, &id, |l, e| e["name"] = json!(free_name(l, &id, &clean(model))))?;
    }
    Ok(())
}

// Set up one more router: what belongs to the present one is kept, and the setup's router steps go on with an empty
// one. Until they end, no switch happens by itself
pub fn add(paths: &Paths) -> Result<(), String> {
    let mut all = jload(&file(paths));
    let mut list = entries(&all);
    let label = crate::translations::tr("Router", &[]);
    if list.is_empty() {
        list.push(json!({"id": "1", "name": format!("{label} 1")}));
        all.insert("in_use".into(), json!("1"));
    }
    let n = list.iter().filter_map(|e| e["id"].as_str()?.parse::<u32>().ok()).max().unwrap_or(1) + 1;
    let id = n.to_string();
    let host = Settings::default().router_host;
    let name = free_name(&list, &id, &format!("{label} {n}"));
    list.push(json!({"id": id, "name": name, "set": {"router_host": host}, "pc": {}}));
    all.insert("routers".into(), list.into());
    all.insert("adding".into(), json!(true));
    save(paths, &all)?;
    switch(paths, &id)
}

// The setup is over, finished or not
pub fn adding_done(paths: &Paths) {
    let mut all = jload(&file(paths));
    if all.remove("adding").is_some() {
        let _ = save(paths, &all);
    }
}

// Put another router in use. The one in use is kept first; "switching" lets the next look finish a switch that was cut
// off. A router the setup never reached is dropped when it is left
fn switch(paths: &Paths, id: &str) -> Result<(), String> {
    let mut all = jload(&file(paths));
    let (from, mut list) = (id_of(&all), entries(&all));
    find(&list, id).ok_or("no such router")?;
    if from != id {
        let (set, pc) = live(paths);
        let e = list.iter_mut().find(|e| e["id"] == from.as_str()).ok_or("no such router")?;
        (e["set"], e["pc"]) = (set, pc);
        if never_reached(e) && from != "1" {
            forget_files(paths, &from);
            list.retain(|e| e["id"] != from.as_str());
        } else if let Ok(c) = read_json(&paths.router_cfg) {
            jsave(&kept_cfg(paths, &from), &c, Some(2)).map_err(|e| e.to_string())?;
        }
        all.insert("routers".into(), list.into());
    }
    all.insert("switching".into(), json!(id));
    save(paths, &all)?;
    finish(paths)
}

// The second half of a switch: the entry named by "switching" goes into settings.json, this-pc.json and
// router-config.json. The nodes in use on this PC go into its config; it shows as an older config until a push
fn finish(paths: &Paths) -> Result<(), String> {
    let mut all = jload(&file(paths));
    let Some(id) = all.get("switching").and_then(Value::as_str).map(str::to_string) else { return Ok(()) };
    let list = entries(&all);
    let e = find(&list, &id).ok_or("no such router")?;
    let nodes = if settings::router_only(paths) {
        vec![]
    } else {
        crate::node_manager::nodes_in(&paths.pc_cfg).unwrap_or_default()
    };
    let kept = kept_cfg(paths, &id);
    let cfg = if kept.exists() {
        read_json(&kept).map_err(|e| e.to_string())?
    } else {
        // a new router: the same config with an API secret of its own
        let mut c = read_json(&paths.router_cfg).map_err(|e| e.to_string())?;
        c["experimental"]["clash_api"]["secret"] = json!(crate::setup_steps::token_hex(16).map_err(|e| e.to_string())?);
        c
    };
    jsave(&paths.router_cfg, &cfg, Some(2)).map_err(|e| e.to_string())?;
    let set: Map<String, Value> =
        SETTINGS.iter().map(|k| (k.to_string(), json!(e["set"][*k].as_str().unwrap_or_default()))).collect();
    Settings::save(paths, &set).map_err(|e| e.to_string())?;
    let pc = THIS_PC.iter().map(|k| (k.to_string(), e["pc"][*k].clone())).collect();
    settings::set_this_pc(paths, pc).map_err(|e| e.to_string())?;
    crate::clash_api::set_pin(paths, "router", e["pc"]["pin"].as_str());
    all.insert("in_use".into(), json!(id));
    all.remove("switching");
    save(paths, &all)?;
    crate::router_ssh::look_again();
    if !nodes.is_empty() {
        crate::node_manager::write_configs(paths, &nodes)?;
    }
    crate::setup_steps::dns_apply(paths);
    let _ = std::fs::remove_file(kept);
    say(&format!("router {id} is the router in use now"));
    Ok(())
}

// Its key opens the router at its address, which has the pinned host key. Nothing goes to any other router
fn opens(paths: &Paths, e: &Value) -> bool {
    let id = e["id"].as_str().unwrap_or_default();
    let host = text(e, "set", "router_host");
    let key = key_of(paths, id, &e["set"]);
    if !crate::validate::host_ok(&host) || !key.exists() {
        return false;
    }
    let mut argv = crate::router_ssh::ssh_args(&key, &named(&paths.known_hosts, id), &host, "yes");
    argv.push("echo up".into());
    run(&argv, None, Duration::from_secs(20), None).is_ok_and(|r| r.stdout.trim() == "up")
}

// The router among candidates that is here: its address answers, not with another router's MAC address, and its key
// opens it
pub fn here(
    candidates: &[Value],
    mut mac: impl FnMut(&str) -> Option<String>,
    mut opens: impl FnMut(&Value) -> bool,
) -> Option<&Value> {
    let mut seen: HashMap<String, Option<String>> = HashMap::new();
    candidates.iter().find(|e| {
        let (host, saved) = (text(e, "set", "router_host"), text(e, "pc", "router_mac"));
        let Some(now) = seen.entry(host.clone()).or_insert_with(|| mac(&host)) else { return false };
        (now.is_empty() || saved.is_empty() || *now == saved) && opens(e)
    })
}

// With several routers: when the one in use is not here and another is, use that one. Its name after a switch. Only
// with the work turn held, before an action reads the router's settings
pub fn follow(paths: &Paths) -> Option<String> {
    let all = jload(&file(paths));
    if all.contains_key("switching")
        && let Err(e) = finish(paths)
    {
        say(&format!("the switch to another router did not finish: {e}"));
        return None;
    }
    let (id, list) = (id_of(&all), entries(&all));
    if list.len() < 2 || settings::pc_only(paths) || all.contains_key("adding") || crate::router_ssh::surely_here(paths)
    {
        return None;
    }
    let (set, pc) = live(paths);
    if crate::router_ssh::router_here(paths).is_ok() && opens(paths, &json!({"id": id, "set": set, "pc": pc})) {
        return None;
    }
    let others: Vec<Value> = list.into_iter().filter(|e| e["id"] != id.as_str()).collect();
    let mac = |h: &str| crate::router_ssh::router_mac(h).ok().flatten();
    let e = here(&others, mac, |e| opens(paths, e))?;
    match switch(paths, e["id"].as_str()?) {
        Ok(()) => Some(e["name"].as_str().unwrap_or_default().to_string()),
        Err(e) => {
            say(&format!("could not switch to the router that is here: {e}"));
            None
        }
    }
}

// The person picked a router in Settings: only one that answers, or the next check would switch back
pub fn choose(paths: &Paths, id: &str) -> Result<(), String> {
    let all = jload(&file(paths));
    let list = entries(&all);
    let e = find(&list, id).ok_or("no such router")?;
    if id_of(&all) == id {
        return Ok(());
    }
    let mac = |h: &str| crate::router_ssh::router_mac(h).ok().flatten();
    here(std::slice::from_ref(e), mac, |e| opens(paths, e))
        .ok_or("this router does not answer on this network with its own key")?;
    adding_done(paths);
    switch(paths, id)
}

// Take a router off the list, and this PC's key off that router when it is here. Its tunnel keeps running
pub fn remove(paths: &Paths, id: &str) -> Result<(), String> {
    let mut all = jload(&file(paths));
    let mut list = entries(&all);
    let e = find(&list, id).ok_or("no such router")?.clone();
    if id_of(&all) == id {
        return Err("this router is in use; use another one first".into());
    }
    key_off(paths, &e);
    forget_files(paths, id);
    list.retain(|e| e["id"] != id);
    all.insert("routers".into(), list.into());
    save(paths, &all)
}

fn key_off(paths: &Paths, e: &Value) {
    let id = e["id"].as_str().unwrap_or_default();
    let key = named(&paths.router_key, id);
    let own = !text(e, "set", "router_key").is_empty(); // the person's own key stays on the router
    let Ok(public) = std::fs::read_to_string(with_pub(&key)) else { return };
    if own || public.split_whitespace().nth(1).is_none() || !opens(paths, e) {
        return;
    }
    let host = text(e, "set", "router_host");
    let mut argv = crate::router_ssh::ssh_args(&key, &named(&paths.known_hosts, id), &host, "yes");
    argv.push(crate::windows_tasks::remove_key_cmd(&public).into());
    let _ = run(&argv, None, Duration::from_secs(20), None);
}

fn forget_files(paths: &Paths, id: &str) {
    let key = named(&paths.router_key, id);
    for f in [with_pub(&key), key, named(&paths.known_hosts, id), kept_cfg(paths, id)] {
        let _ = std::fs::remove_file(f);
    }
}
