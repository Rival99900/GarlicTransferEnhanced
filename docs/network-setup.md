# The PS5 is not found

GarlicTransfer Enhanced finds the PS5 with a search sent to the whole
network. When nothing answers, it now asks each address of the network once
(some routers drop network-wide searches). If the PS5 is still not found,
open **Help → The PS5 is not found?** in the app and click **Check my
network**: it says what blocks, and on Windows **Repair the network** fixes
the usual causes with one administrator approval.

## What usually blocks

| Cause | How to tell | Fix |
| --- | --- | --- |
| Windows blocks the app | The check says "Windows blocks the app", or "The PS5 answers a ping but not the app" | Repair the network, or click **Allow** when Windows asks about `python.exe` or GarlicTransfer Enhanced |
| Not the same network | "The PS5 is on another network than this PC" | Connect both to the same home router: no guest Wi-Fi, no phone hotspot |
| Router isolates devices | Same network, but "The PS5 does not answer at this address" | Turn off "AP/client isolation" on the router, or plug the PS5 in with a cable |
| VPN on the PC | "VPN or virtual network card active" | Turn the VPN off during transfers |
| Chromebook | "Linux on a Chromebook cannot see the PS5" | ChromeOS Linux sits behind its own address; try its port forwarding (TCP 1004, TCP 1005, UDP 1006), otherwise use a Windows PC or a Mac |

## Why it works on one PC and not on another

The app's backend is a `python.exe` that waits for the PS5 on TCP 1004, TCP
1005 and UDP 1006. The first time, Windows asks whether to allow it. **Allow**
creates a rule and transfers work, even on a network marked Public.
**Cancel** (or closing that window) creates a rule that **blocks** it, and
nothing says so afterwards: the PS5 just stays invisible.

The portable exe unpacks into a new folder at every version, so Windows asks
again at every version. **Repair the network** adds one rule by port that
stays valid, removes the blocking rules of the app's `python.exe`, cleans up
the rules of folders that no longer exist and sets the network to Private.
The firewall stays on.

## By hand

1. Connect the PC and the PS5 to the same home router. A cable for the PS5 is
   best.
2. Find the PS5's IP: PS5 **Settings → Network → View Connection Status**.
3. **Windows**: click **Allow** when Windows asks about `python.exe` or
   GarlicTransfer Enhanced. Set the network to Private: **Settings → Network &
   internet → your network → Private network**.
4. **macOS 15 and later**: **System Settings → Privacy & Security → Local
   Network** → turn GarlicTransfer Enhanced on.
5. **Linux**: open the ports, for example `sudo ufw allow 1004:1005/tcp && sudo
   ufw allow 1006/udp`, or with firewalld `sudo firewall-cmd
   --add-port=1004-1005/tcp --add-port=1006/udp --permanent && sudo
   firewall-cmd --reload`.
6. In the app: **Console → Find PlayStations**, or type the PS5's IP in
   **Manual connect**.
7. Still nothing: restart the router and the PS5, then try again.

Network discovery and file sharing in Windows do not need to be on: the
firewall rule is what matters.
