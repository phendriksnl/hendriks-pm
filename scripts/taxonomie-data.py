#!/usr/bin/env python3
"""Maakt web/js/taxonomie-data.js voor /lab/taxonomie/: een publieke deelboom van de airsoft kennis- en ideeënboom.

    python3 scripts/taxonomie-data.py [pad naar airsoft-monorepo]   # standaard ~/projecten/airsoft

Neemt alleen takken over die openbaar mogen (SkirmTAK is open source, plus de algemene takken over de hobby en
radio), met uitleg en alleen publieke doc-links (SkirmTAK op GitHub, open webpagina's), zonder branches of interne adressen. Faalt als er toch iets intern-achtigs in de tekst staat.
Het resultaat wordt ingecheckt, zodat de site zonder de monorepo bouwt.
"""
import importlib.util
import json
import os
import re
import sys

MONO = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/projecten/airsoft"))
UIT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web", "js", "taxonomie-data.js")
PUBLIEK = {"st": "SkirmTAK", "hb": "Airsoft-hobby & speeldag", "rp": "Radio's & protocollen"}
LEK = re.compile(r"10\.\d+\.\d+|\bCT ?\d{3}\b|barfu\.nl|veldlab\.|beta\.|app\.pewpatrol|@[\w-]{3,}|geheim|wachtwoord\s*[:=]|"
                 r"/home/|Lutjebroek|Blood ?Bounds|\bIan\b", re.I)


def laad():
    spec = importlib.util.spec_from_file_location("it", os.path.join(MONO, "skirmtak", "scripts", "idea-tree.py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    data = m.laad(os.path.join(MONO, "veldlab", "boom", "bron.json"))
    sys.path.insert(0, os.path.join(MONO, "veldlab"))
    import uitleg   # uitleg + doc-links per knoop; publiek=True laat wiki- en privé-repoverwijzingen weg
    return uitleg.verrijk(data, publiek=True)


def main():
    data = laad()
    takken = [t for t in data["takken"] if t["id"] in PUBLIEK]
    ids = set()

    def verzamel(k):
        ids.add(k["id"])
        for c in k.get("kinderen", []):
            verzamel(c)
    for t in takken:
        verzamel(t)

    fout = []

    def schoon(k):
        uit = {"id": k["id"], "t": k["titel"], "s": k.get("status", "idee")}
        if k.get("uitleg") or k.get("tekst"):
            uit["x"] = k.get("uitleg") or k["tekst"]
        docs = [[d["titel"], d["url"]] for d in k.get("docs", []) if d["url"].startswith("https://") and ".barfu.nl" not in d["url"]]
        for titel, url in docs:
            if LEK.search(titel) or LEK.search(url.replace("https://", "")):
                fout.append(f'{k["id"]}: {titel} {url}')
        if docs:
            uit["d"] = docs
        if k.get("soort") == "keuze":
            uit["keuze"] = 1
        v = [x for x in k.get("vereist", []) if x in ids]
        if v:
            uit["v"] = v
        for veld in ("t", "x"):
            if veld in uit and LEK.search(uit[veld]):
                fout.append(f'{k["id"]}: {uit[veld]}')
        if k.get("kinderen"):
            uit["k"] = [schoon(c) for c in k["kinderen"]]
        return uit

    boom = {"id": "airsoft", "t": "Airsoft", "s": "bezig",
            "k": [dict(schoon(t), t=PUBLIEK[t["id"]]) for t in takken]}
    if fout:
        sys.exit("lekcontrole faalt:\n  " + "\n  ".join(fout))
    tekst = ("// Gegenereerd door scripts/taxonomie-data.py uit de airsoft kennis- en ideeënboom (publieke takken).\n"
             "// Niet met de hand bewerken.\nexport default " + json.dumps(boom, ensure_ascii=False, separators=(",", ":")) + ";\n")
    open(UIT, "w", encoding="utf-8").write(tekst)
    print(f"{len(ids)} knopen → {os.path.relpath(UIT)}", file=sys.stderr)


if __name__ == "__main__":
    main()
