#!/usr/bin/env python3
"""codigo.py CARPETA STARLING: añade código Rust a un mod convertido, para los comportamientos que ya
sabemos hacer (comportamientos/*.rs). Si no reconoce ninguno, el mod se queda sin código. Pasarlo después
de propios.py y antes de materiales.py.

Puerta doble: bloque con `facing`, `hinge`, `open` y una propiedad de parte con justo `bottom` y `top`.
Valla apilable: valla cuya única propiedad propia es la de parte (`bottom`, `top` y quizá `middle`).
Puerta enrollable: `facing`, `open` y una parte con justo `middle` y `top`.
Cambia con herramienta: su clase cambia una propiedad de sí o no al tocarlo con cierta herramienta.
Las demás (Dana, Enciende, CambiaDibujo, MeteObjeto, Rellena) las reconoce reconocer.py en el código del mod.
Puerta con sonido: puerta de Minecraft cuya clase toca un sonido del mod."""
import json, pathlib, re, shutil, subprocess, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from ambiente import modulo as modulo_ambiente

raiz, st = map(pathlib.Path, sys.argv[1:3]); aqui = pathlib.Path(__file__).resolve().parent
man = raiz/"sunrise-mod.toml"; t = man.read_text(encoding="utf-8")
yo = re.search(r'^id\s*=\s*"([^"]+)"', t, re.M)[1]; version = re.search(r'^version\s*=\s*"([^"]+)"', t, re.M)[1]
usos = {k: [] for k in ("PuertaDoble", "VallaApilable", "PuertaEnrollable", "PuertaConSonido", "CambiaConHerramienta",
    "Persiana", "Guarda", "Dana", "Enciende", "CambiaDibujo", "MeteObjeto", "Rellena")}
