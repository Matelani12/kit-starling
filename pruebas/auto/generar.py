"""Escribe los tres mods inventados de la conexión automática. Ninguno conoce al puente.
python3 -I generar.py  (desde cualquier sitio; escribe junto a este archivo)"""
import json, os, shutil
R = os.path.dirname(os.path.abspath(__file__))

def poner(ruta, dato):
    os.makedirs(os.path.dirname(ruta), exist_ok=True)
    with open(ruta, 'w') as f:
        f.write(dato if isinstance(dato, str) else json.dumps(dato, ensure_ascii=False) + '\n')

def mod(ident, nombre, desc, objetos, bloques, recetas, etiquetas_vacias=(), etiquetas=(), tipos=()):
    """objetos/bloques: {id: (modelo vanilla, nombre)}"""
    d = f'{R}/{ident}'
    shutil.rmtree(d, ignore_errors=True)
    poner(f'{d}/sunrise-mod.toml', f'id = "{ident}"\nname = "{nombre}"\nversion = "1.0.0"\ndescription = "{desc}"\ncapabilities = ["registries"]\nauthors = []\nside = "both"\n\n[native]\ngame = "26.3"\nsunrise = "e8f7d1528fd3384287110e52b62f770e0bae0df6"\n')
    poner(f'{d}/Cargo.toml', f'[package]\nname = "mod-{ident}"\nversion = "1.0.0"\nedition = "2024"\n\n[dependencies]\nsunrise-mod-api = {{ path = ".sunrise/sdk/api/crates/sunrise-mod-api" }}\n\n[lib]\ncrate-type = ["dylib"]\n')
    usa, cuerpo = 'use mod_api::Hooks;', '{}'
    if tipos:
        usa = 'use mod_api::{Hooks, Registrar, RegistrationContext};'
        lineas = ''.join(f'        r.register_recipe_type("{ident}:{x}");\n        r.register_raw_recipe_serializer("{ident}:{x}", "{ident}:{x}");\n' for x in tipos)
        cuerpo = '{\n    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {\n' + lineas + '    }\n}'
    poner(f'{d}/src/lib.rs', f'//! Mod inventado: {desc} No conoce ningún otro mod.\n{usa}\n\n#[derive(Default)]\nstruct Inventado;\n\n#[mod_api::sunrise_mod]\nimpl Hooks for Inventado {cuerpo}\n')
    idioma = {}
    for n, (modelo, texto) in objetos.items():
        poner(f'{d}/data/{ident}/sunrise/item/{n}.json', {'template': 'minecraft:stick'})
        poner(f'{d}/assets/{ident}/items/{n}.json', {'model': {'type': 'minecraft:model', 'model': f'minecraft:item/{modelo}'}})
        idioma[f'item.{ident}.{n}'] = texto
    for n, (modelo, texto) in bloques.items():
        poner(f'{d}/data/{ident}/sunrise/block/{n}.json', {'template': 'minecraft:iron_block'})
        poner(f'{d}/assets/{ident}/blockstates/{n}.json', {'variants': {'': {'model': f'minecraft:block/{modelo}'}}})
        poner(f'{d}/assets/{ident}/items/{n}.json', {'model': {'type': 'minecraft:model', 'model': f'minecraft:block/{modelo}'}})
        idioma[f'block.{ident}.{n}'] = texto
        poner(f'{d}/data/{ident}/loot_table/blocks/{n}.json', {'type': 'minecraft:block', 'pools': [{'rolls': 1, 'entries': [{'type': 'minecraft:item', 'name': f'{ident}:{n}'}]}]})
    for lengua in ('en_us', 'es_es', 'es_mx'):
        poner(f'{d}/assets/{ident}/lang/{lengua}.json', idioma)
    for n, r in recetas.items():
        poner(f'{d}/data/{ident}/recipe/{n}.json', r)
    # El juego no arranca si una receta pide una etiqueta que ningún archivo declara:
    # como haría cualquier mod, se declaran vacías.
    for t in etiquetas_vacias:
        ns, ruta = t.split(':')
        poner(f'{d}/data/{ns}/tags/item/{ruta}.json', {'values': []})
    for t, valores in dict(etiquetas).items():
        ns, ruta = t.split(':')
        poner(f'{d}/data/{ns}/tags/item/{ruta}.json', {'values': valores})

def sin_forma(entradas, salida, n=1):
    return {'type': 'minecraft:crafting_shapeless', 'ingredients': entradas, 'result': {'id': salida, 'count': n}}

