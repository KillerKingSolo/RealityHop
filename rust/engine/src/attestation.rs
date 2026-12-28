//! GitHub build attestations: proof that a file was built by one workflow of the Reality Hop repository, at one tag or
//! branch. The proof is a Sigstore bundle published next to the file. The official sing-box builds are checked the same
//! way, with the proofs GitHub keeps for that repository.
//!
//! Checked: the certificate comes from Sigstore's certificate authority, names that workflow and was given to GitHub
//! Actions; its key signed the statement; the statement lists the file's name and SHA-256.
//! Not checked: Sigstore's public log. Its keys change over time, and a copy with old keys could never update again.
//! The certificate lasts 10 minutes and its key never leaves GitHub's build, so its own start time is used as the time.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rustls_pki_types::{CertificateDer, UnixTime};
use serde_json::Value;
use std::time::Duration;
use webpki::{EndEntityCert, KeyUsage, anchor_from_trusted_cert, ring as alg};

/// The file name of the app release's attestation.
pub const APP_BUNDLE: &str = "RealityHop.sigstore.json";
/// The file name of a router build's attestation; it covers the manifest, which holds the build's SHA-256.
pub const ROUTER_BUNDLE: &str = "manifest-arm64.sigstore.json";

// Sigstore's certificate authority (github.com/sigstore/root-signing, targets/trusted_root.json), valid to 2031-10
const ROOT: &[u8] = include_bytes!("../resources/fulcio-root.der");
const INTERMEDIATE: &[u8] = include_bytes!("../resources/fulcio-intermediate.der");

const CODE_SIGNING: &[u8] = &[0x2b, 6, 1, 5, 5, 7, 3, 3];
const SUBJECT_ALT_NAME: &[u8] = &[0x55, 0x1d, 0x11];
const OIDC_ISSUER: &[u8] = &[0x2b, 6, 1, 4, 1, 0x83, 0xbf, 0x30, 1, 8]; // 1.3.6.1.4.1.57264.1.8
const GITHUB_ACTIONS: &[u8] = b"https://token.actions.githubusercontent.com";
const STATEMENT: &str = "application/vnd.in-toto+json";

// The workflow that builds the app, at a version's tag
pub fn app_signer(ver: &str) -> String {
    signer("release.yml", &format!("refs/tags/v{ver}"))
}

// The workflow that builds the router's sing-box, on main
pub fn router_signer() -> String {
    signer("router-core.yml", "refs/heads/main")
}

// A workflow of this repository as the certificate names it
pub fn signer(workflow: &str, git_ref: &str) -> String {
    format!("https://github.com/{}/.github/workflows/{workflow}@{git_ref}", crate::REPO)
}

// Ok when the bundle proves that signer built a file with this name and SHA-256
pub fn verify(bundle: &[u8], signer: &str, name: &str, sha256: &str) -> Result<(), String> {
    let r = serde_json::from_slice(bundle).map_err(|_| "the attestation is not readable".to_string());
    r.and_then(|b| check(&b, |s| s == signer, name, sha256))
        .map_err(|e| format!("{name} is not proven to come from {}: {e}", crate::REPO))
}

/// The repository of the official sing-box.
pub const CORE_REPO: &str = "SagerNet/sing-box";

// Where GitHub gives the attestations of a sing-box file
pub fn core_proofs_url(sha256: &str) -> String {
    format!("https://api.github.com/repos/{CORE_REPO}/attestations/sha256:{sha256}")
}

// sing-box's own build workflow on one of its branches or tags (stable and testing today); not a pull request's build
fn core_signed(signer: &str) -> bool {
    signer
        .strip_prefix(&format!("https://github.com/{CORE_REPO}/.github/workflows/build.yml@refs/"))
        .is_some_and(|r| r.starts_with("heads/") || r.starts_with("tags/"))
}

// Ok when one attestation in GitHub's answer for the file proves that sing-box's own workflow built it. GitHub adds one
// of its own for each release, which another authority signs: it is passed over
pub fn verify_core(answer: &[u8], name: &str, sha256: &str) -> Result<(), String> {
    let v: Value = serde_json::from_slice(answer).unwrap_or_default();
    let mut why = "it has no build attestation".to_string();
    for a in v["attestations"].as_array().into_iter().flatten() {
        match check(&a["bundle"], core_signed, name, sha256) {
            Ok(()) => return Ok(()),
            Err(e) => why = e,
        }
    }
    Err(format!("{name} is not proven to come from {CORE_REPO}: {why}"))
}