R = lambda x: json.dumps(x, ensure_ascii=False)   # texto o número tal como se escribe en Rust
hechos_mc = json.loads((st/".local/sunrise-client/26.3/facts.json").read_text())
def suyas(plantilla):   # propiedades que el bloque de Minecraft de base ya trae: declararlas otra vez cierra el juego
    n = hechos_mc["defaults"].get(plantilla); return hechos_mc["states"][n][4].get("properties", {}) if n is not None else {}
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
        # Lo que reconocer.py ha visto en su clase, y la luz de cada estado.
        a = altas.get(i.split(":")[1], {}); q = a.get("piezas") or {}; s = d.setdefault("state_properties", {}); antes = json.dumps(d)
        def hace_falta(n, tope=None):   # propiedades que solo usa el código: no salen en los dibujos
            if n in s or n in suyas(d["template"]): return
            s[n] = {"type": "boolean"} if tope is None else {"type": "enum", "values": [str(x) for x in range(tope + 1)]}
            d.setdefault("default_state", {})[n] = "false" if tope is None else "0"
        if "Dana" in q: usos["Dana"].append((i, f"tipo: {R(q['Dana']['tipo'])}, cantidad: {float(q['Dana']['cantidad'])}"))
        if x := q.get("Enciende"):
            hace_falta(x["propiedad"])
            # La lámpara de redstone de Minecraft ya sigue a la corriente ella sola.
            x["redstone"] = x["redstone"] and d["template"] != "minecraft:redstone_lamp"
            if x["redstone"]: hace_falta(x.get("testigo", "powered"))
            mechero = 'Some(r.item_key("minecraft:flint_and_steel"))' if x["mechero"] else "None"
            usos["Enciende"].append((i, f"propiedad: {R(x['propiedad'])}, mano: {R(x['mano'])}, mechero: {mechero}, redstone: {R(x['redstone'])}, testigo: {R(x.get('testigo', 'powered'))}, "
                f"si: ({R(x['son_si'])}, {x['tono_si']}), no: ({R(x['son_no'])}, {x['tono_no']}), volumen: {x['volumen']}"))
        if (x := q.get("CambiaDibujo")) and x["tope"]:
            hace_falta(x["propiedad"], x["tope"])
            usos["CambiaDibujo"].append((i, f"propiedad: {R(x['propiedad'])}, tope: {x['tope']}, agachado: {R(x['agachado'])}, sonido: {R(x['sonido'])}"))
        if (x := q.get("MeteObjeto")) and x["propiedad"] in v:
            if x["crece"]: hace_falta(x["crece"])
            o = ", ".join(f"r.item_key({R(k)})" for k in x["objetos"][:len(v[x["propiedad"]])])
            usos["MeteObjeto"].append((i, f"propiedad: {R(x['propiedad'])}, objetos: vec![{o}], crece: {R(x['crece'])}, polvo: r.item_key(\"minecraft:bone_meal\"), "
                f"tijeras: r.item_key(\"minecraft:shears\"), pone: {R(x['pone'])}, quita: {R(x['quita'])}"))
        if x := q.get("Persiana"):
            d["template"] = "minecraft:white_glazed_terracotta"; d.setdefault("properties", {}).setdefault("push_reaction", "PUSH_PULL"); hace_falta("open"); hace_falta("powered")
            usos["Persiana"].append((i, f"oculta: {R(x['oculta'])}, radio: {x['radio']}, abre: {R(x['abre'])}, cierra: {R(x['cierra'])}"))
        if x := q.get("Guarda"):   # base sin reglas propias, que mira al jugador: los huecos y la tapa los pone la pieza
            if d["template"] == "minecraft:oak_fence_gate": d["template"] = "minecraft:white_glazed_terracotta"; d.setdefault("properties", {})["occludes"] = False
            d.setdefault("properties", {})["push_reaction"] = "IMMOVEABLE"   # los pistones no mueven lo que guarda cosas
            if x["abierto"]: hace_falta(x["abierto"])
            usos["Guarda"].append((i, x))
        if x := q.get("Rellena"):
            hace_falta(x["propiedad"], x["tope"])
            usos["Rellena"].append((i, f"propiedad: {R(x['propiedad'])}, objeto: r.item_key({R(x['objeto'])}), paso: {x['paso']}, tope: {x['tope']}, pone: {R(x['pone'])}, quita: {R(x['quita'])}"))
        if (x := a.get("luz")) and any(x["valores"].values()):
            if x["propiedad"] not in s: hace_falta(x["propiedad"], None if "true" in x["valores"] else len(x["valores"]) - 1)
            d["state_light"] = {"properties": [x["propiedad"]], "values": {k: n for k, n in x["valores"].items() if n}, "default": 0}
        for k, x in (a.get("defecto") or {}).items():
            if k in s and k in d.get("default_state", {}) and (s[k]["type"] == "boolean" or x in s[k].get("values", ())): d["default_state"][k] = x
        if not s: d.pop("state_properties")
        repetidas = set(d.get("state_properties", {})) & set(suyas(d["template"]))   # por si acaso, y lo que cambie de plantilla
        for k in repetidas: d["state_properties"].pop(k)
        if json.dumps(d) != antes: p.write_text(json.dumps(d, indent=1) + "\n")
        v = {k: set(x.get("values", ())) for k, x in d.get("state_properties", {}).items()}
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
hechos = raiz.parent/"ambientes.json"; hechos = json.loads(hechos.read_text()) if hechos.is_file() else {}   # partículas de ambiente
texto_ambiente, pieza_ambiente = modulo_ambiente(hechos) if hechos else ("", {})
for n, a in altas.items():
    if a["clase"] in hechos and (c := next((f"{q.parent.parent.parent.name}:{n}" for q in (raiz/"data").glob(f"*/sunrise/block/{n}.json")), None)):
        usos.setdefault(pieza_ambiente[a["clase"]], []).append((c, "particulas: vec![" + ", ".join(f"r.particle_key({R(x)})" for x in hechos[a["clase"]][2]) + "]"))
trad = raiz.parent/"traducido.json"; trad = json.loads(trad.read_text()) if trad.is_file() else {}   # de traduce.py
grupos = {}   # un tipo de bloque con datos por cada clase del mod
for i, x in usos.pop("Guarda"): grupos.setdefault((i.split(":")[0], x["tipo"], x["huecos"], x["abierto"], x["abre"], x["cierra"], x["boca"]), []).append(i)
maquinas = raiz.parent/"maquinas.json"; maquinas = json.loads(maquinas.read_text()) if maquinas.is_file() else []   # de maquinas.py
for m in maquinas:
    ns, n = m["bloque"].split(":"); p = raiz/f"data/{ns}/sunrise/block/{n}.json"; d = json.loads(p.read_text())
    d.setdefault("properties", {}).update(push_reaction="IMMOVEABLE"); p.write_text(json.dumps(d, indent=1) + "\n")
    if m["corriente"]:
        q = R(m["corriente"]); usos["Enciende"].append((m["bloque"], f'propiedad: {q}, mano: false, mechero: None, redstone: true, testigo: {q}, si: ("", 1.0), no: ("", 1.0), volumen: 0.0'))
