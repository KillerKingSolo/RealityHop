//! The build attestation check, on a real GitHub attestation (astral-sh/ruff 0.17.8) and a forged copy of it: the same
//! statement and names, signed with a certificate from another authority.

use engine::attestation::{app_signer, router_signer, verify, verify_core};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const REAL: &str = include_str!("attestation/ruff.sigstore.json");
const FORGED: &str = include_str!("attestation/forged.sigstore.json");
const SIGNER: &str = "https://github.com/astral-sh/ruff/.github/workflows/release.yml@refs/heads/main";
const NAME: &str = "dist-manifest.json";
const SHA: &str = "1fef0d62c40089acfa20a2fdda6a9479798b7eb4c3fc6657cea8d88c6a7617cc";

fn refused(bundle: &str, signer: &str, name: &str, sha: &str, why: &str) {
    let e = verify(bundle.as_bytes(), signer, name, sha).unwrap_err();
    assert!(e.contains(why), "{e:?} should say {why:?}");
}

// The real bundle with one value changed
fn changed(f: impl Fn(&mut Value)) -> String {
    let mut v: Value = serde_json::from_str(REAL).unwrap();
    f(&mut v);
    v.to_string()
}

#[test]
fn a_real_attestation_passes() {
    verify(REAL.as_bytes(), SIGNER, NAME, SHA).unwrap();
}

#[test]
fn another_file_repository_workflow_or_version_is_refused() {
    refused(REAL, SIGNER, NAME, &"0".repeat(64), "not the one built");
    refused(REAL, SIGNER, NAME, "", "not the one built");
    refused(REAL, SIGNER, "RealityHop.exe", SHA, "not the one built");
    refused(REAL, &app_signer("2.2.2"), NAME, SHA, "it was made by https://github.com/astral-sh/ruff/");
    refused(REAL, &router_signer(), NAME, SHA, "it was made by");
    refused(REAL, &SIGNER.replace("release.yml", "ci.yml"), NAME, SHA, "it was made by");
    refused(REAL, &SIGNER.replace("heads/main", "tags/v9.0.0"), NAME, SHA, "it was made by");
    refused(REAL, &format!("{SIGNER}x"), NAME, SHA, "it was made by");
}

#[test]
fn a_certificate_from_another_authority_is_refused() {
    refused(FORGED, SIGNER, NAME, SHA, "not from Sigstore");
    // the forger's signature under the real certificate
    let forged: Value = serde_json::from_str(FORGED).unwrap();
    let mixed = changed(|v| v["dsseEnvelope"] = forged["dsseEnvelope"].clone());
    refused(&mixed, SIGNER, NAME, SHA, "signature is wrong");
}

#[test]
fn a_changed_statement_or_signature_is_refused() {
    let body = r#"{"subject":[{"name":"dist-manifest.json","digest":{"sha256":"00"}}]}"#;
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let swapped = changed(|v| v["dsseEnvelope"]["payload"] = STANDARD.encode(body).into());
    refused(&swapped, SIGNER, NAME, SHA, "signature is wrong");
    refused(&changed(|v| v["dsseEnvelope"]["signatures"] = json!([])), SIGNER, NAME, SHA, "not complete");
    refused(&changed(|v| v["dsseEnvelope"]["payloadType"] = "text/plain".into()), SIGNER, NAME, SHA, "another kind");
    refused(&changed(|v| v["verificationMaterial"] = json!({})), SIGNER, NAME, SHA, "not complete");
    for junk in ["", "{}", "[]", "not found"] {
        assert!(verify(junk.as_bytes(), SIGNER, NAME, SHA).is_err());
    }
}

// GitHub's real answer for the official sing-box 1.14.11 for Windows: its own release attestation, then the build's
const CORE: &str = include_str!("attestation/sing-box.json");
const CORE_NAME: &str = "sing-box-1.14.11-windows-amd64.zip";
const CORE_SHA: &str = "8cccfc8e6c8f1fe5c52095f62140b86c0b507a94b94010db4281b7dec7c27405";

