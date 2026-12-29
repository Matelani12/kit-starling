//! Mod de prueba (CC0). Solo usa la capacidad de líquidos de Sunrise: no sabe de ningún otro mod.
//! Fluidos en las órdenes: `id`, `id@pocion` (con poción) o `id+nombre` (componente ajeno, para que lo rechacen).
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, Capability, Command, CommandArgumentValue, CommandInvocation, CommandSource, Components, Compound, Direction, FLUIDS,
    FluidResource, FluidStack, Hooks, HostTransaction, LevelRef, RegisterCommandsEvent, Registrar, TransactionContext, RegistrationContext, ResourceHandler, ServerHost, Tag, Text,
};

type Handler = Capability<dyn ResourceHandler<FluidResource>>;
type Pos = [i32; 3];
/// Bloque, de qué lado saca y en qué lado mete.
const PIPES: [(&str, Direction, Direction); 3] = [("tubo_x", Direction::West, Direction::East), ("tubo_abajo", Direction::Up, Direction::Down), ("tubo_arriba", Direction::Down, Direction::Up)];
const STEP: u32 = 10;

fn levels(host: &mut dyn ServerHost) -> Vec<LevelRef> {
    let mut all = vec![];
    let _ = host.levels().visit_levels(&mut |l| { all.push(l); std::ops::ControlFlow::Continue(()) });
    all
}
fn handler(host: &mut dyn ServerHost, level: LevelRef, p: Pos, side: Option<Direction>) -> Option<Handler> { level.capability(host, &FLUIDS, p, side) }
fn name(host: &dyn mod_api::Host, r: &FluidResource) -> String {
    let s = r.to_stack(1);
    let id = s.key().and_then(|k| k.id(host)).unwrap_or("?").to_owned();
    match s.components { Some(c) if !c.as_nbt().is_empty() => format!("{id} {:?}", c.as_nbt()), _ => id }
}
/// Lo guardado, índice por índice.
fn snap(host: &mut dyn ServerHost, h: &Handler) -> Vec<(Option<FluidResource>, u32)> {
    (0..h.size(host)).map(|i| (h.resource(host, i), h.amount(host, i))).collect()
}
fn total(s: &[(Option<FluidResource>, u32)]) -> u64 { s.iter().map(|x| u64::from(x.1)).sum() }
fn parse(host: &dyn mod_api::Host, text: &str) -> Option<FluidResource> {
    let (id, extra) = match text.split_once('@') { Some((i, p)) => (i, Some(("minecraft:potion_contents", p))), None => match text.split_once('+') { Some((i, p)) => (i, Some(("minecraft:custom_name", p))), None => (text, None) } };
    let mut s = FluidStack::new(host.fluid_key(id)?, 1);
    if let Some((k, v)) = extra {
        let value = if k == "minecraft:custom_name" { Tag::String(v.into()) } else { Tag::Compound([("potion".into(), Tag::String(v.into()))].into()) };
        s.components = Some(Box::new(Components::from(Compound::from([(k.into(), value)]))));
    }
    Some(FluidResource::of(&s))
}
/// Dentro de una transacción ya abierta: cuánto entró o salió.
fn ins(h: &Handler, host: &mut dyn ServerHost, tx: &TransactionContext, r: &FluidResource, n: u32) -> u32 { h.insert(host, tx, r, n).unwrap_or(0) }
fn ext(h: &Handler, host: &mut dyn ServerHost, tx: &TransactionContext, r: &FluidResource, n: u32) -> u32 { h.extract(host, tx, r, n).unwrap_or(0) }
/// Mete en una transacción propia que se confirma: cuánto entró.
fn put(host: &mut dyn ServerHost, h: &Handler, r: &FluidResource, n: u32) -> u32 { host.transaction(|host, tx| Ok::<_, ()>(ins(h, host, tx, r, n))).unwrap_or(0) }
fn take(host: &mut dyn ServerHost, h: &Handler, r: &FluidResource, n: u32) -> u32 { host.transaction(|host, tx| Ok::<_, ()>(ext(h, host, tx, r, n))).unwrap_or(0) }
/// Pasa hasta `n` de uno a otro sin perder ni crear: o se mueve lo mismo en los dos o nada.
fn transfer(host: &mut dyn ServerHost, from: &Handler, to: &Handler, r: &FluidResource, n: u32) -> u32 {
    let mut ask = n;
    for _ in 0..2 {
        let moved = host.transaction(|host, tx| {
            let out = ext(from, host, tx, r, ask);
            let into = ins(to, host, tx, r, out);
            if into == out { Ok(out) } else { Err(into) }
        });
        match moved { Ok(n) => return n, Err(mod_api::TransactionError::Aborted(fits)) if fits > 0 => ask = fits, Err(_) => return 0 }
    }
    0
}

