#!/usr/bin/env python3
"""Search for PS5s one address at a time. Added by GarlicTransfer Enhanced 0.5.0.

The normal search (dt_discovery) sends one broadcast per network card. Some
routers and Wi-Fi access points drop broadcasts, so the PS5 never answers and
people type its IP by hand. This sends the same SRCH request to each address
of the PC's own subnet (254 at most per card) from one socket per card, and
collects the answers the same way.
"""
import argparse
import ipaddress
import json
import select
import socket
import time

from poc.dt_discovery import SRCH, UDP_RESET_ERRORS, parse_response

MAX_TARGETS = 254


# Function = Sweep Targets
def sweep_targets(address, netmask):
    """Every host of the card's subnet, or of its /24 when the subnet is larger."""
    try:
        network = ipaddress.IPv4Network(f"{address}/{netmask}", strict=False)
    except ValueError:
        return []
    if network.prefixlen < 24:
        network = ipaddress.IPv4Network(f"{address}/24", strict=False)
    own = ipaddress.IPv4Address(address)
    return [str(host) for host in network.hosts() if host != own][:MAX_TARGETS]


# Function = Sweep
def sweep(cards, timeout=2.5, port=1006, pace=0.002):
    """cards: [(bind address, netmask)]. Returns the consoles that answered."""
    consoles = {}
    sockets = []
    try:
        for bind, netmask in cards:
            targets = sweep_targets(bind, netmask)
            if not targets:
                continue
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            try:
                sock.bind((bind, 0))
                sock.setblocking(False)
            except OSError:
                sock.close()
                continue
            sockets.append(sock)
            for target in targets:
                try:
                    sock.sendto(SRCH, (target, port))
                except OSError:
                    # One unreachable address (no route, full buffer) must not
                    # stop the others.
                    pass
                if pace:
                    time.sleep(pace)
        deadline = time.monotonic() + timeout
        while sockets:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
            readable, _, _ = select.select(sockets, [], [], min(0.2, remaining))
            for sock in readable:
                while True:
                    try:
                        response, address = sock.recvfrom(4096)
                    except BlockingIOError:
                        break
                    except OSError as error:
                        if error.errno not in UDP_RESET_ERRORS and getattr(error, "winerror", None) != 10054:
                            raise
                        break
                    if response.startswith(b"HTTP/1.1"):
                        consoles[address[0]] = parse_response(response, address)
    finally:
        for sock in sockets:
            sock.close()
    return list(consoles.values())


# Function = Sweep Command
def main():
    parser = argparse.ArgumentParser(description="Search for PS5s address by address")
    parser.add_argument("--cards", required=True, help='JSON list of {"bind": "192.168.1.20", "netmask": "255.255.255.0"}')
    parser.add_argument("--port", type=int, default=1006)
    parser.add_argument("--timeout", type=float, default=2.5)
    args = parser.parse_args()
    cards = [(item["bind"], item.get("netmask") or "255.255.255.0") for item in json.loads(args.cards)]
    print(json.dumps({"consoles": sweep(cards, args.timeout, args.port)}), flush=True)


if __name__ == "__main__":
    main()
