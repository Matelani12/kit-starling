#!/usr/bin/env python3
"""Rehace puente/src/auto/comunes.json: las etiquetas comunes que Starling lleva en su código, sin archivo.
Uso: comunes.py CARPETA_DE_STARLING. Repetir al cambiar de versión del juego."""
import json, sys
from pathlib import Path
CARPETAS = "ingots nuggets gems dusts plates rods raw_materials storage_blocks ores".split()
d = json.loads((Path(sys.argv[1]) / "crates/sunrise-world/data/convention_tags.json").read_text())
sale = {}
for r in d["registries"]:
    if r["registry"] in ("item", "block"):
        sale[r["registry"]] = {t["id"]: t["values"] for t in r["tags"] if t["id"].startswith("c:") and t["id"][2:].split("/")[0] in CARPETAS}
destino = Path(__file__).resolve().parent.parent / "puente/src/auto/comunes.json"
destino.write_text(json.dumps(sale, indent=0, ensure_ascii=False, sort_keys=True) + "\n")
print({k: len(v) for k, v in sale.items()})