struct Pipe(Direction, Direction);
#[mod_api::sunrise_part]
impl mod_api::BlockPart for Pipe {}
#[mod_api::sunrise_part]
impl BlockEntityPart for Pipe {
    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        // 10 mB por tick (200 por segundo), sin estado propio
        let Some(pos) = event.subject.with_view(|view| view.position()) else { return };
        let host = event.subject.host();
        let Some(level) = levels(host).into_iter().find(|l| l.in_place(host)) else { return };
        let at = |d: Direction| { let [x, y, z] = d.normal(); [pos[0] + x, pos[1] + y, pos[2] + z] };
        let (Some(from), Some(to)) = (handler(host, level, at(self.0), Some(self.0.opposite())), handler(host, level, at(self.1), Some(self.1.opposite()))) else { return };
        for i in 0..from.size(host) {
            let Some(r) = from.resource(host, i) else { continue };
            let moved = transfer(host, &from, &to, &r, STEP);
            if moved > 0 { log::debug!("[tubo] {pos:?} movido {moved} mB de {}", name(host, &r)); break; }
        }
    }
}

fn say(host: &mut dyn ServerHost, _source: &CommandSource, line: String) {
    log::info!("[tubo] {line}");
    let _ = host.commands().feedback(Text::literal(line), false);
}
fn verdict(host: &mut dyn ServerHost, s: &CommandSource, ok: bool, what: String) { say(host, s, format!("{} {what}", if ok { "OK" } else { "FALLO" })); }
fn pos_arg(c: &CommandInvocation, k: &str) -> Option<Pos> { match c.argument(k) { Some(CommandArgumentValue::BlockPos(p)) => Some(*p), _ => None } }
fn text_arg(c: &CommandInvocation, k: &str) -> String { match c.argument(k) { Some(CommandArgumentValue::String(t)) => t.clone(), _ => String::new() } }
fn int_arg(c: &CommandInvocation, k: &str) -> u32 { match c.argument(k) { Some(CommandArgumentValue::Integer(n)) => (*n).max(0) as u32, _ => 0 } }
fn at(host: &mut dyn ServerHost, c: &CommandInvocation, k: &str) -> Option<Handler> {
    let level = levels(host).into_iter().find(|l| l.dimension() == c.dimension)?;
    handler(host, level, pos_arg(c, k)?, None)
}

fn info(host: &mut dyn ServerHost, s: &CommandSource, c: &CommandInvocation) {
    let Some(h) = at(host, c, "pos") else { return say(host, s, format!("info {:?}: sin capacidad", pos_arg(c, "pos"))) };
    let n = h.size(host);
    say(host, s, format!("info {:?}: {n} índices", pos_arg(c, "pos").unwrap_or_default()));
    for i in 0..n {
        let r = h.resource(host, i);
        let (what, cap) = (r.as_ref().map_or("vacío".to_owned(), |r| name(host, r)), r.as_ref().map(|r| h.capacity(host, i, Some(r))));
        let amount = h.amount(host, i);
        say(host, s, format!("  {i}: {what} {amount} / {cap:?}"));
    }
}

