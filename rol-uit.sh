#!/usr/bin/env bash
# Bouwt de site en zet hem live (hendriks.pm / patrick.barfu.nl).
# Let op: dienst.sh werkt vanuit zijn eigen repo, dus altijd een absoluut pad naar dist/ meegeven.
set -euo pipefail
cd "$(dirname "$0")"
./bouw.sh
~/p2000coremp135/scripts/dienst.sh upload patrick "$PWD/dist"