macetas = raiz.parent/"macetas.json"; macetas = json.loads(macetas.read_text()) if macetas.is_file() else []   # de macetas.py
arcos = raiz.parent/"arcos.json"; arcos = json.loads(arcos.read_text()) if arcos.is_file() else {"flechas": []}   # de traduce.py
piezas = [json.loads(p.read_text()) for p in sorted((raiz.parent/"piezas").glob("*.json"))]   # de cubos.py, tijeras.py, placas.py… (ver CONVERTIDOR.md)
usos = {k: x for k, x in usos.items() if x}; SIN_BLOQUE = {"CambiaConHerramienta", "Dana", "Enciende", "CambiaDibujo", "MeteObjeto", "Rellena"} | set(pieza_ambiente.values())
aldeas = raiz.parent/"aldeas.json"; oficios = json.loads(aldeas.read_text())["oficios"] if aldeas.is_file() else []
if not usos and not oficios and not grupos and not maquinas and not macetas and not arcos["flechas"] and not trad.get("poner") and not piezas: print("sin comportamientos conocidos"); sys.exit()

(raiz/"src").mkdir()
modulo = {k: "ambiente" if k in pieza_ambiente.values() else re.sub(r"(?<!^)(?=[A-Z])", "_", k).lower() for k in usos}
if "ambiente" in modulo.values(): (raiz/"src/ambiente.rs").write_text(texto_ambiente, encoding="utf-8")
for m in set(modulo.values()) - {"ambiente"}: shutil.copy(aqui/f"comportamientos/{m}.rs", raiz/"src")
mods = "\n".join(f"mod {m};" for m in dict.fromkeys(modulo.values())); trae = "\n".join(f"use {m}::{k};" for k, m in modulo.items())
partes = "\n".join(f"        let bloque = r.block_key({json.dumps(i)});\n        let pieza = {k} {{ {"" if k in SIN_BLOQUE else "bloque, "}{c} }};\n        r.block_part(bloque, pieza);" for k, x in usos.items() for i, c in x)
guardan = ""
if grupos:
    shutil.copy(aqui/"comportamientos/guarda.rs", raiz/"src"); mods += "\nmod guarda;"; trae += "\nuse guarda::Guarda;"
    partes += "\n        guarda::registrar(r, GUARDAN);"
    guardan = "\nstatic GUARDAN: &[Guarda] = &[\n" + "".join(f"    Guarda {{ tipo: {R(ns + ':' + t)}, bloques: &[{', '.join(map(R, b))}], huecos: {n}, abierto: {R(ab)}, abre: {R(si)}, cierra: {R(no)}, boca: {R(bo)} }},\n" for (ns, t, n, ab, si, no, bo), b in grupos.items()) + "];\n"
if trad.get("poner"):
    (raiz/"src/traducido.rs").write_text(trad["codigo"], encoding="utf-8"); mods += "\nmod traducido;"; partes += "\n" + "\n".join(trad["poner"])
for x in piezas:
    for f, texto in x.get("archivos", {}).items(): (raiz/"src"/f).write_text(texto, encoding="utf-8")
for x in piezas: shutil.copy(aqui/f"comportamientos/{x['modulo']}.rs", raiz/"src"); mods += f"\nmod {x['modulo']};"; partes += "\n" + x["partes"]
if arcos["flechas"]:
    shutil.copy(aqui/"comportamientos/flecha.rs", raiz/"src"); mods += "\nmod flecha;"; trae += "\nuse flecha::{Arco, Flecha};"; ns = arcos["flechas"][0]["id"].split(":")[0]
    partes += "\n        let flechas = vec![\n" + "".join(f"            Flecha {{ id: {R(x['id'])}, objeto: {R(x['objeto'])}, ancho: {float(x['ancho'])}, alto: {float(x['alto'])}, al_dar: {'Some(Box::new(' + x['al_dar'] + '))' if x['al_dar'] else 'None'} }},\n" for x in arcos["flechas"]) + f"        ];\n        let datos = flecha::registrar(r, {R(ns + ':flecha')}, flechas);"
    for x in arcos["arcos"]: partes += f"""
        if let Some(datos) = &datos {{
            let balas = vec![{", ".join(f"r.item_key({R(y)})" for y in x["balas"])}];
            let cual = r.item_key({R(x["objeto"])});
            r.item_part(cual, Arco {{ balas, flecha: {R(x["flecha"])}, fuerza: {x["fuerza"]}, desvio: {x["desvio"]}, datos: datos.clone() }});
        }}"""