#[test]
fn an_official_sing_box_passes_and_anything_else_is_refused() {
    verify_core(CORE.as_bytes(), CORE_NAME, CORE_SHA).unwrap();
    let no = |answer: &str, name: &str, sha: &str, why: &str| {
        let e = verify_core(answer.as_bytes(), name, sha).unwrap_err();
        assert!(e.contains(why), "{e:?} should say {why:?}");
    };
    no(CORE, CORE_NAME, &"0".repeat(64), "not the one built");
    no(CORE, "sing-box-1.14.12-windows-amd64.zip", CORE_SHA, "not the one built");
    // only GitHub's own attestation, or none at all
    let mut v: Value = serde_json::from_str(CORE).unwrap();
    v["attestations"].as_array_mut().unwrap().truncate(1);
    no(&v.to_string(), CORE_NAME, CORE_SHA, "certificate is not readable");
    for junk in ["", "{}", "[]", r#"{"attestations":[]}"#] {
        no(junk, CORE_NAME, CORE_SHA, "no build attestation");
    }
    // real proofs of another repository, and a forged one
    let one = |b: &str| json!({"attestations": [{"bundle": serde_json::from_str::<Value>(b).unwrap()}]}).to_string();
    no(&one(REAL), NAME, SHA, "it was made by https://github.com/astral-sh/ruff/");
    no(&one(FORGED), NAME, SHA, "not from Sigstore");
}

// A certificate cut short or with any one byte changed never passes and never panics
#[test]
fn a_damaged_certificate_is_refused() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let v: Value = serde_json::from_str(REAL).unwrap();
    let cert = STANDARD.decode(v["verificationMaterial"]["certificate"]["rawBytes"].as_str().unwrap()).unwrap();
    let with = |c: &[u8]| changed(|v| v["verificationMaterial"]["certificate"]["rawBytes"] = STANDARD.encode(c).into());
    for i in (0..cert.len()).step_by(3) {
        assert!(verify(with(&cert[..i]).as_bytes(), SIGNER, NAME, SHA).is_err(), "cut at {i}");
        let mut c = cert.clone();
        c[i] ^= 0xff;
        assert!(verify(with(&c).as_bytes(), SIGNER, NAME, SHA).is_err(), "byte {i}");
    }
}

#[test]
fn a_release_without_an_attestation_is_not_installed() {
    let r = json!({"tag_name": "v9.0.0", "body": "", "assets": [{"name": engine::installer::ASSET}]});
    let rel = engine::installer::latest(&r, engine::installer::ASSET).unwrap();
    assert_eq!(rel.proof, "");
    let d = std::env::temp_dir().join(format!("rh-no-proof-{}", std::process::id()));
    let exe = d.join("RealityHop.exe");
    if cfg!(windows) {
        let e = engine::app_install::apply_update(&engine::paths::Paths::new(&d), &rel, &exe).unwrap_err();
        assert!(e.contains("no build attestation"), "{e}");
        assert!(!exe.exists());
    }
    let _ = std::fs::remove_dir_all(&d);
}

// The release workflows run this on what they just built, before they publish it: the app's own check must accept it.
// RH_TEST_BUNDLE: the bundle; RH_TEST_SIGNER: an app version, or "router"; RH_TEST_FILES: the files, one a line
#[test]
fn a_new_release_passes_its_own_check() {
    let Ok(bundle) = std::env::var("RH_TEST_BUNDLE") else { return };
    let who = std::env::var("RH_TEST_SIGNER").unwrap();
    let signer = if who == "router" { router_signer() } else { app_signer(&who) };
    let files = std::env::var("RH_TEST_FILES").unwrap();
    assert!(!files.trim().is_empty());
    for f in files.lines().map(str::trim).filter(|f| !f.is_empty()) {
        let sha: String = Sha256::digest(std::fs::read(f).unwrap()).iter().map(|x| format!("{x:02x}")).collect();
        let name = std::path::Path::new(f).file_name().unwrap().to_string_lossy().into_owned();
        verify(&std::fs::read(&bundle).unwrap(), &signer, &name, &sha).unwrap();
        println!("{name}: accepted");
    }
}