def cubo(x, salida, n=1):
    return {'type': 'minecraft:crafting_shaped', 'pattern': ['###'] * 3, 'key': {'#': x}, 'result': {'id': salida, 'count': n}}

def horno(entrada, salida):
    return {'type': 'minecraft:smelting', 'ingredient': entrada, 'result': {'id': salida}, 'experience': 0.5, 'cookingtime': 200}

# A: un metal y una madera, sin ninguna etiqueta.
a = 'prueba_veta'
mod(a, 'Prueba: veta', 'un metal y una madera sin etiquetas.',
    {'tin_ingot': ('iron_ingot', 'Lingote de estaño de la veta'), 'tin_nugget': ('iron_nugget', 'Pepita de estaño de la veta'),
     'raw_tin': ('raw_iron', 'Estaño en bruto de la veta'), 'tin_plate': ('paper', 'Placa de estaño de la veta')},
    {'tin_block': ('iron_block', 'Bloque de estaño de la veta'), 'tin_ore': ('iron_ore', 'Mena de estaño de la veta'),
     'sauco_log': ('birch_log', 'Tronco de saúco'), 'sauco_planks': ('birch_planks', 'Tablones de saúco')},
    {'ingot_de_pepitas': cubo(f'{a}:tin_nugget', f'{a}:tin_ingot'),
     'pepitas': sin_forma([f'{a}:tin_ingot'], f'{a}:tin_nugget', 9),
     'bloque': cubo(f'{a}:tin_ingot', f'{a}:tin_block'),
     'ingots_de_bloque': sin_forma([f'{a}:tin_block'], f'{a}:tin_ingot', 9),
     'fundir_bruto': horno(f'{a}:raw_tin', f'{a}:tin_ingot'),
     'fundir_mena': horno(f'{a}:tin_ore', f'{a}:tin_ingot'),
     'placa': sin_forma([f'{a}:tin_ingot'] * 2, f'{a}:tin_plate'),
     'tablones': sin_forma([f'{a}:sauco_log'], f'{a}:sauco_planks', 4)})

# B: recetas normales que piden etiquetas comunes y de vanilla.
b = 'prueba_taller'
mod(b, 'Prueba: taller', 'recetas normales con etiquetas comunes.',
    {'junta': ('brick', 'Junta del taller'), 'clavo': ('arrow', 'Clavo del taller'), 'marco': ('item_frame', 'Marco del taller'),
     'remache': ('flint', 'Remache del taller'), 'tabla': ('bowl', 'Tabla del taller'), 'malla': ('string', 'Malla del taller')},
    {},
    {'junta': sin_forma(['#c:ingots/tin', 'minecraft:leather'], f'{b}:junta'),
     'clavo': sin_forma(['#c:nuggets/tin', 'minecraft:stick'], f'{b}:clavo'),
     'remache': sin_forma(['#c:storage_blocks/tin', 'minecraft:stick'], f'{b}:remache'),
     'malla': sin_forma(['#c:plates/tin', 'minecraft:string'], f'{b}:malla'),
     'marco': sin_forma(['#minecraft:planks', '#c:ingots'], f'{b}:marco'),
     'tabla': sin_forma(['#minecraft:logs_that_burn', 'minecraft:flint'], f'{b}:tabla')},
    etiquetas_vacias=['c:ingots/tin', 'c:nuggets/tin', 'c:storage_blocks/tin', 'c:plates/tin', 'c:ingots'])

# C: trampas. Nada de esto debe recibir una etiqueta que no le toque.
c = 'prueba_trampa'
azar = horno(f'{c}:raw_mythril', f'{c}:mythril_ingot')
azar['result']['chance'] = 0.5
# Trampas de polvos (lingote conocido, pero dan de más) y de familias de máquina.
extra_objetos = {'cobalto_ingot': ('iron_ingot', 'Lingote de cobalto'), 'cobalto_dust': ('gunpowder', 'Polvo que la máquina dobla'),
                 'niquel_ingot': ('iron_ingot', 'Lingote de níquel'), 'niquel_dust': ('sugar', 'Polvo que sale de arena')}
extra_etiquetas = {'c:ingots/cobalto': [f'{c}:cobalto_ingot'], 'c:ingots/niquel': [f'{c}:niquel_ingot']}
for m in ('alfa', 'beta', 'gamma', 'delta'):
    extra_objetos[f'raw_{m}'] = ('raw_iron', f'{m} en bruto')
    extra_objetos[f'molido_{m}'] = ('gunpowder', f'{m} molido')
    extra_etiquetas[f'c:raw_materials/{m}'] = [f'{c}:raw_{m}']