if macetas:
    shutil.copy(aqui/"comportamientos/macetero.rs", raiz/"src"); mods += "\nmod macetero;"; trae += "\nuse macetero::Macetero;"
    partes += "\n        macetero::registrar(r, MACETEROS);"; L = lambda xs: "&[" + ", ".join(xs) + "]"
    guardan += "\nstatic MACETEROS: &[Macetero] = &[\n" + "".join(f"""    Macetero {{
        bloque: {R(m["bloque"])}, cuantas: {R(m["cuantas"])}, disposicion: {R(m["disposicion"])}, agachado: {R(bool(m["variante"]))}, otra: {R(m["otra"])},
        etiquetas: {L(map(R, m["etiquetas"]))},
        plantas: {L(map(R, m["plantas"]))},
        tallas: {L(f"({R(k)}, {float(v)})" for k, v in m["tallas"].items())},
        sitios: {L(L(repr(list(map(float, s))) for s in y) for y in m["sitios"])},
        escala: {m["escala"]}, cerca: {m["cerca"]}, giros: {list(map(float, m["giros"]))},
    }},
""" for m in macetas) + "];\n"
if maquinas:
    shutil.copy(aqui/"comportamientos/maquina.rs", raiz/"src"); mods += "\nmod maquina;"; trae += "\nuse maquina::{Barra, Boton, Deposito, Lado, Maquina, Pintura, Receta};"
    partes += "\n        maquina::registrar(r, MAQUINAS);"
    F = lambda x: repr(float(x)); L = lambda xs: "[" + ", ".join(xs) + "]"; C = lambda x: f"0x{int(x) & 0xFFFFFFFF:08X}"; TX = lambda xs: "&" + L(map(R, xs or []))
    ORDEN = ["start", "pause", "resume", "stop"]; UNIDAD = {"energia": "J", "agua": "mB"}
    def una(m):
        v = m["ventana"]; ds = m["depositos"]; cual = {"initialProgress": 0} | {d["campo"]: i + 1 for i, d in enumerate(ds)}
        barras = [b | {"de": cual[b["campo"]]} for b in v["barras"] if b["campo"] in cual]
        for t in v["tanques"]:   # el agua sin dibujo: Starling no lo deja en ventanas, así que va su color
            if "agua" in cual: barras.append({"de": cual["agua"], "caja": t["caja"], "tope": t["tope"], "lado": "arriba", "sube": False, "dibujo": None, "de_color": [0xFF3F76E4, 0xFF3F76E4]})
        def pinta(b): return f"Pintura::Dibujo({R(b['dibujo'])}, {F(b['de_uv'][0])}, {F(b['de_uv'][1])})" if b["dibujo"] else f"Pintura::Degradado({C(b['de_color'][0])}, {C(b['de_color'][1])})"
        return f"""    Maquina {{
        bloque: {R(m["bloque"])}, dura: {m["dura"]}, entra: &{m["entra"]}, sale: {m["sale"]},
        recetas: &[
""" + "".join(f"            Receta {{ entra: &{L(TX(x) for x in r['entra'])}, sale: {R(r['sale'])}, cuantos: {r['cuantos']} }},\n" for r in m["recetas"]) + "        ],\n        depositos: &[\n" + "".join(
        f"            Deposito {{ hueco: {d['hueco']}, da: &{L(f'({R(i)}, {n})' for i, n in d['da'])}, con_corriente: {d['con_corriente']}, tope: {d['tope']}, minimo: {d['minimo']}, gasta: {d['gasta']}, gasta_corriente: {d['gasta_corriente']}, cada: {d['cada']}, "
        f"paso: {d['paso']}, exacto: {R(d['exacto'])}, deja: {R(d['deja'])}, trabajando: {R(d['trabajando'])}, redstone: {R(d['campo'] == 'redstone')}, unidad: {R(UNIDAD.get(d['campo'], 'Particles'))}, parte: {d.get('parte', 1)} }},\n" for d in ds) + f"""        ],
        propiedad: {R(m["propiedad"] or "")}, vacio: {R(m["vacio"] or "")}, valores: &{L(f"({R(i)}, {R(x)})" for i, x in m["valores"].items())},
        medida: [{F(v["ancho"])}, {F(v["alto"])}], fondo: {R(v["fondo"])}, titulo: [{F((v["titulo"] or [8, 6])[0])}, {F((v["titulo"] or [8, 6])[1])}], grande: {R(v["grande"])}, giro: {1 if m["giro"] else 0},
        huecos: &{L(f"({L(map(F, h['en']))}, {TX(h['deja'])})" for h in v["huecos"])},
        jugador: &{L(L(map(F, h["en"])) for h in v["jugador"])},
        barras: &[
""" + "".join(f"            Barra {{ de: {b['de']}, caja: {L(map(F, b['caja']))}, tope: {b['tope']}, lado: Lado::{b['lado'].capitalize()}, sube: {R(b['sube'])}, pintura: {pinta(b)} }},\n" for b in barras) + "        ],\n        botones: &[\n" + "".join(
        f"            Boton {{ caja: {L(map(F, b['en']))}, dibujo: {R(b['dibujo'])}, accion: {ORDEN.index(b['accion'])}, ayuda: {R(b['ayuda'])} }},\n" for b in v["botones"] if b["accion"] in ORDEN) + f"""        ],
        encima: &{L(f"({e[0]}, {L(map(F, e[1:4]))}, {F(e[4])})" for e in m["encima"])},
    }},
"""
    guardan += "\nstatic MAQUINAS: &[Maquina] = &[\n" + "".join(map(una, maquinas)) + "];\n"
