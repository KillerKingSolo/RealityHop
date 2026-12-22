//! Several routers: what belongs to each one is kept and comes back, and the router that is here is found by its MAC
//! address and its key. No test reaches a router.

use engine::paths::Paths;
use engine::routers::{self, KeyInfo};
use engine::settings::{self, Settings};
use serde_json::{Value, json};

// A set-up data folder with one router
fn data(name: &str) -> Paths {
    let d = std::env::temp_dir().join(format!("rh-routers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let p = Paths::new(&d);
    std::fs::create_dir_all(&p.router_dir).unwrap();
    std::fs::create_dir_all(&p.pc_dir).unwrap();
    std::fs::write(&p.router_cfg, engine::setup_steps::ROUTER_TEMPLATE).unwrap();
    std::fs::write(&p.pc_cfg, engine::setup_steps::PC_TEMPLATE).unwrap();
    set(&p, json!({"router": 1, "router_host": "192.0.2.1", "devices": "192.0.2.20", "router_singbox": "testing"}));
    pc(&p, json!({"router_mac": "aa:aa:aa:aa:aa:aa", "router_md5": "m1", "router_core": {"ver": "1.14.4"}}));
    std::fs::write(&p.router_key, "first key").unwrap();
    p
}

fn set(p: &Paths, v: Value) {
    Settings::save(p, v.as_object().unwrap()).unwrap();
}

fn pc(p: &Paths, v: Value) {
    settings::set_this_pc(p, v.as_object().unwrap().clone()).unwrap();
}

fn secret(p: &Paths) -> String {
    engine::router::secret(&engine::data_files::read_json(&p.router_cfg).unwrap())
}

// Put an entry in use without a router to ask: what a cut-off switch leaves, finished by the next look
fn back_to(p: &Paths, id: &str) {
    let f = p.data.join("routers.json");
    let mut all = engine::data_files::jload(&f);
    all.insert("switching".into(), json!(id));
    all.insert("adding".into(), json!(true)); // no look for other routers afterwards
    std::fs::write(&f, Value::Object(all).to_string()).unwrap();
    assert_eq!(routers::follow(p), None);
}

#[test]
fn one_router_works_as_before() {
    let p = data("one");
    assert_eq!((routers::key_file(&p), routers::known_hosts(&p)), (p.router_key.clone(), p.known_hosts.clone()));
    assert!(routers::list(&p).is_empty() && routers::name(&p).is_none() && routers::follow(&p).is_none());
    assert!(!p.data.join("routers.json").exists());
}

#[test]
fn a_second_router_gets_its_own_key_and_state_and_the_first_comes_back() {
    let p = data("two");
    let first = secret(&p);
    routers::add(&p).unwrap();
    let s = Settings::read(&p).unwrap();
    assert_eq!((s.router_host.as_str(), s.devices.as_str(), s.router_singbox.as_str()), ("192.168.8.1", "", ""));
    assert!(settings::this_pc(&p)["router_mac"].is_null() && settings::this_pc(&p)["router_md5"].is_null());
    assert_ne!(routers::key_file(&p), p.router_key);
    assert_ne!(routers::known_hosts(&p), p.known_hosts);
    assert_ne!(secret(&p), first, "each router has an API secret of its own");
    assert_eq!(std::fs::read_to_string(&p.router_key).unwrap(), "first key");

    // the second one is set up, then the first is back
    set(&p, json!({"router_host": "192.0.2.9", "devices": "all"}));
    pc(&p, json!({"router_mac": "bb:bb:bb:bb:bb:bb", "router_md5": "m2"}));
    let second = secret(&p);
    // as switch() keeps it
    let f = p.data.join("routers.json");
    let mut all = engine::data_files::jload(&f);
    all["routers"][1]["set"] = json!({"router_host": "192.0.2.9", "devices": "all"});
    all["routers"][1]["pc"] = json!({"router_mac": "bb:bb:bb:bb:bb:bb", "router_md5": "m2"});
    std::fs::write(&f, Value::Object(all).to_string()).unwrap();
    std::fs::copy(&p.router_cfg, p.router_dir.join("router-config-2.json")).unwrap();
    back_to(&p, "1");
    let s = Settings::read(&p).unwrap();
    assert_eq!((s.router_host.as_str(), s.devices.as_str()), ("192.0.2.1", "192.0.2.20"));
    assert_eq!(s.router_singbox, "testing");
    let t = settings::this_pc(&p);
    assert_eq!((&t["router_mac"], &t["router_md5"]), (&json!("aa:aa:aa:aa:aa:aa"), &json!("m1")));
    assert_eq!(t["router_core"]["ver"], "1.14.4");
    assert_eq!(secret(&p), first);
    assert_eq!(routers::key_file(&p), p.router_key);
    back_to(&p, "2");
    assert_eq!(secret(&p), second);
    assert_eq!(Settings::read(&p).unwrap().router_host, "192.0.2.9");
}

#[test]
fn a_kept_config_is_in_reach_of_the_problem_report() {
    let p = data("report");
    routers::add(&p).unwrap();
    assert!(routers::kept_cfgs(&p).iter().any(|f| f.exists()));
}

#[test]
fn names_are_clean_and_unique() {
    let p = data("names");
    routers::add(&p).unwrap();
    routers::rename(&p, "1", "  Home\n").unwrap();
    routers::connected(&p, "GL-AXT1800").unwrap();
    let names = |p: &Paths| routers::list(p).into_iter().map(|r| r.name).collect::<Vec<_>>();
    assert_eq!(names(&p), ["Home", "GL-AXT1800"]);
    routers::rename(&p, "2", "Home").unwrap();
    assert_eq!(names(&p), ["Home", "Home 2"]);
    routers::connected(&p, "GL-MT3000").unwrap(); // a name the person gave stays
    assert_eq!(routers::name(&p).as_deref(), Some("Home 2"));
    assert!(routers::rename(&p, "2", " ").is_err() && routers::rename(&p, "7", "x").is_err());
}

#[test]
fn the_same_router_is_not_added_twice() {
    let p = data("twice");
    routers::add(&p).unwrap();
    pc(&p, json!({"router_mac": "aa:aa:aa:aa:aa:aa"}));
    assert!(routers::connected(&p, "GL-AXT1800").unwrap_err().contains("in the list already"));
}

#[test]
fn a_removed_router_leaves_no_key() {
    let p = data("remove");
    routers::add(&p).unwrap();
    assert!(routers::remove(&p, "2").unwrap_err().contains("in use"));
    routers::remove(&p, "1").unwrap();
    assert!(!p.router_key.exists() && !p.router_dir.join("router-config-1.json").exists());
    assert_eq!(routers::list(&p).len(), 1);
}

#[test]
fn an_id_never_becomes_a_path() {
    let p = data("ids");
    let bad = json!({"in_use": "../x", "routers": [{"id": "../x", "name": "a"}, {"id": "1", "name": "b"}]});
    std::fs::write(p.data.join("routers.json"), bad.to_string()).unwrap();
    assert_eq!(routers::key_file(&p), p.router_key);
    assert_eq!(routers::list(&p).len(), 1);
}

#[test]
fn the_router_here_is_found_by_its_address_and_key() {
    let r =
        |id: &str, host: &str, mac: &str| json!({"id": id, "set": {"router_host": host}, "pc": {"router_mac": mac}});
    // two routers share an address; a third never told its MAC address
    let all = [r("1", "192.168.8.1", "aa"), r("2", "192.168.8.1", "bb"), r("3", "192.168.9.1", "")];
    let find = |mac: &dyn Fn(&str) -> Option<String>, key: &[&str]| {
        let mut asked = vec![];
        let e = routers::here(&all, mac, |e| {
            asked.push(e["id"].as_str().unwrap().to_string());
            key.contains(&e["id"].as_str().unwrap())
        });
        (e.map(|e| e["id"].as_str().unwrap().to_string()), asked)
    };
    let at8 = |h: &str| (h == "192.168.8.1").then(|| "bb".to_string());
    assert_eq!(find(&at8, &["1", "2"]), (Some("2".into()), vec!["2".into()]), "no key goes to the wrong router");
    assert_eq!(find(&at8, &["1"]).0, None, "the MAC address alone is not enough");
    let at9 = |h: &str| (h == "192.168.9.1").then(|| "cc".to_string());
    assert_eq!(find(&at9, &["3"]).0, Some("3".into()));
    assert_eq!(find(&|_| None, &["1", "2", "3"]), (None, vec![]));
    let routed = |h: &str| (h == "192.168.8.1").then(String::new); // it answers, but not on this network: no MAC
    assert_eq!(find(&routed, &["2"]), (Some("2".into()), vec!["1".into(), "2".into()]), "which key works decides");
}

#[test]
fn weak_keys_are_told_apart() {
    let k = |s: &str| KeyInfo::parse(s).unwrap();
    assert_eq!(k("256 SHA256:abc realityhop (ED25519)\n"), KeyInfo { kind: "ED25519".into(), bits: 256 });
    assert!(!k("256 SHA256:abc a (b) c (ED25519)").weak());
    assert!(!k("256 SHA256:abc x (ED25519-SK)").weak());
    assert!(!k("521 SHA256:abc x (ECDSA)").weak());
    assert!(!k("4096 SHA256:abc x (RSA)").weak() && !k("3072 SHA256:abc x (RSA)").weak());
    assert!(k("2048 SHA256:abc x (RSA)").weak() && k("1024 SHA256:abc x (DSA)").weak());
    assert_eq!(KeyInfo::parse("not a key file"), None);
}

// The keys ssh-keygen really makes: Reality Hop's own is Ed25519, and an RSA 2048 file is refused
#[test]
fn the_key_made_here_is_strong() {
    let p = data("made");
    std::fs::remove_file(&p.router_key).unwrap();
    if !engine::process::system_tool("ssh-keygen").exists() {
        assert!(std::env::var_os("CI").is_none());
        return;
    }
    assert!(engine::router_actions::make_key(&p).unwrap().starts_with("ssh-ed25519 "));
    let info = routers::key_info(&p.router_key).unwrap();
    assert_eq!((info.kind.as_str(), info.weak()), ("ED25519", false));
    let rsa = p.data.join("rsa");
    let tool = engine::process::system_tool("ssh-keygen");
    let o = std::process::Command::new(tool).args(["-q", "-t", "rsa", "-b", "2048", "-N", "", "-f"]).arg(&rsa).output();
    assert!(o.unwrap().status.success());
    assert!(routers::key_info(&rsa).unwrap().weak());
    assert_eq!(routers::key_info(&p.settings), None);
}

// Every English text of the router list is in every language
#[test]
fn the_new_texts_are_translated() {
    let keys: Vec<String> = ["YOUR ROUTERS", "Add a router", "In use", "Use", "no key yet"].map(String::from).to_vec();
    for l in ["es", "zh", "ru", "uk", "fa", "ar", "tr", "vi"] {
        let f = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../resources/lang/{l}.json"));
        let d = engine::data_files::jload(&f);
        assert!(keys.iter().all(|k| d.contains_key(k)), "{l}");
    }
}