fn check(b: &Value, signed_by: impl Fn(&str) -> bool, name: &str, sha256: &str) -> Result<(), String> {
    let vm = &b["verificationMaterial"];
    // one certificate, or a chain with the CA's own certificates after it (they are checked against ROOT like ours)
    let mut certs = match vm["x509CertificateChain"]["certificates"].as_array() {
        Some(c) => c.iter().map(|c| decode(&c["rawBytes"])).collect::<Result<Vec<_>, _>>()?,
        None => vec![decode(&vm["certificate"]["rawBytes"])?],
    }
    .into_iter();
    let leaf = certs.next().ok_or("the attestation has no certificate")?;
    let mut between = vec![CertificateDer::from(INTERMEDIATE)];
    between.extend(certs.map(CertificateDer::from));
    let fields = CertFields::read(&leaf).ok_or("its certificate is not readable")?;
    let der = CertificateDer::from(leaf.as_slice());
    let cert = EndEntityCert::try_from(&der).map_err(|_| "its certificate is not readable")?;
    let root = CertificateDer::from(ROOT);
    let anchors = [anchor_from_trusted_cert(&root).map_err(|e| e.to_string())?];
    let usage = KeyUsage::required(CODE_SIGNING);
    let algs = [alg::ECDSA_P384_SHA384, alg::ECDSA_P256_SHA256];
    cert.verify_for_usage(&algs, &anchors, &between, fields.start, usage, None, None)
        .map_err(|e| format!("its certificate is not from Sigstore ({e})"))?;
    if fields.issuer != GITHUB_ACTIONS {
        return Err("its certificate was not given to GitHub Actions".into());
    }
    if !std::str::from_utf8(fields.signer).is_ok_and(signed_by) {
        return Err(format!("it was made by {}", String::from_utf8_lossy(fields.signer)));
    }
    let env = &b["dsseEnvelope"];
    let body = decode(&env["payload"])?;
    if env["payloadType"] != STATEMENT {
        return Err("the attestation is of another kind".into());
    }
    let mut signed = format!("DSSEv1 {} {STATEMENT} {} ", STATEMENT.len(), body.len()).into_bytes();
    signed.extend_from_slice(&body);
    let sig = decode(&env["signatures"][0]["sig"])?;
    cert.verify_signature(alg::ECDSA_P256_SHA256, &signed, &sig).map_err(|_| "its signature is wrong")?;
    let statement: Value = serde_json::from_slice(&body).map_err(|_| "the attestation is not readable")?;
    let files = statement["subject"].as_array().map(Vec::as_slice).unwrap_or_default();
    let listed =
        |f: &Value| f["name"] == name && f["digest"]["sha256"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(sha256));
    if sha256.len() == 64 && files.iter().any(listed) { Ok(()) } else { Err("the file is not the one built".into()) }
}

fn decode(v: &Value) -> Result<Vec<u8>, String> {
    v.as_str().and_then(|s| STANDARD.decode(s).ok()).ok_or_else(|| "the attestation is not complete".into())
}

// What webpki does not give out from a certificate. Trusted only after the chain check
struct CertFields<'a> {
    start: UnixTime,
    signer: &'a [u8],
    issuer: &'a [u8],
}

impl<'a> CertFields<'a> {
    fn read(cert: &'a [u8]) -> Option<Self> {
        let (_, cert, _) = tlv(cert)?;
        let (_, mut tbs, _) = tlv(cert)?;
        let (mut start, mut signer, mut issuer) = (None, None, None);
        let mut n = 0;
        while !tbs.is_empty() {
            let (tag, body, rest) = tlv(tbs)?;
            // version, serial, signature, issuer, validity
            if n == 4 {
                start = utc_time(tlv(body)?);
            }
            if tag == 0xa3 {
                let (_, mut list, _) = tlv(body)?;
                while !list.is_empty() {
                    let (_, ext, more) = tlv(list)?;
                    list = more;
                    let (_, oid, value) = tlv(ext)?;
                    let (tag, inner, after) = tlv(value)?;
                    let inner = if tag == 1 { tlv(after)?.1 } else { inner }; // a "critical" flag comes first
                    if oid == SUBJECT_ALT_NAME {
                        let (_, names, _) = tlv(inner)?;
                        let (kind, uri, others) = tlv(names)?;
                        signer = (kind == 0x86 && others.is_empty()).then_some(uri);
                    } else if oid == OIDC_ISSUER {
                        issuer = Some(tlv(inner)?.1);
                    }
                }
            }
            tbs = rest;
            n += 1;
        }
        Some(Self { start: start?, signer: signer?, issuer: issuer? })
    }
}

// The first DER value: (tag, content, what follows)
fn tlv(b: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, b) = b.split_first()?;
    let (&first, b) = b.split_first()?;
    let (len, b) = match first {
        0..=0x7f => (first as usize, b),
        0x81 => (*b.first()? as usize, b.get(1..)?),
        0x82 => (u16::from_be_bytes([*b.first()?, *b.get(1)?]) as usize, b.get(2..)?),
        _ => return None,
    };
    Some((tag, b.get(..len)?, b.get(len..)?))
}

// YYMMDDHHMMSSZ (20YY)
fn utc_time((tag, t, _): (u8, &[u8], &[u8])) -> Option<UnixTime> {
    if tag != 0x17 || t.len() != 13 || t[12] != b'Z' || !t[..12].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let n = |i: usize| ((t[i] - b'0') * 10 + t[i + 1] - b'0') as u64;
    let (y, m, d) = (2000 + n(0), n(2), n(4));
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // days since 1970, with the year starting in March so that a leap day comes last
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + d - 1 - 719_468;
    Some(UnixTime::since_unix_epoch(Duration::from_secs(days * 86400 + n(6) * 3600 + n(8) * 60 + n(10))))
}