aire = '        let aire = r.block_key("minecraft:air");\n' if "PuertaEnrollable" in usos else ""
# Sin sonido de trabajo a propósito: Starling busca ese sonido en los archivos de Minecraft y, si el jugador no los tiene
# descargados, no abre el mundo (UnknownSound). informe.py avisa.
ID = lambda x: f"id({R(x)})"
altas_oficios = "".join(f"""
        event.professions.register(ProfessionDefinition {{
            key: ProfessionKey({ID(o["oficio"])}),
            workstations: vec![ProfessionWorkstation {{ poi: PoiKey({ID(o["poi"])}), block: {ID(o["bloque"])}, properties: vec![] }}],
            held_poi: vec![PoiKey({ID(o["poi"])})],
            acquirable_poi: vec![PoiKey({ID(o["poi"])})],
            requested_items: vec![],
            secondary_blocks: vec![],
            work_sound: None,
            trades: vec![{", ".join(f"({n}, TradeSetKey({ID(k)}))" for n, k in o["tratos"])}],
        }});""" for o in oficios)
gancho = f"""
    fn register_villager_professions(&self, _: &RegistrationContext, event: &mut RegisterVillagerProfessionsEvent<'_>) {{
        let id = |x: &str| Identifier::parse(x).expect("nombre válido");{altas_oficios}
    }}
""" if oficios else ""
if grupos: gancho += """
    fn mod_container_viewers(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::ModContainerViewersEvent<'_>) {
        guarda::miran(host, event);
    }
"""
if trad.get("choca"): gancho += """
    fn projectile_impact(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::ProjectileImpactEvent<'_>) -> mod_api::Flow {
        traducido::choca(host, event);
        mod_api::Flow::Continue
    }
"""
if trad.get("plantillas"): gancho += """
    fn item_tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        traducido::sin_repetir(event);
    }
"""
# Lo que varias piezas piden al mismo gancho del juego va junto en una sola función.
GANCHOS = {"server_tick": "host: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerTickEvent<'_>", "furnace_start_smelt": "host: &mut dyn mod_api::ServerHost, event: &mut mod_api::FurnaceStartSmeltEvent<'_>", "furnace_burn": "host: &mut dyn mod_api::ServerHost, event: &mut mod_api::FurnaceBurnEvent<'_>",
    "block_entity_type_add_blocks": "_: &RegistrationContext, event: &mut mod_api::BlockEntityTypeAddBlocksEvent<'_>",
    "loot_table_load": "_: &dyn mod_api::DataLoadContext, event: &mut mod_api::LootTableLoadEvent<'_>",
    "can_eat": "host: &dyn mod_api::Host, event: &mut mod_api::CanEatEvent<'_>) -> Option<bool",
    "register_enchantment_effects": "_: &RegistrationContext, event: &mut mod_api::RegisterEnchantmentEffectsEvent<'_>",
    "living_entity_use_item_finish": "host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>",
    "modify_default_components": "_: &dyn mod_api::DataLoadContext, event: &mut mod_api::ModifyDefaultComponentsEvent<'_>",
    "living_damage_post": "_: &mut dyn mod_api::HitHost, event: &mut mod_api::LivingDamagePostEvent<'_>",
    "register_entity_renderers": "_: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>",
    "register_entity_layers": "_: &RegistrationContext, event: &mut mod_api::RegisterEntityLayersEvent<'_>",
    "entity_tick_post": "host: mod_api::HostSide<'_>, event: &mut mod_api::EntityTickPostEvent<'_>",
    "entity_join_level": "host: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> mod_api::Flow",
    "entity_size": "host: &dyn mod_api::Host, event: &mut mod_api::EntitySizeEvent<'_>",
    "mob_spawn_position_check": "_: &dyn mod_api::Host, event: &mut mod_api::MobSpawnPositionCheckEvent<'_>",
    "living_drops": "host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> mod_api::Flow",
    "mob_despawn": "host: &dyn mod_api::Host, event: &mut mod_api::MobDespawnEvent<'_>",
    "living_breathe": "host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LivingBreatheEvent",
    "entity_interact": "host: mod_api::HostSide<'_>, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult",
    "living_entity_use_item_start": "host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemStartEvent) -> mod_api::Flow",
    "living_change_target": "host: &dyn mod_api::Host, event: &mut mod_api::LivingChangeTargetEvent<'_>) -> mod_api::Flow",
    "right_click_block": "host: mod_api::HostSide<'_>, event: &mut mod_api::RightClickBlockEvent<'_>) -> mod_api::Flow"}
