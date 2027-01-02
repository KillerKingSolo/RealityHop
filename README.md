<p align="center"><img src="docs/images/logo.svg" alt="Reality Hop logo" width="110"></p>

<h1 align="center">Reality Hop</h1>

<p align="center">
  <a href="../../stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/KillerKingSolo/RealityHop?style=flat&label=Stars&color=F5C518&logo=github"></a>
  <a href="../../releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/KillerKingSolo/RealityHop/total?style=flat&label=Downloads&color=brightgreen"></a>
  <a href="../../releases/latest"><img alt="Version" src="https://img.shields.io/github/v/release/KillerKingSolo/RealityHop?style=flat&label=Version&color=blue"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-CC%20BY--NC--ND%204.0-orange?style=flat"></a>
  <br>
  <a href="../../releases/latest"><img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0067C0?style=flat&logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiI+PHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoNy41djcuNUgwek04LjUgMEgxNnY3LjVIOC41ek0wIDguNWg3LjVWMTZIMHpNOC41IDguNUgxNlYxNkg4LjV6Ii8+PC9zdmc+"></a>
  <a href="#install"><img alt="macOS 15 Sequoia, 26 Tahoe, and 27 Golden Gate" src="https://img.shields.io/badge/macOS-15%20Sequoia%20%7C%2026%20Tahoe%20%7C%2027%20Golden%20Gate-8E8E93?style=flat&logo=apple&logoColor=white"></a>
</p>

<p align="center">
  <b>English</b> · <a href="docs/lang/readme/README.es.md">Español</a> · <a href="docs/lang/readme/README.zh.md">简体中文</a> ·
  <a href="docs/lang/readme/README.ru.md">Русский</a> · <a href="docs/lang/readme/README.uk.md">Українська</a> ·
  <a href="docs/lang/readme/README.fa.md">فارسی</a> · <a href="docs/lang/readme/README.ar.md">العربية</a> ·
  <a href="docs/lang/readme/README.tr.md">Türkçe</a> · <a href="docs/lang/readme/README.vi.md">Tiếng Việt</a>
</p>