/// Autocomprobación: todo lo abortado deja el depósito idéntico y lo confirmado conserva el total.
fn check(host: &mut dyn ServerHost, s: &CommandSource, c: &CommandInvocation) {
    let Some(h) = at(host, c, "pos") else { return say(host, s, "FALLO sin capacidad".into()) };
    let start = snap(host, &h);
    let held = start.iter().find_map(|x| x.0.clone());
    let Some(r) = held.clone().or_else(|| parse(host, &text_arg(c, "fluido"))) else { return say(host, s, "FALLO fluido desconocido".into()) };
    let what = name(host, &r);
    say(host, s, format!("check {:?} con {what}: {} mB", pos_arg(c, "pos").unwrap_or_default(), total(&start)));
    let same = |host: &mut dyn ServerHost, h: &Handler| snap(host, h) == start;

    let mut got = (0, 0);
    let _ = host.transaction(|host, tx| { got.0 = ext(&h, host, tx, &r, 70); got.1 = snap(host, &h).iter().map(|x| u64::from(x.1)).sum(); Err::<(), ()>(()) });
    let ok = same(host, &h);
    verdict(host, s, ok && got.1 + u64::from(got.0) == total(&start), format!("sacar abortado: salieron {}, dentro quedaban {}, después igual={ok}", got.0, got.1));

    let _ = host.transaction(|host, tx| { got.0 = ins(&h, host, tx, &r, 70); got.1 = total(&snap(host, &h)); Err::<(), ()>(()) });
    let ok = same(host, &h);
    verdict(host, s, ok && got.1 == total(&start) + u64::from(got.0), format!("meter abortado: entraron {}, después igual={ok}", got.0));

    let _ = host.transaction(|host, tx| { got.0 = ins(&h, host, tx, &r, 10_000_000); got.1 = total(&snap(host, &h)); Err::<(), ()>(()) });
    let ok = same(host, &h);
    verdict(host, s, ok && got.0 < 10_000_000 && got.1 == total(&start) + u64::from(got.0), format!("meter de más abortado: entraron {}, después igual={ok}", got.0));

    // anidado: la de dentro aborta y la de fuera sigue viendo lo suyo; luego aborta la de fuera
    let mut inner_ok = false;
    let _ = host.transaction(|host, tx| {
        ext(&h, host, tx, &r, 50);
        ins(&h, host, tx, &r, 20);
        let mid = snap(host, &h);
        let _ = host.transaction(|host, tx| { ext(&h, host, tx, &r, 40); ins(&h, host, tx, &r, 500); Err::<(), ()>(()) });
        inner_ok = snap(host, &h) == mid;
        Err::<(), ()>(())
    });
    let ok = same(host, &h);
    verdict(host, s, inner_ok && ok, format!("anidado, dentro aborta={inner_ok}, fuera aborta igual={ok}"));

    // la de dentro confirma y la de fuera aborta: no queda nada
    let _ = host.transaction(|host, _| {
        let _ = host.transaction(|host, tx| { ext(&h, host, tx, &r, 40); ins(&h, host, tx, &r, 90); Ok::<(), ()>(()) });
        Err::<(), ()>(())
    });
    let ok = same(host, &h);
    verdict(host, s, ok, format!("dentro confirma y fuera aborta: igual={ok}"));

    // dentro aborta y fuera confirma: solo queda lo de fuera; luego se deshace a mano
    let mut moved = 0;
    let _ = host.transaction(|host, tx| {
        moved = ext(&h, host, tx, &r, 10);
        let _ = host.transaction(|host, tx| { ext(&h, host, tx, &r, 25); Err::<(), ()>(()) });
        Ok::<(), ()>(())
    });
    let now = total(&snap(host, &h));
    let back = put(host, &h, &r, moved);
    let ok = same(host, &h);
    verdict(host, s, now + u64::from(moved) == total(&start) && back == moved && ok, format!("confirmar {moved} y devolver {back}: entre medias {now}, final igual={ok}"));

    // lo que cabe de más se queda fuera
    let inside = put(host, &h, &r, 10_000_000);
    let full = total(&snap(host, &h));
    let again = put(host, &h, &r, 1);
    let out = take(host, &h, &r, inside);
    let end = total(&snap(host, &h));
    // en un molde no se puede sacar: queda lo metido, y sin más no se toca
    verdict(host, s, full == total(&start) + u64::from(inside) && again == 0 && (out == inside && end == total(&start) || out == 0 && end == full), format!("llenar: {inside} dentro, uno más={again}, sacado {out}, total {end}"));

    let now = snap(host, &h);
    let other = parse(host, if what == "minecraft:water" { "minecraft:lava" } else { "minecraft:water" }).unwrap_or_else(|| r.clone());
    let single = h.size(host) == 1 && total(&now) > 0;
    let none = take(host, &h, &other, 100);
    let wrong = if single { put(host, &h, &other, 100) } else { 0 };
    let foreign = parse(host, &format!("{}+ajeno", what.split(' ').next().unwrap_or(""))).map_or(0, |f| put(host, &h, &f, 100));
    let ok = snap(host, &h) == now;
    verdict(host, s, none == 0 && wrong == 0 && foreign == 0 && ok, format!("otro líquido: sacado {none}, metido {wrong} (único={single}), con componente ajeno {foreign}, igual={ok}"));
}

