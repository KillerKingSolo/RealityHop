# GL.iNet router setup

With the router set up, the devices you choose (a phone, a games console, a TV) go through the same kind of tunnel,
with nothing installed on them. Only their traffic is diverted. Everything else on the network, including the router
itself, stays as it is.

**Tested on:** GL-AXT1800, firmware 4.x, router sing-box 1.9.7. Other GL.iNet routers on firmware 4.x use the same
OpenWrt base and should work the same way, but they are untested. Reports are welcome in Issues.

The setup wizard does every step below. Answer **Yes** to "Do you have a GL.iNet router?", or later use
Settings → Router features, then Run setup again. This page explains what each step does, and how to do it by hand.

![Router step 1](images/setup-router-connect.png)

## Step 1: connect (SSH key)

Reality Hop talks to the router over SSH with a key of its own. It never needs or stores the router password.

1. The router address is `192.168.8.1` by default on GL.iNet routers.
2. Click **Add key to router**. Reality Hop makes a key pair with Windows' own `ssh-keygen`
   (`router_ed25519` in the install folder, `C:\Program Files\RealityHop` by default). A console window then opens and runs Windows' own `ssh`, which asks for
   the router password. That is the admin password of the GL.iNet web panel. Type it there; Reality Hop never sees it.
   The public key is added to `/etc/dropbear/authorized_keys` on the router.
3. Click **Test connection**. It shows the model, firmware and sing-box version.

![Router devices](images/devices.png)

Already have a key that the router accepts? Use **Use my own key file...** instead. Weak keys are refused: DSA, and RSA
under 3072 bits.

**The key.** Reality Hop makes an Ed25519 key (256-bit curve, about 128-bit strength, like RSA 3072). It has no
passphrase, because Reality Hop uses it in the background. The install folder protects it: only your Windows user, SYSTEM
and administrators can open it.

By hand: GL.iNet web panel → SYSTEM → Advanced Settings opens LuCI. In LuCI, go to System → Administration >
SSH-Keys and paste the contents of `router_ed25519.pub`.

## Step 2: sing-box on the router

The router needs `sing-box`, plus `jq` and `curl` for its self-repair. **Install sing-box on the router** runs
`opkg update; opkg install sing-box jq curl` over SSH.

By hand: GL.iNet web panel → **APPLICATIONS → Plug-ins**. Click **Update**, then search for and install `sing-box`,
`jq` and `curl`.

The router config is written for sing-box 1.9 to 1.12. The wizard warns you if the router has 1.13 or newer.

## Step 3: choose devices

Pick devices from the router's DHCP list, or type their addresses. Then click **Push to router**. This step:

- uploads `router-config.json`, which sing-box checks on the router before it is used;
- installs `/etc/sing-box/nft-devices.sh`, a firewall include that diverts only the chosen addresses into sing-box
  (tproxy port 7895), and registers it as `firewall.realityhop`. The chosen devices' DNS goes through the tunnel too, to
  the name server from Settings, except names of your own network (`.lan`). Their IPv6 is refused, so they use the
  tunnelled IPv4. While sing-box is down, their internet is blocked instead of going around the tunnel. Ping is not
  tunnelled;
- enables and restarts the router's sing-box service;
- installs the self-repair (`/etc/sing-box/heal.sh`, run by cron every 30 minutes) with a vault of known-good nodes.

**Change the list later** in the window: Router → **Devices**. Choose the devices, add an address by hand, then
**Save and push**.

**Give each chosen device a fixed address,** or it loses the tunnel when its address changes. On phones, first turn
off rotating private addresses for this Wi-Fi network (iPhone: Private Wi-Fi Address set to Off or Fixed; Android: use
the device MAC). Then GL.iNet web panel → **CLIENTS**: turn on the **Reserved IP** slider next to the device.

## Router only

Answer **Router only** to the router question in the setup (or turn on Settings → **Router only**) when nothing should
run on this PC's connection. The router then does all the tunnelling:

- **Every device on the main network** (setup step 3, or Router → Devices) puts everything on the router's main Wi-Fi
  and LAN through the tunnel, this PC included. Guest and IoT networks stay as they are. The main network's IPv6 is
  refused, so devices use the tunnelled IPv4 and nothing goes around the tunnel.
- Or choose single devices, as above.
- Node tests run on the router, because this PC's own traffic may go through the tunnel and would skew them.
- Your VPN app needs no proxy setting. Connect it as usual; OpenVPN over TCP 443 is the most reliable.

![Router only](images/router-only.png)

## Several PCs, one router

Any number of PCs with Reality Hop can share one router. The router holds the node set and the device list that run,
and the last push wins. Before a PC pushes or tests the router, it checks whether the router changed since it last
looked (another PC pushed, or the router repaired itself). If so, it takes the router's nodes and device list into its
own configs instead of pushing its older set over them. A push replaces the 6 nodes on the router; nothing is added
twice. Set the device list once on any PC, and include every device the router should tunnel.

## One PC, several routers

Settings → **Your routers** → **Add a router** sets up one more router, with this PC on that router's network. Each
router keeps its own SSH key, pinned host key, device list, sing-box channel and config.

Reality Hop works with one router at a time: the one that is here. Before a check or an action it looks at the router's
address, compares the MAC address with the saved one, and signs in with that router's key. When the router in use is not
here and another one is, it switches and tells you. This also works when two routers have the same address
(`192.168.8.1`). A router with a different host key is never used.

- Two routers here at once: the one in use stays. Press **Use** next to the other one to switch.
- The routers that are not in use keep running their tunnels and repair themselves (`heal.sh`). They do not get new nodes
  from this PC until they are in use again and you press **Push to router**.
- **Remove** deletes a router's key and config from this PC. Its tunnel keeps running.

**A new or reset router in place of the old one?** Settings → **Change router** forgets the old one and opens these router steps again.

Before every router step, Reality Hop checks that this PC is on its own router's network, so nothing is sent to another
network's router; away from home the router steps are skipped at once.

## How the router side stays healthy

- Your PC checks the router tunnel with **Test on router** and pushes new nodes whenever it replaces some.
- `heal.sh` runs every 30 minutes but stands down while your PC has looked after the nodes within the last 2 hours.
  When the PC is off and every node fails twice, a minute apart, it swaps in the next 6 nodes from its vault. It keeps
  going until a set works, and logs to `/etc/sing-box/heal.log`.
- If the sing-box service is disabled, the firewall include removes the diversion, so no device is ever cut off.
- Nothing can connect to the router's port 7895 (where sing-box receives the diverted traffic) directly: the
  firewall include drops it, so no device can make sing-box dial itself.

## Turn the router tunnel off

- **Uninstall** Reality Hop and answer yes to "Also switch the tunnel on the router off?". Or run this over SSH:

  ```
  uci set sing-box.main.enabled=0; uci commit sing-box; /etc/init.d/sing-box stop
  sed -i '/heal.sh/d' /etc/crontabs/root; /etc/init.d/cron restart; fw4 reload
  ```
- Settings → Router features **off** only hides the router section on the PC. The router keeps running as it is.