for m in ('alfa', 'beta', 'gamma'):
    extra_objetos[f'disco_{m}'] = ('paper', f'Disco de {m}')

def maquina(tipo, m, salida, n=1):
    return {'type': f'{c}:{tipo}', 'ingredients': [f'#c:raw_materials/{m}'], 'results': [{'id': f'{c}:{salida}', 'count': n}]}

trampas = {'cobalto_doble': {'type': f'{c}:pulir', 'ingredients': ['#c:ingots/cobalto'], 'results': [{'id': f'{c}:cobalto_dust', 'count': 2}]},
           'niquel_de_arena': {'type': f'{c}:pulir', 'ingredients': ['minecraft:sand'], 'results': [{'id': f'{c}:niquel_dust'}]}}
# Familia que no se pone de acuerdo, familia de dos y familia sin objeto para el cuarto.
for m, n in (('alfa', 1), ('beta', 2), ('gamma', 1)):
    trampas[f'moler_{m}'] = maquina('moler', m, f'molido_{m}', n)
    trampas[f'prensar_{m}'] = maquina('prensar', m, f'disco_{m}')
for m in ('alfa', 'beta'):
    trampas[f'lavar_{m}'] = maquina('lavar', m, f'molido_{m}')

mod(c, 'Prueba: trampas', 'nombres que engañan.',
    {**extra_objetos, 'lead': ('lead', 'Correa'), 'copper_golem_ingot': ('copper_ingot', 'Lingote de gólem (adorno)'),
     'gadget_ingot': ('gold_ingot', 'Lingote de artilugio'), 'raw_gadget': ('raw_gold', 'Artilugio en bruto'),
     'raw_mythril': ('raw_copper', 'Mitrilo en bruto'), 'mythril_ingot': ('netherite_ingot', 'Lingote de mitrilo'),
     'iron_dust': ('glowstone_dust', 'Polvo que sale doble'), 'bronce_nugget': ('gold_nugget', 'Pepita de cuatro'),
     'bronce_ingot': ('brick', 'Lingote de cuatro'), 'lightning_rod': ('blaze_rod', 'Vara de rayo'),
     'fishing_rod': ('fishing_rod', 'Caña'), 'oak_pressure_plate': ('paper', 'Placa de presión')},
    {'gadget_block': ('gold_block', 'Bloque de cuatro'), 'cedro_planks': ('spruce_planks', 'Losa que se llama tablón'),
     'gold_ore': ('gold_ore', 'Mena de adorno'), 'cheese_block': ('yellow_wool', 'Bloque de queso de adorno')},
    {'gadget_fundir': horno(f'{c}:raw_gadget', f'{c}:gadget_ingot'),
     'gadget_bloque': {'type': 'minecraft:crafting_shaped', 'pattern': ['##', '##'], 'key': {'#': f'{c}:gadget_ingot'}, 'result': {'id': f'{c}:gadget_block', 'count': 1}},
     'gadget_lingotes': sin_forma([f'{c}:gadget_block'], f'{c}:gadget_ingot', 4),
     'golem': sin_forma(['minecraft:copper_ingot', 'minecraft:carved_pumpkin'], f'{c}:copper_golem_ingot'),
     'losa': {'type': 'minecraft:crafting_shaped', 'pattern': ['###'], 'key': {'#': 'minecraft:oak_planks'}, 'result': {'id': f'{c}:cedro_planks', 'count': 6}},
     'mitrilo_con_azar': azar,
     'polvo_doble': sin_forma(['minecraft:iron_ingot'], f'{c}:iron_dust', 2),
     'polvo_fundir': horno(f'{c}:iron_dust', 'minecraft:iron_ingot'),
     'bronce': {'type': 'minecraft:crafting_shaped', 'pattern': ['##', '##'], 'key': {'#': f'{c}:bronce_nugget'}, 'result': {'id': f'{c}:bronce_ingot', 'count': 1}},
     'bronce_pepitas': sin_forma([f'{c}:bronce_ingot'], f'{c}:bronce_nugget', 4),
     'mena': sin_forma(['minecraft:gold_ingot', 'minecraft:stone'], f'{c}:gold_ore'),
     'mena_fundir': horno(f'{c}:gold_ore', 'minecraft:gold_ingot'),
     'cana': sin_forma(['minecraft:stick', 'minecraft:string'], f'{c}:fishing_rod'), **trampas},
    etiquetas=extra_etiquetas, tipos=('pulir', 'moler', 'prensar', 'lavar'))
print('hecho')