flechas_dibujo = [("register_entity_renderers", f'flecha::dibujar(event.renderers, &[{", ".join(f"({R(x['id'])}, {R(x['textura'])})" for x in arcos["flechas"])}]);')] * bool(arcos["flechas"])
pide = flechas_dibujo + [("server_tick", "traducido::acaba(host);")] * bool(trad.get("acaba")) + [y for x in piezas for y in x.get("ganchos", {}).items()]
for g, firma in GANCHOS.items():
    if hace := [y for k, y in pide if k == g]: gancho += f"""
    fn {g}(&self, {firma}{">" if firma.endswith(("Option<bool", "Option<mod_api::InteractionResult")) else ""}{"" if "->" in firma else ")"} {{
        {(chr(10) + "        ").join(hace + ["None"] * firma.endswith("Option<bool"))}
    }}
"""
if oficios: trae += "\nuse mod_api::{Identifier, PoiKey, ProfessionDefinition, ProfessionKey, ProfessionWorkstation, RegisterVillagerProfessionsEvent, TradeSetKey};"
(raiz/"src/lib.rs").write_text(f'''//! Generado por codigo.py: une cada bloque convertido con su comportamiento.
{mods}
use mod_api::{{Hooks, Registrar, RegistrationContext}};
{trae}
{guardan}
#[derive(Default)]
struct Convertido;

#[mod_api::sunrise_mod]
impl Hooks for Convertido {{
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {{
{aire}{partes}
    }}
{gancho}}}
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
print("comportamientos:", {k: len(x) for k, x in usos.items()} | {x["nombre"]: x["cuenta"] for x in piezas} | ({"Guarda": sum(map(len, grupos.values()))} if grupos else {}) | ({"Maquina": len(maquinas)} if maquinas else {}) | ({"Macetero": len(macetas)} if macetas else {}) | ({"Flecha": len(arcos["flechas"]), "Arco": len(arcos["arcos"])} if arcos["flechas"] else {}) | ({"traducidas": len(trad["hecho"])} if trad.get("poner") else {}) | ({"oficios": len(oficios)} if oficios else {}))
