#!/bin/sh
# fw4 include, re-run on every firewall reload and at boot.
# Diverts the chosen LAN devices, or every device on the main network (Reality Hop fills this in), into sing-box tproxy
# (7895). Their DNS (53) goes to sing-box's DNS inbound (5354), and their IPv6 is refused, so neither goes around the
# tunnel.
# If the sing-box service is disabled, removes the diversion instead, so no device is ever cut off.
if [ "$(uci -q get sing-box.main.enabled)" != "1" ]; then
  nft list tables 2>/dev/null | grep -q 'inet singbox' && nft delete table inet singbox
  ip rule del fwmark 1 table 100 2>/dev/null; exit 0
fi
modprobe nft_tproxy 2>/dev/null; modprobe nft_socket 2>/dev/null
diversion() { cat <<'NFT'
table inet singbox {
  set tunneled { type ipv4_addr; @ELEMENTS@ }
  chain prerouting {
    type filter hook prerouting priority mangle; policy accept;
    meta mark 0xff counter return
    # TCP only: for a UDP answer sing-box opens a socket on the server's address, and that would then catch every
    # device's packets to that server
    meta l4proto tcp socket transparent 1 meta mark set 1 counter accept
    @WHO@ meta l4proto { tcp, udp } th dport 53 counter return
    ip daddr { 127.0.0.0/8, 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, 224.0.0.0/4, 240.0.0.0/4 } counter return
    @WHO@ meta l4proto { tcp, udp } tproxy ip to 127.0.0.1:7895 meta mark set 1 counter accept
    # sing-box is down: the rule above matches nothing then, and the traffic would go out without the tunnel
    @WHO@ meta l4proto { tcp, udp } counter drop
  }
  # sing-box listens for the diverted traffic on every address, so any device could connect to the router's port 7895
  # and make sing-box dial itself. Diverted packets keep their real port (443, ...), so nothing may reach 7895 directly.
  chain input {
    type filter hook input priority filter - 1; policy accept;
    meta l4proto { tcp, udp } th dport 7895 counter drop
  }
  # with every device tunnelled, their IPv6 would go around the tunnel: refused, so they use the tunnelled IPv4
  chain forward {
    type filter hook forward priority filter - 1; policy accept;
@V6@
  }
}
NFT
}
# The devices are chosen by IPv4 address. To know their IPv6 too, the hardware address of each comes from the DHCP
# leases, the router's neighbor table and its IPv4 traffic. DNS moves only when the config listens for it (a config
# from before that keeps the router's DNS)
MACS=$(for d in @DEVICES@; do
  awk -v d="$d" '$3 == d { print $2 }' /tmp/dhcp.leases; ip -4 neigh show to "$d" | sed -n 's/.*lladdr \([0-9a-f:]*\).*/\1/p'
done 2>/dev/null | sort -u | tr '\n' ' ' | sed 's/ $//; s/ /, /g')
[ -z "$MACS" ] || MACS="elements = { $MACS }"
DNS=; jq -e '.inbounds[] | select(.listen_port == 5354 and .listen == "::")' /etc/sing-box/config.json >/dev/null 2>&1 && DNS='@DNS@'
dns_and_ipv6() { cat <<NFT
table inet singbox {
  set macs { type ether_addr; size 1024; flags dynamic,timeout; timeout 1d; $MACS }
  chain learn {
    type filter hook prerouting priority mangle - 1; policy accept;
    @LEARN@
  }
  chain dns {
    type nat hook prerouting priority dstnat - 1; policy accept;
    $DNS
  }
  # only diverted DNS and the router itself reach 5354
  chain dns_input {
    type filter hook input priority filter - 1; policy accept;
    iifname != "lo" meta l4proto { tcp, udp } th dport 5354 ct status & dnat == 0 counter drop
  }
  # the same for the IPv6 of chosen devices
  chain forward_macs {
    type filter hook forward priority filter - 1; policy accept;
    iifname "br-lan" oifname != "br-lan" ether saddr @macs meta nfproto ipv6 counter reject
  }
}
NFT
}
# The new rules replace the old ones in one step, so nothing gets past while they change. A router whose firewall lacks
# a part of the second half keeps the first
load() { { echo 'table inet singbox'; echo 'delete table inet singbox'; cat; } | nft -f -; }
{ diversion; dns_and_ipv6; } | load 2>/dev/null || {
  logger -t realityhop 'DNS and IPv6 of the tunnelled devices are not diverted: nft refused the rules'; diversion | load
}
ip rule list | grep -q 'fwmark 0x1 lookup 100' || ip rule add fwmark 1 table 100
ip route show table 100 | grep -q 'local default' || ip route add local default dev lo table 100
