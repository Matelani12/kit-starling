#!/usr/bin/env python3
"""codigo.py CARPETA STARLING: añade código Rust a un mod convertido, para los comportamientos que ya
sabemos hacer (comportamientos/*.rs). Si no reconoce ninguno, el mod se queda sin código. Pasarlo después
de propios.py y antes de materiales.py.

Puerta doble: bloque con `facing`, `hinge`, `open` y una propiedad de parte con justo `bottom` y `top`.
Valla apilable: valla cuya única propiedad propia es la de parte (`bottom`, `top` y quizá `middle`).
Puerta enrollable: `facing`, `open` y una parte con justo `middle` y `top`.
Cambia con herramienta: su clase cambia una propiedad de sí o no al tocarlo con cierta herramienta.
Puerta con sonido: puerta de Minecraft cuya clase toca un sonido del mod."""
import json, pathlib, re, shutil, subprocess, sys

raiz, st = map(pathlib.Path, sys.argv[1:3]); aqui = pathlib.Path(__file__).resolve().parent
man = raiz/"sunrise-mod.toml"; t = man.read_text(encoding="utf-8")
yo = re.search(r'^id\s*=\s*"([^"]+)"', t, re.M)[1]; version = re.search(r'^version\s*=\s*"([^"]+)"', t, re.M)[1]
usos = {k: [] for k in ("PuertaDoble", "VallaApilable", "PuertaEnrollable", "PuertaConSonido", "CambiaConHerramienta")}
altas = raiz.parent/"altas.json"; altas = json.loads(altas.read_text()) if altas.is_file() else {}   # de propios.py
for ns in sorted((raiz/"data").iterdir()):
    base = ns/"sunrise/block"
    for p in sorted(base.rglob("*.json")):
        d = json.loads(p.read_text()); v = {k: set(x.get("values", ())) for k, x in d.get("state_properties", {}).items()}
        i = f"{ns.name}:{p.relative_to(base).with_suffix('').as_posix()}"
        suena = altas.get(i.split(":")[1], {}).get("sonido")
        if suena and re.search(r"_door$", d["template"]) and d["template"] != "minecraft:iron_door":
            usos["PuertaConSonido"].append((i, f"sonido: {json.dumps(suena)}"))
        h = altas.get(i.split(":")[1], {}).get("herramienta")
        if h and h["propiedad"] in v and not v[h["propiedad"]]:
            usos["CambiaConHerramienta"].append((i, ", ".join(f"{k}: {json.dumps(x)}" for k, x in h.items())))
        rollo = [k for k, x in v.items() if x == {"middle", "top"}]
        if d["template"] == "minecraft:oak_fence_gate" and len(v) == 1 and rollo:
            d["template"] = "minecraft:white_glazed_terracotta"
            d["state_properties"] |= {"open": {"type": "boolean"}, "powered": {"type": "boolean"}}; d["default_state"] |= {"open": "false", "powered": "false"}
            p.write_text(json.dumps(d, indent=1) + "\n")
            usos["PuertaEnrollable"].append((i, f'aire, id: {json.dumps(i)}, parte: {json.dumps(rollo[0])}, sonido: {json.dumps(suena or "minecraft:block.iron_door.open")}'))
            # El original suelta el objeto por código, solo al romper la de arriba.
            botin = ns/f"loot_table/blocks/{i.split(':')[1]}.json"
            if not botin.exists():
                botin.parent.mkdir(parents=True, exist_ok=True)
                # Formato de 26.3: con el viejo (`conditions`) el juego no se queja, pero suelta siempre.
                botin.write_text(json.dumps({"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": i,
                    "condition": {"type": "minecraft:match_block", "blocks": i, "state": {rollo[0]: "top"}}}]}]}, indent=1) + "\n")
            continue
        parte = [k for k, x in v.items() if {"bottom", "top"} <= x <= {"bottom", "middle", "top"}]
        if len(parte) != 1: continue
        medio = "middle" in v[parte[0]]
        if d["template"] == "minecraft:oak_fence_gate" and v.get("hinge") == {"left", "right"} and not medio:
            # Todo lo hace el código: una base sin reglas propias, que además no se abre con redstone.
            d["template"] = "minecraft:white_glazed_terracotta"
            d["state_properties"] |= {"open": {"type": "boolean"}}; d["default_state"]["open"] = "false"
            d["properties"] |= {"push_reaction": "POPPED"}
            p.write_text(json.dumps(d, indent=1) + "\n"); usos["PuertaDoble"].append((i, f"id: {json.dumps(i)}, parte: {json.dumps(parte[0])}"))
        elif d["template"] == "minecraft:oak_fence" and len(v) == 1:
            usos["VallaApilable"].append((i, f"parte: {json.dumps(parte[0])}, medio: {str(medio).lower()}"))
usos = {k: x for k, x in usos.items() if x}; SIN_BLOQUE = {"CambiaConHerramienta"}
if not usos: print("sin comportamientos conocidos"); sys.exit()

(raiz/"src").mkdir()
modulo = {k: re.sub(r"(?<!^)(?=[A-Z])", "_", k).lower() for k in usos}
for m in modulo.values(): shutil.copy(aqui/f"comportamientos/{m}.rs", raiz/"src")
mods = "\n".join(f"mod {m};" for m in modulo.values()); trae = "\n".join(f"use {m}::{k};" for k, m in modulo.items())
partes = "\n".join(f"        let bloque = r.block_key({json.dumps(i)});\n        r.block_part(bloque, {k} {{ {"" if k in SIN_BLOQUE else "bloque, "}{c} }});" for k, x in usos.items() for i, c in x)
aire = '        let aire = r.block_key("minecraft:air");\n' if "PuertaEnrollable" in usos else ""
(raiz/"src/lib.rs").write_text(f'''//! Generado por codigo.py: une cada bloque convertido con su comportamiento.
{mods}
use mod_api::{{Hooks, Registrar, RegistrationContext}};
{trae}

#[derive(Default)]
struct Convertido;

#[mod_api::sunrise_mod]
impl Hooks for Convertido {{
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {{
{aire}{partes}
    }}
}}
''', encoding="utf-8")
semver = ".".join((re.findall(r"\d+", version) + ["0", "0"])[:3])
(raiz/"Cargo.toml").write_text(f'''[package]
name = "mod-{yo}"
version = "{semver}"
edition = "2024"

[dependencies]
sunrise-mod-api = {{ path = ".sunrise/sdk/api/crates/sunrise-mod-api" }}
''')
rev = subprocess.check_output(["git", "-C", st, "rev-parse", "HEAD"], text=True).strip()
t = re.sub(r'^api\s*=.*\n', "", t, flags=re.M)
man.write_text(t.rstrip() + f'\n\n[native]\ngame = "26.3"\nsunrise = "{rev}"\n', encoding="utf-8")
print("comportamientos:", {k: len(x) for k, x in usos.items()})