**Get your VPN through networks that block VPNs.** Reality Hop wraps your VPN connection in a VLESS + REALITY tunnel
([sing-box](https://github.com/SagerNet/sing-box)). To the network it looks like ordinary HTTPS to a big website,
such as cloudflare.com. It is made for networks that block VPNs:

- School, Work, Hotel, and Dorm Wi-Fi
- Public Wi-Fi in Airports, Cafés, Trains, and Libraries
- Routers with "VPN blocking", and internet providers that throttle or block VPN traffic
- Countries that filter the internet, such as China's Great Firewall, Russia, Iran, Turkmenistan, and the UAE

It finds free public nodes from [morpheusadam/v2ray-config](https://github.com/morpheusadam/v2ray-config) and [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes), tests them itself, keeps the fastest working ones in use, and replaces dead
ones on its own.

**What's new:** [CHANGELOG.md](CHANGELOG.md) (newest version first) · **Download:** [latest release](../../releases/latest)

![Setup wizard](docs/images/setup-welcome.png)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/flow-dark.png">
  <img alt="Your PC: the VPN app connects to Reality Hop over SOCKS5 port 2080. Its OpenVPN tunnel (TCP 443) runs inside a VLESS + REALITY tunnel across your network, where DPI on school, work, hotel, and dorm Wi-Fi sees only HTTPS to cloudflare.com. The REALITY node, which appears as cloudflare.com, passes the VPN tunnel on to the VPN server and the internet. Optionally, a phone running its own VPN app goes through a GL.iNet router in its own VLESS + REALITY tunnel to the same node." src="docs/images/flow-light.png">
</picture>

The network in between only sees an ordinary encrypted connection to a big website. Your VPN's own encryption stays
inside it the whole way.

## Screenshots

<table>
<tr><td colspan="2"><img src="docs/images/main-window.png" alt="Main window" width="100%"><br><b>Main window:</b> every node tested through the live tunnel, the last 24 hours, and the router tunnel.</td></tr>
<tr><td width="50%" valign="top"><img src="docs/images/candidates.png" alt="Candidates" width="100%"><br><b>Candidates:</b> nodes from the public list, pinged and tested on your PC; put any of them in a slot.</td><td width="50%" valign="top"><img src="docs/images/devices.png" alt="Router devices" width="100%"><br><b>Router devices:</b> choose which devices use the router tunnel, and how to keep their address fixed.</td></tr>
<tr><td width="50%" valign="top"><img src="docs/images/node-details.png" alt="Node details" width="100%"><br><b>Node details:</b> where a node is, how it tests, and its ping over 24 hours.</td><td width="50%" valign="top"><img src="docs/images/report.png" alt="Report a problem" width="100%"><br><b>Report a problem:</b> the logs with everything personal redacted, ready for a GitHub issue.</td></tr>
<tr><td colspan="2" align="center"><img src="docs/images/settings.png" alt="Settings" width="50%"><br><b>Settings:</b> checks, router features, updates, the sing-box channel, and shortcuts.</td></tr>
</table>

## Features

- **One exe, guided setup.** Download `RealityHop.exe`, run it, and the wizard does the rest: install, sing-box, the
  first nodes, your VPN app, and start at boot.
- **Finds and tests nodes for you.** It downloads the public node list, runs a real REALITY handshake and an HTTPS
  fetch through each candidate, and keeps the 6 fastest that work.
- **Repairs itself.** A background watcher with a tray icon checks the nodes every hour. It replaces a dead node and
  rescues from a vault of known-good nodes when all are down. With PIA, it reacts the moment the VPN drops.
- **Tray icon shows the state.** The center is the overall state. The ring has one segment per node: green for working,
  amber for slow, and red for dead.
- **Start menu and Windows search.** Press the Windows key and type Reality Hop. A desktop icon is optional.
- **Optional GL.iNet router support,** with a **Devices** window: choose which devices use the tunnel, and how to
  keep their address fixed (no changing MAC on the phone, and a Reserved IP for it in the GL.iNet panel's Clients list).
- **GL.iNet router:** put a phone, console, or TV through the tunnel too, with nothing installed on
  them. Turn it off and the router section disappears.
- **Router only.** No tunnel on the PC: the router tunnels the devices you choose, or every device on its main
  network, so all your traffic goes through the tunnel.
- **Shows the sing-box build** in use (stable or test build) under the name in the window.
- **Stop / Start for when you travel.** One button turns everything off, including the start at boot, until you press
  Start.
- **Several routers.** Each router has its own SSH key. Reality Hop recognizes the router of the network you are on and
  uses its settings. Add routers in Settings → Your routers.
- **9 languages.** English, Spanish, Simplified Chinese, Russian, Ukrainian, Persian, Arabic, Turkish, and Vietnamese.
  Pick one at the first start; change it in Settings. The activity log and problem reports stay in English.
- **Automatic updates.** Reality Hop updates itself from this repo's Releases. It installs only files with a
  GitHub [build attestation](docs/building.md#build-attestations) from this repo's release workflow, and checks the
  SHA-256.
- **sing-box keeps itself current on its own**, daily, on the channel you choose: **stable** (default) or **test
  builds** (beta, alpha). This does not wait for a Reality Hop release.
- **See what runs behind the scenes.** Turn on *Show backend files* to get buttons for the `PC`, `Router`, and `logs`
  folders: the live sing-box configs, the router scripts, and the three logs.
- **Anonymous problem reports.** *Report a problem* bundles the three logs with addresses, names, keys, and secrets
  replaced by tokens. You read it first, then attach it to a GitHub issue. Nothing is sent automatically.
- **One folder for everything.** Installs to `C:\Program Files\RealityHop`, or a folder you pick in the setup, with
  one UAC prompt. The program, the tunnel engine, the configs, and the logs all stay there, readable by your Windows
  user only. Updates install there without asking again. The program never runs as administrator. No telemetry.

## Install

1. Download **`RealityHop.exe`** from [Releases](../../releases/latest).
2. Run it. Windows SmartScreen may warn because the exe is not code-signed: click **More info → Run anyway**. Some
   antivirus programs flag unsigned apps by mistake; the source is all here, and you can
   [build it yourself](docs/building.md).
3. Follow the setup wizard:
   - **Install** copies Reality Hop to `C:\Program Files\RealityHop` (one UAC prompt), downloads sing-box, finds the first nodes,
     and starts the tunnel. This takes about a minute.
   - **Router?** asks whether you also want a GL.iNet router set up. If you answer yes, the wizard guides you
     through it step by step ([details](docs/router-setup.md)). If you answer no, Reality Hop shows only the PC part.
   - **VPN app** shows how to point your VPN at the tunnel ([details](docs/vpn-setup.md)).
   - **Finish** sets the background start at logon, the start at boot, and automatic updates.

Requirements: Windows 10 or 11 (64-bit) with Microsoft Edge WebView2 (part of Windows 11 and of current Windows 10),
and a VPN app that can use a SOCKS5 proxy.

### Mac

1. Download **`RealityHop-mac-apple-silicon.dmg`** (M1 and newer) or **`RealityHop-mac-intel.dmg`** from
   [Releases](../../releases/latest).
2. Open it and drag **Reality Hop** onto **Applications**. Run it from Applications, not from the disk image.
3. Open Reality Hop from Applications. The first time, macOS blocks it, because the app is not notarized by Apple
   (that needs a paid Apple developer account). Allow it once:
   1. macOS says it cannot verify Reality Hop. Click **Done**, not **Move to Trash**.

      <img src="docs/images/mac-not-opened.png" alt="macOS: RealityHop.app Not Opened, with Move to Trash and Done" width="240">

   2. Open **System Settings → Privacy & Security** and scroll down to **Security**.
   3. Next to "Reality Hop" was blocked, click **Open Anyway**, then **Open Anyway** again and enter your Mac password.

      <img src="docs/images/mac-open-anyway.png" alt="Privacy &amp; Security: RealityHop.app was blocked, with an Open Anyway button" width="600">

   You do this only once. Updates open without asking again. Right-click → **Open** no longer works on macOS 15 and
   newer. The source is all here, and you can [build it yourself](docs/building.md).
   [More help](docs/troubleshooting.md#mac-reality-hop-cannot-be-opened).
4. Follow the same setup wizard. No admin password is needed: everything stays in `~/Library/Application
   Support/RealityHop`, readable by your user only, and the background watcher shows in the menu bar.
5. PIA on a Mac: nothing to set in Split Tunnel. Reality Hop adds itself (Bypass VPN) and keeps its node addresses
   there, so PIA's kill switch can stay on. Run one DNS app at a time ([details](docs/vpn-setup.md)).

Requirements: macOS 15 or newer, Apple silicon or Intel, and a VPN app that can use a SOCKS5 proxy.
Get PIA for Mac from [its website](https://www.privateinternetaccess.com/download/mac-vpn), not the Mac App Store: the
App Store version has no Multi-Hop or Split Tunnel, so it cannot connect through Reality Hop.

## Set up your VPN app

Reality Hop listens on **SOCKS5 `127.0.0.1`, port `2080`**, with no username or password.

Your VPN must use **OpenVPN over TCP, port 443**. A SOCKS5 proxy carries TCP only, and 443 is the normal HTTPS port.

**Private Internet Access (PIA):**
Settings → Protocols: Protocol **OpenVPN**, Transport **TCP**, Remote Port **443**. Then Settings → Multi-Hop: tick
**Multi-hop and Obfuscation**, choose **SOCKS5 Proxy**, click **EDIT**, enter host `127.0.0.1` and port `2080`, and
save. Split Tunnel needs nothing from you: Reality Hop adds `rh-core.exe` and its test copy `rh-test.exe` as
**Bypass VPN** by itself. Only if PIA's command line refuses does the setup wizard show the step to do by hand: in
Settings → Split Tunnel, add `C:\Program Files\RealityHop\PC\rh-core.exe` and set it to **Bypass VPN**.

![PIA Multi-Hop with the SOCKS5 proxy](docs/images/pia-multihop-socks5.png)

![PIA Split Tunnel with rh-core.exe set to Bypass VPN](docs/images/pia-split-tunnel.png)

**Other VPN apps:** any app with a SOCKS5 proxy setting works the same way, using OpenVPN over TCP port 443. In an
OpenVPN config file, use `proto tcp` and the server's port `443`, and add `socks-proxy 127.0.0.1 2080`. See
[docs/vpn-setup.md](docs/vpn-setup.md).

## Controls

| Where | What |
|---|---|
| Tray&nbsp;icon | Double-click opens the window. Right-click: Restart tunnel, Check now, Rescue, and Quit. |
| **Check&nbsp;now** | Tests every node through the running tunnel. |
| **Restart&nbsp;tunnel** | Restarts the tunnel on the current nodes (about 2 seconds). |
| **Stop&nbsp;/&nbsp;Start** | Turns everything off, including the start at boot, for when you are away. Turn the VPN app's proxy off while stopped. |
| Nodes&nbsp;→&nbsp;**Show&nbsp;candidates** | Lists nodes from the public list; test them and put any of them in a slot, then restart and test the PC tunnel from the same window. |
| Nodes&nbsp;→&nbsp;**Rescue** | Use when every node is dead. Tests the vault of known-good nodes and puts the best 6 in. |
| Help&nbsp;→&nbsp;**Report&nbsp;a&nbsp;problem** | Makes a redacted report of the logs and opens a GitHub issue for you to attach it to. |
| Files&nbsp;(optional) | **Open backend folder** (`PC`, `Router`, `logs`, `anonymous-logs`) and **Open logs folder**. |
| **Settings** | Check interval, slow threshold, switching margin, router features on/off, sing-box stable or test builds (PC and router), show backend files, updates, run setup again, uninstall. |

**Uninstall:** Control Panel → Programs → Uninstall a program → Reality Hop. Windows Settings → Apps → Installed apps
→ Reality Hop, and Reality Hop's own Settings → Uninstall, do the same.

## Where the nodes come from

- **Node lists:** [morpheusadam/v2ray-config](https://github.com/morpheusadam/v2ray-config), file
  [`subs/bundles/reality.txt`](https://raw.githubusercontent.com/morpheusadam/v2ray-config/main/subs/bundles/reality.txt); [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes), file
  [`sub/verified_tls.txt`](https://raw.githubusercontent.com/rtwo2/FastNodes/outputs/sub/verified_tls.txt). Reality Hop
  keeps only VLESS + REALITY + XTLS-Vision nodes on port 443 that use a well-known front site. It then tests them
  itself; the lists' own verification is not trusted. When a server is on both lists, morpheusadam's entry is
  used: in tests its credentials worked wherever FastNodes' did, and on some servers where they did not.
- **Tunnel engine:** [SagerNet/sing-box](https://github.com/SagerNet/sing-box), downloaded from its official GitHub
  releases. Stable is the newest full release; test builds are the newest of all, alpha and beta included. The SHA-256
  checksum is checked, and the new build must accept the config before it replaces the old one. On your PC it runs as
  `rh-core.exe`.
- **Router engine:** Reality Hop's own build of sing-box for arm64 routers, made from the official source with
  everything the router does not use left out (18 MB instead of 27 MB for GL.iNet's 1.9.7 package). It follows the
  PC's channel unless Settings gives the router its own. Reality Hop asks before it updates the router, keeps the old
  build in the router's RAM, and puts it back if the new one does not start. The router's Plug-ins page keeps showing
  GL.iNet's 1.9.7 package; the sidebar shows the version that really runs. How it is built and checked:
  [`router-core/`](router-core/README.md).
- **Protocol:** VLESS with REALITY and XTLS-Vision, from [XTLS](https://github.com/XTLS).

## Privacy and security

- **Public nodes are run by strangers.** Your VPN still encrypts everything end to end, so a node sees only
  encrypted VPN traffic and its destination, the VPN server. Keep the VPN on top. Do not send private traffic through
  Reality Hop without a VPN.
- **What Reality Hop contacts:**
  - GitHub, for the node list, the sing-box releases, the router builds, and the Reality Hop releases.
  - `api.ipify.org`, fetched through each node when it is tested.
  - `www.gstatic.com/generate_204`, the latency test through the tunnel.
  - `ip-api.com`, for node locations, asked through the tunnel.
  - Quad9 DNS (`9.9.9.9`), through the tunnel.

  Nothing about you is sent anywhere, and there is no telemetry.
- **What it keeps:** configs, the node vault, logs, and settings in its install folder (folders `PC`, `Router`, `logs`,
  `anonymous-logs`), which only your Windows user can open. The router key is
  an SSH key made on your PC. Your router password is typed into Windows' own `ssh` and is never seen or stored by
  Reality Hop.
- Make sure you are allowed to use a VPN on the network you are on, and in the country you are in. Some countries
  restrict or ban VPNs; Reality Hop does not change the law where you are.

See [SECURITY.md](SECURITY.md) for security problems. For anything else, use **Report a problem** in the window and
attach the anonymous report to an issue. Never attach `pc-config.json`, `router-config.json`, or `vault.json`.

## Star history

**If Reality Hop helps you, please give it a star.** It is free and takes one click. Stars show me that people are
using it, help others find it, and keep me motivated to fix problems and add new features.

<a href="https://www.star-history.com/#KillerKingSolo/RealityHop&Date">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=KillerKingSolo/RealityHop&type=Date&theme=dark" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=KillerKingSolo/RealityHop&type=Date" />
   <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=KillerKingSolo/RealityHop&type=Date" />
 </picture>
</a>

## Documentation

- [How it works](docs/how-it-works.md)
- [GL.iNet router setup](docs/router-setup.md)
- [VPN app setup](docs/vpn-setup.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Building from source and releasing](docs/building.md)

## Run from source

Reality Hop is written in Rust with [Tauri](https://github.com/tauri-apps/tauri). With
[Rust](https://rustup.rs) installed:

```
cd rust
cargo run -p realityhop-app
```

Details, the Mac build, and the release steps: [docs/building.md](docs/building.md).

## License

[CC BY-NC-ND 4.0](LICENSE) (Creative Commons Attribution-NonCommercial-NoDerivatives 4.0). In short:

- **Share it unchanged, with credit:** Reality Hop by KillerKingSolo, sing-box by SagerNet, v2ray-config by morpheusadam, and FastNodes
  by rtwo2, with their links (see [LICENSE](LICENSE)).
- **No changed versions:** you may not share an edited copy.
- **No commercial use:** you may not sell it or use it for profit.

Anything beyond that needs permission. sing-box (GPL-3.0-or-later) and FastNodes (MIT) are separate projects under
their own licenses; Reality Hop downloads them at run time and does not ship them.
morpheusadam/v2ray-config states no license; Reality Hop only downloads its list at run time.
