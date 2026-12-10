//! The watcher's own state: PIA drops and wake-ups, the tray tooltip and tray.json, and a stopped watcher. Nothing
//! here talks to a running tunnel.

use engine::paths::Paths;
use engine::router::{Error, Ssh};
use engine::watcher::{Watch, WatchState, tray_adopt, tray_load, tray_tip, watch_cycle};
use std::path::PathBuf;
use std::time::{Duration, Instant};

// An empty data folder of this test's own
fn data(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rh-watcher-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn a_pia_drop_counts_once_and_wakes_the_loop() {
    let d = data("pia");
    let paths = Paths::new(&d);
    let w = Watch::new();
    w.on_pia(&paths, "Connected");
    assert_eq!(w.pia_drops(), 0);
    w.on_pia(&paths, "Reconnecting");
    w.on_pia(&paths, "Connected");
    w.on_pia(&paths, "Connecting");
    assert_eq!(w.pia_drops(), 1, "a second blip within 30 s is the same drop");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
    let calm = engine::watcher::pia_calm_for(now);
    assert!(calm < engine::watcher::CALM, "just dropped: not calm ({calm} s)");
    let h = engine::history::load(&paths.history);
    let kinds: Vec<&str> = h["events"].as_array().unwrap().iter().map(|e| e[1].as_str().unwrap()).collect();
    assert_eq!(kinds, ["drop", "back"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_tray_request_wakes_the_loop_and_quit_ends_it() {
    let w = Watch::new();
    let w2 = std::sync::Arc::clone(&w);
    let h = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        w2.ask("check");
        std::thread::sleep(Duration::from_millis(200));
        w2.stop();
    });
    let t = Instant::now();
    assert!(w.sleep(30.0), "woken by the request, not stopped");
    assert!(t.elapsed() < Duration::from_secs(5));
    assert!(!w.sleep(30.0), "Quit ends the loop");
    assert!(t.elapsed() < Duration::from_secs(5));
    h.join().unwrap();
    let t = Instant::now();
    assert!(!w.sleep(30.0), "a stopped watch stays stopped");
    assert!(t.elapsed() < Duration::from_secs(1));
}

#[test]
fn a_node_that_carried_three_drops_in_an_hour_is_the_breaker() {
    let w = Watch::new();
    let t = 1_000_000.0;
    w.blame("a", t);
    w.blame("b", t + 100.0);
    w.blame("a", t + 400.0);
    assert_eq!(w.breaker(t + 500.0), None, "two drops");
    w.blame("a", t + 800.0);
    assert_eq!(w.breaker(t + 900.0).as_deref(), Some("a"));
    assert_eq!(w.breaker(t + 3700.0), None, "the first drop is over an hour old");
    w.blame("a", t + 3800.0);
    assert_eq!(w.breaker(t + 3900.0).as_deref(), Some("a"));
    w.forgive("a");
    assert_eq!(w.breaker(t + 3900.0), None, "forgiven once replaced");
}

#[test]
fn drops_spread_over_several_nodes_blame_none() {
    // a drop storm: every node carries some of the drops, so the cause is PIA or the network
    let w = Watch::new();
    let t = 1_000_000.0;
    for (i, n) in ["a", "b", "c", "a", "b", "c", "a", "b", "a"].iter().enumerate() {
        w.blame(n, t + 60.0 * i as f64);
    }
    assert_eq!(w.breaker(t + 600.0), None, "a has 4 of 9 drops: not most of them");
    w.blame("a", t + 700.0);
    w.blame("a", t + 760.0);
    assert_eq!(w.breaker(t + 800.0).as_deref(), Some("a"), "6 of 11");
}

#[test]
fn the_speed_check_waits_for_a_quiet_line_but_not_past_a_day() {
    use engine::watcher::{IDLE_KBPS, speed_check_go};
    let hour = 3600.0;
    assert!(speed_check_go(Some(0.5), 0.0), "a quiet line");
    assert!(speed_check_go(None, 0.0), "the traffic is unknown: as before");
    assert!(!speed_check_go(Some(IDLE_KBPS), 0.0), "a game or a call");
    assert!(!speed_check_go(Some(900.0), 23.0 * hour), "a download, waited 23 hours");
    assert!(speed_check_go(Some(900.0), 25.0 * hour), "waited over a day: it runs");
}

#[test]
fn start_after_stop_lets_the_loop_run_again() {
    let w = Watch::new();
    w.stop();
    assert!(!w.sleep(5.0), "stopped");
    w.resume();
    let t = Instant::now();
    assert!(w.sleep(0.3), "Start lets it run again");
    assert!(t.elapsed() >= Duration::from_millis(250), "it slept, not a leftover wake-up");
}

#[test]
fn the_tooltip_says_what_the_tray_shows() {
    let st =
        WatchState { last: Some(("warn".into(), "5 of 6 nodes working".into(), "12:34".into())), ..Default::default() };
    let (state, tip) = tray_tip(&st, 2, true);
    assert_eq!(state, "warn");
    let v = engine::VERSION;
    assert_eq!(tip, format!("Reality Hop {v}  ·  5 of 6 nodes working  ·  12:34  ·  PIA dropped 2x in the last hour"));
    let (state, tip) = tray_tip(&WatchState::default(), 0, false);
    assert_eq!((state, tip), ("unk".into(), format!("Reality Hop {v}  ·  Not checked yet  ·  rh-core missing")));
}

#[test]
fn the_last_tray_state_comes_back_from_tray_json() {
    let d = data("tray");
    let paths = Paths::new(&d);
    assert_eq!(tray_load(&paths), WatchState::default());
    let t = serde_json::json!({"last": ["ok", "6 of 6 nodes working", "09:15"], "segs": ["ok", "warn"]});
    engine::data_files::jsave(&paths.tray_last, &t, None).unwrap();
    let st = tray_load(&paths);
    assert_eq!(st.last, Some(("ok".into(), "6 of 6 nodes working".into(), "09:15".into())));
    assert_eq!(st.segs, ["ok", "warn"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_tray_follows_the_window_unless_the_watcher_found_something_new() {
    let d = data("adopt");
    let paths = Paths::new(&d);
    let old =
        WatchState { last: Some(("bad".into(), "2 of 6 nodes working".into(), "08:00".into())), ..Default::default() };
    let t = serde_json::json!({"last": ["ok", "6 of 6 nodes working", "09:15"], "segs": ["ok", "ok"]});
    engine::data_files::jsave(&paths.tray_last, &t, None).unwrap();
    // the watcher's pass changed nothing: the window's newer result shows
    let mut st = old.clone();
    tray_adopt(&paths, &mut st, &old);
    assert_eq!(st.last.as_ref().map(|l| l.0.as_str()), Some("ok"));
    assert_eq!(st.segs, ["ok", "ok"]);
    // the watcher found something itself: its own result stays
    let mut st =
        WatchState { last: Some(("warn".into(), "5 of 6 nodes working".into(), "09:20".into())), ..old.clone() };
    tray_adopt(&paths, &mut st, &old);
    assert_eq!(st.last.as_ref().map(|l| l.0.as_str()), Some("warn"));
    let _ = std::fs::remove_dir_all(&d);
}

/// Fails every command: a stopped watcher must not reach the router.
struct NoRouter;

impl Ssh for NoRouter {
    fn run(&mut self, _: &str, _: Option<&str>, _: u64) -> Result<String, Error> {
        panic!("a stopped watcher contacted the router");
    }
}

#[test]
fn a_stopped_watcher_checks_nothing() {
    let d = data("stopped");
    let paths = Paths::new(&d);
    engine::settings::set_stopped(&paths, true).unwrap();
    let mut st = WatchState::default();
    assert_eq!(watch_cycle(&paths, &mut NoRouter, &mut st).unwrap(), None);
    assert_eq!(st, WatchState::default());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn clear_removes_the_last_24_hours_and_keeps_older_events_and_pings() {
    let d = data("clear");
    let paths = Paths::new(&d);
    let now = 2_000_000_000.0;
    engine::history::record(&paths.history, &[], Some(("replace", "older")), now - 30.0 * 3600.0);
    engine::history::record(&paths.history, &[("1.2.3.4".into(), Some(80))], Some(("drop", "PIA reconnecting")), now);
    engine::history::clear_day(&paths.history, now + 60.0).unwrap();
    let h = engine::history::load(&paths.history);
    let kinds: Vec<&str> = h["events"].as_array().unwrap().iter().map(|e| e[1].as_str().unwrap()).collect();
    assert_eq!(kinds, ["replace"], "only the event older than 24 hours stays");
    assert_eq!(h["pings"]["1.2.3.4"].as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_long_tooltip_is_cut_to_what_windows_shows() {
    let long = "x".repeat(200);
    let st = WatchState { last: Some(("warn".into(), long, "12:34".into())), ..Default::default() };
    let (_, tip) = tray_tip(&st, 3, false);
    assert_eq!(tip.chars().count(), engine::watcher::TIP_MAX);
    assert!(tip.ends_with('…'));
}

// 2026-12-07 20:30:01 UTC, written as core.log writes it on a PC at -0800
const T: f64 = 1_796_675_401.0;
const LOG: &str = "\
-0800 2026-12-07 12:29:50 INFO outbound/vless[vless-1]: outbound connection to www.gstatic.com:443
-0800 2026-12-07 12:30:01 ERROR [2326326243 7m11s] connection: connection download closed: read tcp 192.168.1.20:62790->198.51.100.7:443: wsarecv: A connection attempt failed because the connected party did not properly respond after a period of time, or established connection failed because connected host has failed to respond.
-0800 2026-12-07 12:30:05 ERROR [2791064959 2.11s] connection: open connection to 203.0.113.50:443 using outbound/vless[vless-2]: dial tcp 198.51.100.8:443: connectex: No connection could be made because the target machine actively refused it.
-0800 2026-12-07 12:30:06 ERROR [1 1s] connection: open connection to 203.0.113.9:443 using outbound/vless[vless-1]: tls: handshake failure
-0800 2026-12-07 13:30:01 ERROR [9 1m] connection: connection download closed: read tcp 192.168.1.20:5->198.51.100.9:443: wsarecv: did not properly respond
";

#[test]
fn core_log_failures_name_the_node_that_failed() {
    use engine::watcher::core_faults;
    assert_eq!(core_faults(LOG, T - 20.0, T + 20.0), ["198.51.100.7", "198.51.100.8"], "a stall and a refusal");
    assert_eq!(core_faults(LOG, T - 20.0, T + 1.0), ["198.51.100.7"], "the refusal is 4 s too late");
    assert!(core_faults(LOG, T + 100.0, T + 200.0).is_empty(), "nothing in that window");
    assert!(core_faults("garbage\n-0800 bad ERROR did not properly respond", 0.0, f64::MAX).is_empty());
}

#[test]
fn a_node_that_fails_at_two_pia_drops_in_a_day_is_the_staller() {
    let d = data("stall");
    let paths = Paths::new(&d);
    let node = |tag: &str, ip: &str| {
        serde_json::json!({"type": "vless", "tag": tag, "server": ip, "uuid": "u", "tls": {"server_name": "s",
            "utls": {"fingerprint": "chrome"}, "reality": {"public_key": "k", "short_id": "1"}}})
    };
    let cfg = serde_json::json!({"outbounds": [node("vless-1", "198.51.100.7"), node("vless-3", "198.51.100.9")]});
    std::fs::create_dir_all(paths.pc_cfg.parent().unwrap()).unwrap();
    std::fs::write(&paths.pc_cfg, cfg.to_string()).unwrap();
    std::fs::create_dir_all(&paths.logs).unwrap();
    std::fs::write(&paths.core_log, LOG).unwrap();
    let w = Watch::new();
    w.on_pia(&paths, "Connected");
    // drops are noted at the real time; the test drives staller with its own clock instead
    w.mark_drop(T);
    assert!(w.stall_check_due());
    assert_eq!(w.staller(&paths, T + 5.0), None, "core.log is read only 20 s after the drop");
    assert!(w.stall_check_due());
    assert_eq!(w.staller(&paths, T + 25.0), None, "one drop: 198.51.100.8 is not a node in use, .7 has one");
    assert!(!w.stall_check_due());
    w.mark_drop(T + 3600.0);
    assert_eq!(w.staller(&paths, T + 3625.0), None, "the drop an hour later is next to .9's failure only");
    w.mark_drop(T + 10.0);
    assert_eq!(w.staller(&paths, T + 3630.0).as_deref(), Some("198.51.100.7"), "two drops next to .7's failures");
    w.forgive("198.51.100.7");
    assert_eq!(w.staller(&paths, T + 3630.0), None, "forgiven once replaced");
    w.mark_drop(T);
    assert_eq!(w.staller(&paths, T + 86_500.0), None, "a day later the first one is too old to pair with");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_outage_that_fails_every_node_blames_none() {
    let d = data("outage");
    let paths = Paths::new(&d);
    let node = |tag: &str, ip: &str| {
        serde_json::json!({"type": "vless", "tag": tag, "server": ip, "uuid": "u", "tls": {"server_name": "s",
            "utls": {"fingerprint": "chrome"}, "reality": {"public_key": "k", "short_id": "1"}}})
    };
    // .7 stalls and .8 refuses at the same drop: both in use, so the line failed, not one node
    let cfg = serde_json::json!({"outbounds": [node("vless-1", "198.51.100.7"), node("vless-2", "198.51.100.8")]});
    std::fs::create_dir_all(paths.pc_cfg.parent().unwrap()).unwrap();
    std::fs::write(&paths.pc_cfg, cfg.to_string()).unwrap();
    std::fs::create_dir_all(&paths.logs).unwrap();
    std::fs::write(&paths.core_log, LOG).unwrap();
    let w = Watch::new();
    for k in 0..4 {
        w.mark_drop(T + k as f64);
    }
    assert_eq!(w.staller(&paths, T + 30.0), None);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn checks_while_pia_stays_down_space_out_to_half_an_hour() {
    use engine::watcher::fix_gap;
    assert_eq!(fix_gap(60.0), 300.0, "every 5 minutes at first");
    assert_eq!(fix_gap(1200.0), 600.0);
    assert_eq!(fix_gap(4.0 * 3600.0), 1800.0, "a long outage: every 30 minutes");
}

#[test]
fn a_restart_keeps_when_the_speed_check_and_vault_refresh_last_ran() {
    let d = data("tray-times");
    let paths = Paths::new(&d);
    std::fs::create_dir_all(paths.tray_last.parent().unwrap()).unwrap();
    std::fs::write(&paths.tray_last, r#"{"last":["ok","6 of 6","12:00"],"segs":[],"speed_t":1000.0,"vault_t":2000.0}"#)
        .unwrap();
    let st = tray_load(&paths);
    assert_eq!((st.speed_t, st.vault_t), (1000.0, 2000.0));
    std::fs::write(&paths.tray_last, r#"{"last":["ok","6 of 6","12:00"],"segs":[],"vault_t":9e15}"#).unwrap();
    assert_eq!(tray_load(&paths).vault_t, 0.0, "a time in the future (clock moved back) does not hold the refresh off");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_test_where_no_node_passes_does_not_shrink_the_vault() {
    use engine::vault::record;
    use serde_json::json;
    let mut v = serde_json::Map::new();
    let ok = |s: &str, ok: bool| json!({"server": s, "ok": ok});
    record(&mut v, &[ok("a", true), ok("b", true), ok("c", true)], "2026-12-08 10:00:00");
    for i in 0..5 {
        record(&mut v, &[ok("a", false), ok("b", false), ok("c", false)], &format!("2026-12-08 13:0{i}:00"));
    }
    assert_eq!(v.len(), 3, "no internet: every node fails, none is removed");
    for i in 0..3 {
        record(&mut v, &[ok("a", true), ok("b", false)], &format!("2026-12-08 14:0{i}:00"));
    }
    assert!(v.contains_key("a") && !v.contains_key("b"), "b failed 3 times while a passed: removed");
    for _ in 0..3 {
        record(&mut v, &[ok("c", false)], "2026-12-08 15:00:00");
    }
    assert!(!v.contains_key("c"), "a single node tested on its own still counts");
}