/// Dos caras de una misma fundición: la misma cuenta, también al abortar.
fn twin(host: &mut dyn ServerHost, s: &CommandSource, c: &CommandInvocation) {
    let (Some(a), Some(b)) = (at(host, c, "pos"), at(host, c, "otra")) else { return say(host, s, "FALLO sin capacidad".into()) };
    let start = snap(host, &a);
    let Some(r) = start.iter().find_map(|x| x.0.clone()) else { return say(host, s, "FALLO vacío".into()) };
    let (mut x, mut y, mut mid) = (0, 0, 0);
    let _ = host.transaction(|host, tx| {
        x = ext(&a, host, tx, &r, 60);
        let _ = host.transaction(|host, tx| { y = ext(&b, host, tx, &r, 60); Ok::<(), ()>(()) });
        mid = total(&snap(host, &b));
        Err::<(), ()>(())
    });
    let ok = snap(host, &a) == start && snap(host, &b) == start;
    verdict(host, s, ok && x > 0 && mid + u64::from(x + y) == total(&start), format!("dos caras: {x}+{y} fuera, en medio {mid}, tras abortar igual={ok} ({})", total(&start)));
}

#[derive(Default)]
struct Mod;
#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (id, from, to) in PIPES {
            let kind = r.block_entity_type(id).blocks(&[&format!("prueba_tubo:{id}")]).build();
            let _ = r.block_entity_part(&kind, Pipe(from, to));
        }
    }
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        type Run = fn(&mut dyn ServerHost, &CommandSource, &CommandInvocation);
        let mut add = |path: &str, run: Run| event.commands.push(Command::new(path).executes(move |host: &mut dyn ServerHost, source: &CommandSource, command: &CommandInvocation| { run(host, source, command); Ok(1) }));
        add("prueba_tubo info <pos:block_pos>", info);
        add("prueba_tubo check <pos:block_pos> <fluido:text>", check);
        add("prueba_tubo aborta <pos:block_pos> <n:integer> <fluido:text>", |host, s, c| {
            let (Some(h), Some(r)) = (at(host, c, "pos"), parse(host, &text_arg(c, "fluido"))) else { return say(host, s, "FALLO".into()) };
            let mut n = 0;
            let _ = host.transaction(|host, tx| { n = ins(&h, host, tx, &r, int_arg(c, "n")); Err::<(), ()>(()) });
            say(host, s, format!("aborta: entraron {n} y se deshizo"));
        });
        add("prueba_tubo doble <pos:block_pos> <otra:block_pos>", twin);
        add("prueba_tubo mete <pos:block_pos> <n:integer> <fluido:text>", |host, s, c| {
            let (h, r) = (at(host, c, "pos"), parse(host, &text_arg(c, "fluido")));
            let n = match (h, r) { (Some(h), Some(r)) => put(host, &h, &r, int_arg(c, "n")), _ => 0 };
            say(host, s, format!("mete {:?}: {n} mB de {}", pos_arg(c, "pos").unwrap_or_default(), text_arg(c, "fluido")));
        });
        add("prueba_tubo saca <pos:block_pos> <n:integer> <fluido:text>", |host, s, c| {
            let (h, r) = (at(host, c, "pos"), parse(host, &text_arg(c, "fluido")));
            let n = match (h, r) { (Some(h), Some(r)) => take(host, &h, &r, int_arg(c, "n")), _ => 0 };
            say(host, s, format!("saca {:?}: {n} mB de {}", pos_arg(c, "pos").unwrap_or_default(), text_arg(c, "fluido")));
        });
    }
}
