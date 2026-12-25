#!/usr/bin/env bash
# Bouwt de site én de inzicht-server (x86_64-musl) en zet ze live op hendriks.pm / patrick.barfu.nl.
# Twee routes: direct via SSH naar de container (als die bereikbaar is), anders via de Proxmox-host met `pct`.
# Doelen en paden komen uit de omgeving of uit een lokaal, niet-getrackt bestand (zie deploy.env.example):
#   ${XDG_CONFIG_HOME:-$HOME/.config}/hendriks-pm/deploy.env
set -euo pipefail
cd "$(dirname "$0")"

conf="${XDG_CONFIG_HOME:-$HOME/.config}/hendriks-pm/deploy.env"
# shellcheck source=/dev/null
[ -f "$conf" ] && . "$conf"

ontbreekt=()
for v in HPM_DOEL HPM_DIENST_SH HPM_DIENST HPM_PROXMOX HPM_CTID; do
  [ -n "${!v:-}" ] || ontbreekt+=("$v")
done
if [ ${#ontbreekt[@]} -gt 0 ]; then
  echo "rol-uit.sh: niet ingesteld: ${ontbreekt[*]}" >&2
  echo "Zet ze in de omgeving of in $conf (voorbeeld: deploy.env.example)." >&2
  exit 1
fi

./bouw.sh

BIN=target/x86_64-unknown-linux-musl/release/inzicht
echo "== inzicht-server bouwen (musl)"
cargo zigbuild --release -p inzicht --target x86_64-unknown-linux-musl
[ -x "$BIN" ] || { echo "binary niet gevonden: $BIN" >&2; exit 1; }

if ssh -o BatchMode=yes -o ConnectTimeout=3 "$HPM_DOEL" true 2>/dev/null; then
  echo "== statische site uploaden (dienst-route)"
  "$HPM_DIENST_SH" upload "$HPM_DIENST" "$PWD/dist"

  echo "== inzicht-server uploaden"
  ssh "$HPM_DOEL" 'install -d -m 0755 /usr/local/bin'
  scp -q "$BIN" "$HPM_DOEL:/usr/local/bin/hendriks-inzicht.new"
  ssh "$HPM_DOEL" 'set -e
    chmod 0755 /usr/local/bin/hendriks-inzicht.new
    mv -f /usr/local/bin/hendriks-inzicht.new /usr/local/bin/hendriks-inzicht
    systemctl restart hendriks-inzicht
    sleep 1
    systemctl is-active --quiet hendriks-inzicht'
else
  echo "== statische site uploaden (via de Proxmox-host)"
  # shellcheck disable=SC2029 # CT-nummer en dienstnaam horen client-side ingevuld te worden
  tar -C dist -cf - . | ssh "$HPM_PROXMOX" "pct exec $HPM_CTID -- /run/current-system/sw/bin/bash -lc \"tar --no-same-owner -C /var/www/$HPM_DIENST -xf -\""

  echo "== inzicht-server uploaden (via de Proxmox-host)"
  remote=/tmp/hendriks-inzicht.new
  scp -q "$BIN" "$HPM_PROXMOX:$remote"
  # shellcheck disable=SC2029
  ssh "$HPM_PROXMOX" "set -e
    pct exec $HPM_CTID -- /run/current-system/sw/bin/bash -lc 'install -d -m 0755 /usr/local/bin'
    pct push $HPM_CTID '$remote' /usr/local/bin/hendriks-inzicht.new
    rm -f '$remote'
    pct exec $HPM_CTID -- /run/current-system/sw/bin/bash -lc 'set -e; chmod 0755 /usr/local/bin/hendriks-inzicht.new; mv -f /usr/local/bin/hendriks-inzicht.new /usr/local/bin/hendriks-inzicht; systemctl restart hendriks-inzicht; sleep 1; systemctl is-active --quiet hendriks-inzicht'"
fi
echo "== klaar: https://hendriks.pm (dashboard: https://hendriks.pm/inzicht/)"
