#!/usr/bin/env bash
# Bouwt de site én de inzicht-server (x86_64-musl) en zet ze live op hendriks.pm / patrick.barfu.nl.
# Werkt vanaf de desktop (directe SSH naar CT 137) en vanaf de werkplek (via de Proxmox-host slachtedyk).
set -euo pipefail
cd "$(dirname "$0")"

./bouw.sh

BIN=target/x86_64-unknown-linux-musl/release/inzicht
echo "== inzicht-server bouwen (musl)"
cargo zigbuild --release -p inzicht --target x86_64-unknown-linux-musl
[ -x "$BIN" ] || { echo "binary niet gevonden: $BIN" >&2; exit 1; }

if ssh -o BatchMode=yes -o ConnectTimeout=3 root@10.10.20.137 true 2>/dev/null; then
  echo "== statische site uploaden (dienst-route)"
  ~/projecten/homelab/scripts/dienst.sh upload patrick "$PWD/dist"

  echo "== inzicht-server uploaden"
  ssh root@10.10.20.137 'install -d -m 0755 /usr/local/bin'
  scp -q "$BIN" root@10.10.20.137:/usr/local/bin/hendriks-inzicht.new
  ssh root@10.10.20.137 'set -e
    chmod 0755 /usr/local/bin/hendriks-inzicht.new
    mv -f /usr/local/bin/hendriks-inzicht.new /usr/local/bin/hendriks-inzicht
    systemctl restart hendriks-inzicht
    sleep 1
    systemctl is-active --quiet hendriks-inzicht'
else
  echo "== statische site uploaden (via slachtedyk / pct 137)"
  tar -C dist -cf - . | ssh slachtedyk 'pct exec 137 -- /run/current-system/sw/bin/bash -lc "tar --no-same-owner -C /var/www/patrick -xf -"'

  echo "== inzicht-server uploaden (via slachtedyk / pct 137)"
  remote=/tmp/hendriks-inzicht.new
  scp -q "$BIN" "slachtedyk:$remote"
  ssh slachtedyk "set -e
    pct exec 137 -- /run/current-system/sw/bin/bash -lc 'install -d -m 0755 /usr/local/bin'
    pct push 137 '$remote' /usr/local/bin/hendriks-inzicht.new
    rm -f '$remote'
    pct exec 137 -- /run/current-system/sw/bin/bash -lc 'set -e; chmod 0755 /usr/local/bin/hendriks-inzicht.new; mv -f /usr/local/bin/hendriks-inzicht.new /usr/local/bin/hendriks-inzicht; systemctl restart hendriks-inzicht; sleep 1; systemctl is-active --quiet hendriks-inzicht'"
fi
echo "== klaar: https://hendriks.pm (dashboard: https://hendriks.pm/inzicht/)"
