#!/usr/bin/env python3
"""codigo.py CARPETA STARLING: añade código Rust a un mod convertido, para los comportamientos que ya
sabemos hacer (comportamientos/*.rs). Si no reconoce ninguno, el mod se queda sin código. Pasarlo después
de propios.py y antes de materiales.py.

Puerta doble: bloque con `facing`, `hinge`, `open` y una propiedad de parte con justo `bottom` y `top`."""
import json, pathlib, re, shutil, subprocess, sys

raiz, st = map(pathlib.Path, sys.argv[1:3]); aqui = pathlib.Path(__file__).resolve().parent
man = raiz/"sunrise-mod.toml"; t = man.read_text(encoding="utf-8")
yo = re.search(r'^id\s*=\s*"([^"]+)"', t, re.M)[1]; version = re.search(r'^version\s*=\s*"([^"]+)"', t, re.M)[1]
puertas = []
for ns in sorted((raiz/"data").iterdir()):
    base = ns/"sunrise/block"
    for p in sorted(base.rglob("*.json")):
        d = json.loads(p.read_text()); v = {k: set(x.get("values", ())) for k, x in d.get("state_properties", {}).items()}
        parte = [k for k, x in v.items() if x == {"bottom", "top"}]
        if d["template"] != "minecraft:oak_fence_gate" or v.get("hinge") != {"left", "right"} or len(parte) != 1: continue
        # Todo lo hace el código: una base sin reglas propias, que además no se abre con redstone.
        d["template"] = "minecraft:white_glazed_terracotta"
        d["state_properties"] |= {"open": {"type": "boolean"}}; d["default_state"]["open"] = "false"
        d["properties"] |= {"push_reaction": "POPPED"}
        p.write_text(json.dumps(d, indent=1) + "\n"); puertas.append((f"{ns.name}:{p.relative_to(base).with_suffix('').as_posix()}", parte[0]))
if not puertas: print("sin comportamientos conocidos"); sys.exit()

(raiz/"src").mkdir(); shutil.copy(aqui/"comportamientos/puerta_doble.rs", raiz/"src")
lista = "\n".join(f"    ({json.dumps(i)}, {json.dumps(k)})," for i, k in puertas)
(raiz/"src/lib.rs").write_text(f'''//! Generado por codigo.py: une cada bloque convertido con su comportamiento.
mod puerta_doble;
use mod_api::{{Hooks, Registrar, RegistrationContext}};
use puerta_doble::PuertaDoble;

const PUERTAS: &[(&str, &str)] = &[
{lista}
];

#[derive(Default)]
struct Convertido;

#[mod_api::sunrise_mod]
impl Hooks for Convertido {{
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {{
        for &(id, parte) in PUERTAS {{
            let bloque = r.block_key(id);
            r.block_part(bloque, PuertaDoble {{ bloque, id, parte }});
        }}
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
print(f"puerta doble: {len(puertas)} bloques")
