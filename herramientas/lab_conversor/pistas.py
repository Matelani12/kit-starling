# python3 -I pistas.py : prueba de herramientas/jar/pistas.py sin juego (tabla, mixins, eventos, métodos y el aviso «no hace nada»).
import importlib.util, json, pathlib, subprocess, sys, tempfile, zipfile
J = pathlib.Path("/home/user/kit-starling/herramientas/jar"); LAB = pathlib.Path("/home/user/lab")
s = importlib.util.spec_from_file_location("pistas_conv", J/"pistas.py"); P = importlib.util.module_from_spec(s); s.loader.exec_module(P)
mal = []
def va(que, x): print("ok " if x else "MAL", que); mal.append(que) if not x else None
va("tabla < 400 KB", (J/"tablas/hopper.json").stat().st_size < 400_000)
sdk = json.loads(next(LAB.glob("tmp/t/*/carry/.sunrise/sdk/surface.json")).read_text()); hooks = {h["id"][5:] for h in sdk["hooks"]}
va("todos los hooks existen en el SDK", all(d[1] in hooks for d in P.TABLA["destinos"] if d[0] == "hook"))
W = "net.minecraft.world."
va("onHitEntity de la flecha -> projectile_impact", P.busca(W + "entity.projectile.arrow.AbstractArrow", "onHitEntity")[0][1] == "projectile_impact")
va("randomTick de un bloque -> random_tick", P.de_parte(W + "level.block.Block", "randomTick") == ["hook", "random_tick"])
F = {
 "org/spongepowered/asm/mixin/Mixin.java": "package org.spongepowered.asm.mixin; public @interface Mixin { Class<?>[] value() default {}; String[] targets() default {}; }",
 "org/spongepowered/asm/mixin/injection/Inject.java": "package org.spongepowered.asm.mixin.injection; public @interface Inject { String[] method(); }",
 "net/fabricmc/fabric/api/event/Event.java": "package net.fabricmc.fabric.api.event; public class Event<T> { public void register(T t) {} }",
 "net/fabricmc/fabric/api/message/v1/ServerMessageEvents.java": "package net.fabricmc.fabric.api.message.v1; import net.fabricmc.fabric.api.event.Event; public class ServerMessageEvents { public static final Event<Object> CHAT_MESSAGE = new Event<>(); }",
 "net/neoforged/neoforge/event/entity/player/AttackEntityEvent.java": "package net.neoforged.neoforge.event.entity.player; public class AttackEntityEvent {}",
 "m/Flecha.java": 'package m; @org.spongepowered.asm.mixin.Mixin(targets="net.minecraft.world.entity.projectile.arrow.AbstractArrow") public class Flecha { @org.spongepowered.asm.mixin.injection.Inject(method="onHitEntity") void a() {} }',
 "m/Mod.java": "package m; public class Mod { static void f() { net.fabricmc.fabric.api.message.v1.ServerMessageEvents.CHAT_MESSAGE.register(null); } static void g(net.neoforged.neoforge.event.entity.player.AttackEntityEvent e) {} }"}
with tempfile.TemporaryDirectory() as t:
    t = pathlib.Path(t)
    for n, x in F.items(): (t/n).parent.mkdir(parents=True, exist_ok=True); (t/n).write_text(x)
    subprocess.run(["javac", "-d", str(t/"c"), *[str(t/n) for n in F]], check=True, capture_output=True)
    datos = {f"m/{n}.class": (t/f"c/m/{n}.class").read_bytes() for n in ("Flecha", "Mod")}
    r = P.escribe(t, datos, {("m.Bloque", W + "level.block.Block", "randomTick")})
    d = {(x["que"], x["pieza"].rsplit(".", 1)[-1]): x["destino"] and x["destino"][1] for x in json.loads((t/"pistas.json").read_text())}
    va("mixin", d.get(("mixin", "AbstractArrow#onHitEntity")) == "projectile_impact")
    va("evento Fabric", d.get(("evento", "ServerMessageEvents#CHAT_MESSAGE")) == "server_chat")
    va("evento NeoForge", bool(d.get(("evento", "AttackEntityEvent"))))
    va("método", d.get(("método", "Block#randomTick")) == "random_tick")
    va("sección del informe", r and r[0].startswith("Lo que falta y con qué"))
    # el aviso: un mod sin nada
    (t/"carry").mkdir(); (t/"carry/sunrise-mod.toml").write_text("")
    with zipfile.ZipFile(t/"v.jar", "w") as z: z.writestr("x.txt", "")
    p = subprocess.run([sys.executable, "-I", str(J/"informe.py"), str(t), str(t/"v.jar")], capture_output=True, text=True)
    va("aviso «no hace nada», lo primero", p.stdout.startswith("OJO: el .smod que sale NO HACE NADA"))
    if p.returncode: print(p.stderr[-400:])
sys.exit(bool(mal))
