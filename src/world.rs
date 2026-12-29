//! El mundo: islas de limo, árboles y hongos, hierba, enredaderas, brotes de cristal y limos propios.
use crate::{core::short, effects::lock, nbt::{self, Get}};
use mod_api::{
    BlockMetadata, BlockPart, BlockPos, BlockState, BlockUpdateFlags, BoundingBox, Compound, DatapackField, DatapackFieldKind, DatapackValue, FeatureContext, FeatureError, FeatureType, Flow,
    FoundStructure, GenerationContext, HeightmapType, LevelHost, LevelSide, LevelWriteHost, PieceContext, Registrar, ServerHost, StructureError, StructurePiece, StructureType, Tag, TagKey,
};
use mod_api::{HostBlockStates as _, HostSide, InteractionResult};
use serde::Deserialize;
use std::{collections::{BTreeMap, HashMap, HashSet}, sync::{Arc, LazyLock, Mutex}};

type Pos = [i32; 3];
const SIDES: [(&str, Pos); 4] = [("north", [0, 0, -1]), ("south", [0, 0, 1]), ("west", [-1, 0, 0]), ("east", [1, 0, 0])];
const FACES: [(&str, Pos); 6] = [("down", [0, -1, 0]), ("up", [0, 1, 0]), ("north", [0, 0, -1]), ("south", [0, 0, 1]), ("west", [-1, 0, 0]), ("east", [1, 0, 0])];
fn at(p: Pos, d: Pos) -> Pos { [p[0] + d[0], p[1] + d[1], p[2] + d[2]] }
fn xyz(p: BlockPos) -> Pos { [p.x, p.y, p.z] }
fn at2(p: Pos, x: i32, y: i32, z: i32) -> Pos { at(p, [x, y, z]) }

// ------------------------------------------------------------------ una zona del mundo, venga de donde venga
trait Area {
    fn meta<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R;
    fn get(&mut self, p: Pos) -> Option<BlockState>;
    fn put(&mut self, p: Pos, s: BlockState);
    fn solid(&mut self, p: Pos) -> bool;
    fn rnd(&mut self, n: i32) -> i32;
    fn name(&self, s: BlockState) -> String { self.meta(|m| m.name(s.block()).map(str::to_owned).unwrap_or_default()) }
    fn name_at(&mut self, p: Pos) -> String { self.get(p).map(|s| self.name(s)).unwrap_or_default() }
    fn empty(&mut self, p: Pos) -> bool { matches!(short(&self.name_at(p)), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" | "air" | "cave_air") }
    fn with(&self, s: BlockState, k: &str, v: &str) -> BlockState { self.meta(|m| m.with(s, k, v).unwrap_or(s)) }
    fn prop(&self, s: BlockState, k: &str) -> String { self.meta(|m| m.property(s, k).ok().flatten().unwrap_or_default().to_owned()) }
    fn make(&self, id: &str) -> Option<BlockState> { self.meta(|m| m.default_state(m.key(id)?).ok()) }
}
struct Piece<'a>(&'a mut dyn PieceContext);
impl Area for Piece<'_> {
    fn meta<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R { f(self.0.metadata()) }
    fn get(&mut self, p: Pos) -> Option<BlockState> { self.0.block(p) }
    fn put(&mut self, p: Pos, s: BlockState) { self.0.set_block(p, s); }
    fn solid(&mut self, p: Pos) -> bool { self.0.block(p).is_some_and(|s| self.0.solid_render(s)) }
    fn rnd(&mut self, n: i32) -> i32 { self.0.random().next_int_bound(n) }
}
struct Ticked<'a>(&'a mut dyn LevelWriteHost);
impl Area for Ticked<'_> {
    fn meta<R>(&self, f: impl FnOnce(&dyn BlockMetadata) -> R) -> R { f(&self.0.block_states()) }
    fn get(&mut self, p: Pos) -> Option<BlockState> { self.0.block_state(p) }
    fn put(&mut self, p: Pos, s: BlockState) { self.0.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS); }
    fn solid(&mut self, p: Pos) -> bool { self.0.block_state(p).is_some_and(|s| self.0.block_states().is_solid_render(s).unwrap_or(false)) }
    fn rnd(&mut self, n: i32) -> i32 { self.0.with_random(|r| r.next_int_bound(n)).unwrap_or(0) }
}
fn slimy_leaves(n: &str) -> bool { matches!(short(n), "earth_slime_leaves" | "sky_slime_leaves" | "ender_slime_leaves") }
fn slimy_soil(n: &str) -> bool { n.starts_with("tconstruct:") && (n.ends_with("_slime_grass") || n.ends_with("_slime_dirt") || n.ends_with("_enderbark_roots")) }

/// `SlimeVineBlock.grow`: la enredadera baja un bloque y se va afinando si cuelga libre.
fn grow_vine<A: Area>(a: &mut A, p: Pos, s: BlockState) -> bool {
    let hung = |a: &A, s: BlockState, k: &str| a.prop(s, k) == "true";
    if !SIDES.iter().any(|(k, _)| hung(a, s, k)) || a.prop(s, "stage") == "end" { return false; }
    let below = at2(p, 0, -1, 0);
    if !a.empty(below) { return false; }
    let mut free = true;
    for (k, d) in SIDES { if hung(a, s, k) && a.solid(at(p, d)) { free = false; } }
    let (mut n, stage) = (s, a.prop(s, "stage"));
    if free {
        let mut i = 1;
        while i < 3 && a.get(at2(p, 0, i, 0)).is_some_and(|u| u.block() == s.block() && a.prop(u, "stage") == stage) { i += 1; }
        if i > 2 || a.rnd(2) == 0 { n = a.with(s, "stage", if stage == "start" { "middle" } else { "end" }); }
    }
    let n = a.with(n, "up", "false");
    a.put(below, n);
    true
}

// ------------------------------------------------------------------ islas
#[derive(Deserialize)]
struct Shape { size: Pos, blocks: String }
#[derive(Deserialize)]
struct Kind { sea: bool, palettes: Vec<HashMap<char, String>>, trees: Vec<(String, i32)>, grasses: Vec<(String, i32)>, vines: Option<String> }
#[derive(Deserialize)]
struct Islands { shapes: Vec<Shape>, kinds: BTreeMap<String, Kind> }
static ISLANDS: LazyLock<Islands> = LazyLock::new(|| serde_json::from_str(include_str!("gen/islands.json")).expect("islas"));
/// (posición en el molde, letra)
static CELLS: LazyLock<Vec<Vec<(Pos, char)>>> = LazyLock::new(|| ISLANDS.shapes.iter().map(|s| {
    let ([w, _, d], mut i, mut n, mut out) = (s.size, 0, 0, vec![]);
    for c in s.blocks.chars() {
        if let Some(v) = c.to_digit(10) { n = n * 10 + v as i32; continue; }
        for _ in 0..n.max(1) { if c != '.' { out.push(([i % w, i / (w * d), i / w % d], c)); } i += 1; }
        n = 0;
    }
    out
}).collect());
fn weighted(l: &[(String, i32)], roll: impl FnOnce(i32) -> i32) -> Option<&str> {
    let total: i32 = l.iter().map(|x| x.1).sum();
    if total <= 0 { return None; }
    let mut r = roll(total);
    l.iter().find(|x| { r -= x.1; r < 0 }).map(|x| x.0.as_str())
}
/// `StructureTemplate.transform` sin pivote.
fn turn(p: Pos, mirror: i32, rot: i32) -> Pos {
    let (mut x, y, mut z) = (p[0], p[1], p[2]);
    if mirror == 1 { z = -z } else if mirror == 2 { x = -x }
    match rot { 1 => [-z, y, x], 2 => [-x, y, -z], 3 => [z, y, -x], _ => [x, y, z] }
}
#[derive(Debug, Clone)]
struct Island { kind: String, shape: i32, palette: i32, mirror: i32, rot: i32, pos: Pos, trees: Vec<i32>, tree: String }
impl Island {
    fn place(&self, p: Pos) -> Pos { at(self.pos, turn(p, self.mirror, self.rot)) }
}
impl StructurePiece for Island {
    fn bounding_box(&self) -> BoundingBox {
        let s = ISLANDS.shapes[self.shape as usize].size;
        let (a, b) = (self.place([0; 3]), self.place([s[0] - 1, s[1] - 1, s[2] - 1]));
        BoundingBox::new(std::array::from_fn(|i| a[i].min(b[i])), std::array::from_fn(|i| a[i].max(b[i])))
    }
    fn post_process(&self, cx: &mut dyn PieceContext) -> Result<(), StructureError> {
        let kind = &ISLANDS.kinds[&self.kind];
        let (clip, mut a) = (cx.chunk_box(), Piece(cx));
        let states: HashMap<char, BlockState> = kind.palettes[self.palette as usize].iter().filter_map(|(c, id)| Some((*c, a.make(id)?))).collect();
        let here = |p: Pos| (0..3).all(|i| p[i] >= clip.min[i] && p[i] <= clip.max[i]);
        let cells = &CELLS[self.shape as usize];
        for (p, c) in cells { if let Some(s) = states.get(c) { let p = self.place(*p); if here(p) { a.put(p, *s); } } }
        for (i, (p, c)) in cells.iter().enumerate().filter(|x| x.1.1.is_ascii_lowercase()) {
            let p = self.place(*p);
            if !here(p) { continue; }
            match c {
                'v' => if let Some(v) = kind.vines.as_deref().filter(|_| a.rnd(2) == 0).and_then(|v| a.make(v)) {
                    let mut s = v;
                    for (k, d) in FACES { if k != "down" && a.solid(at(p, d)) { s = a.with(s, k, "true"); } }
                    if s != v {
                        a.put(p, s);
                        let mut q = p;
                        for _ in 0..=a.rnd(8) {
                            let Some(s) = a.get(q).filter(|s| s.block() == v.block()) else { break };
                            grow_vine(&mut a, q, s);
                            q[1] -= 1;
                        }
                    }
                },
                'h' => if a.rnd(2) == 0 && let Some(g) = weighted(&kind.grasses, |n| a.rnd(n)).and_then(|g| a.make(g)) {
                    let soil = a.name_at(at2(p, 0, -1, 0));
                    if slimy_soil(&soil) || matches!(soil.as_str(), "minecraft:grass_block" | "minecraft:dirt") { a.put(p, g); }
                },
                _ => if self.trees.contains(&(i as i32)) { let _ = a.0.place_feature(&self.tree, p); },
            }
        }
        Ok(())
    }
    fn add_additional_save_data(&self, tag: &mut Compound) {
        let Tag::Compound(c) = nbt::map([("kind", nbt::s(&self.kind)), ("tree", nbt::s(&self.tree)), ("shape", Tag::Int(self.shape)), ("palette", Tag::Int(self.palette)), ("mirror", Tag::Int(self.mirror)),
            ("rot", Tag::Int(self.rot)), ("pos", Tag::IntArray(self.pos.to_vec())), ("trees", Tag::IntArray(self.trees.clone()))]) else { return };
        for (k, v) in c.iter() { tag.insert(k.clone(), v.clone()); }
    }
}
struct IslandType;
impl StructureType for IslandType {
    fn find_generation_point(&self, cx: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let name = cx.config().str("island")?;
        let kind = ISLANDS.kinds.get(&name)?;
        let c = cx.chunk();
        let mid = [c.x * 16 + 8, c.z * 16 + 8];
        let top = cx.base_height(mid[0], mid[1], HeightmapType::WorldSurfaceWg);
        let position = [mid[0], top, mid[1]];
        let r = cx.random();
        let (shape, rot) = (r.next_int_bound(ISLANDS.shapes.len() as i32), r.next_int_bound(4));
        let y = if kind.sea { (cx.sea_level() - 7).max(0) } else {
            let (dx, dz) = [(5, 5), (-5, 5), (-5, -5), (5, -5)][rot as usize];
            let (x, z) = (c.x * 16 + 7, c.z * 16 + 7);
            let low = [(0, 0), (0, dz), (dx, 0), (dx, dz)].into_iter().map(|(a, b)| cx.base_height(x + a, z + b, HeightmapType::WorldSurfaceWg) - 1).min()?;
            (low + 60 + cx.random().next_int_bound(50)).min(cx.max_y() - 20)
        };
        let r = cx.random();
        let (mirror, palette) = (r.next_int_bound(3), r.next_int_bound(kind.palettes.len() as i32));
        let tree = weighted(&kind.trees, |n| r.next_int_bound(n)).unwrap_or_default().to_owned();
        // hasta tres árboles; se eligen aquí para que salga lo mismo se genere el trozo que se genere antes
        let mut trees: Vec<i32> = CELLS[shape as usize].iter().enumerate().filter(|x| x.1.1 == 'a').map(|x| x.0 as i32).collect();
        for i in (1..trees.len()).rev() { trees.swap(i, r.next_int_bound(i as i32 + 1) as usize); }
        trees.retain(|_| r.next_boolean());
        trees.truncate(3);
        let island = Island { kind: name, shape, palette, mirror, rot, pos: [mid[0], y, mid[1]], trees, tree };
        Some(FoundStructure { position, pieces: vec![Arc::new(island)], ..Default::default() })
    }
    fn load_piece(&self, _meta: &dyn BlockMetadata, t: &Compound) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let bad = || StructureError::new(std::io::Error::other("isla guardada con datos que no valen"));
        let ints = |k: &str| match t.at(k) { Some(Tag::IntArray(v)) => v.clone(), _ => vec![] };
        let kind = t.str("kind").filter(|k| ISLANDS.kinds.contains_key(k)).ok_or_else(bad)?;
        let pos: Pos = ints("pos").try_into().map_err(|_| bad())?;
        let shape = (t.int("shape") as i32).clamp(0, ISLANDS.shapes.len() as i32 - 1);
        let palette = (t.int("palette") as i32).clamp(0, ISLANDS.kinds[&kind].palettes.len() as i32 - 1);
        Ok(Arc::new(Island { kind, shape, palette, mirror: t.int("mirror") as i32, rot: t.int("rot") as i32, pos, trees: ints("trees"), tree: t.str("tree").unwrap_or_default() }))
    }
}

// ------------------------------------------------------------------ árboles y hongos
struct Tags { air_leaves: TagKey, soil: TagKey, dirt: TagKey, replaceable: TagKey }
struct Tree(Tags);
struct Fungus(Tags);
struct Site<'a> { cx: &'a mut dyn FeatureContext, tags: &'a Tags, done: HashSet<Pos> }
impl Site<'_> {
    fn text(&self, k: &str) -> String { match self.cx.config().get(k) { Some(DatapackValue::Text(t)) => t.to_string(), _ => String::new() } }
    fn int(&self, k: &str) -> i32 { match self.cx.config().get(k) { Some(DatapackValue::Int(i)) => *i as i32, _ => 0 } }
    fn flag(&self, k: &str) -> bool { matches!(self.cx.config().get(k), Some(DatapackValue::Bool(true))) }
    fn state(&self, k: &str) -> Result<BlockState, FeatureError> {
        let (id, m) = (self.text(k), self.cx.metadata());
        m.key(&id).and_then(|b| m.default_state(b).ok()).ok_or_else(|| FeatureError::new(std::io::Error::other(format!("no hay bloque «{id}»"))))
    }
    fn air(&mut self, p: Pos) -> bool { self.cx.block(p).is_some_and(|b| self.cx.is_air(b)) }
    fn set(&mut self, p: Pos, s: BlockState) -> bool { self.cx.ensure_can_write(p) && self.cx.set_block(p, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) }
    /// Los árboles solo pisan aire y hojas.
    fn soft(&mut self, p: Pos, s: BlockState) {
        if (self.air(p) || self.cx.block_in_tag(p, self.tags.air_leaves) == Some(true)) && self.set(p, s) { self.done.insert(p); }
    }
    /// `updateLeaves`: cada hoja sabe a cuánto le queda el tronco.
    fn distances(&mut self) {
        let mut edge: Vec<Pos> = self.done.iter().copied().collect();
        edge.sort_unstable();
        for d in 1..=6 {
            let mut next = vec![];
            for p in edge {
                for (_, f) in FACES {
                    let q = at(p, f);
                    if d == 1 && self.done.contains(&q) { continue; }
                    let Some(s) = self.cx.block(q) else { continue };
                    let old = self.cx.metadata().property(s, "distance").ok().flatten().and_then(|v| v.parse::<i32>().ok());
                    if old.is_some_and(|o| o > d) && let Ok(n) = self.cx.metadata().with(s, "distance", &d.to_string()) { self.set(q, n); next.push(q); }
                }
            }
            edge = next;
        }
    }
}
impl FeatureType for Tree {
    fn place(&self, cx: &mut dyn FeatureContext, o: Pos) -> Result<bool, FeatureError> {
        let mut s = Site { cx, tags: &self.0, done: HashSet::new() };
        let (log, leaf, air) = (s.state("log")?, s.state("leaves")?, s.state("air")?);
        let vine = Some(s.state("vines")?).filter(|v| !s.cx.is_air(*v));
        let (base, more) = (s.int("base_height"), s.int("random_height"));
        let mut h = s.cx.random().next_int_bound(more.max(1)) + base;
        if s.flag("double") && s.cx.random().next_int_bound(10) == 0 { h *= 2; }
        let (lo, hi) = (s.cx.min_y().unwrap_or(-64), s.cx.max_y().unwrap_or(320));
        let below = at2(o, 0, -1, 0);
        if o[1] < lo + 1 || o[1] + h + 1 > hi || s.cx.block_in_tag(below, self.0.soil) != Some(true) { return Ok(false); }
        if s.cx.block_in_tag(below, self.0.dirt) == Some(true) && let Some(d) = s.cx.metadata().key("minecraft:dirt") { let d = s.cx.state(d); s.set(below, d); }
        for y in 0..h { s.soft(at2(o, 0, y, 0), log); }
        let t = at2(o, 0, h, 0);
        for i in 0..4 {
            let r: i32 = i + 1;
            for x in -r..=r { for z in -r..=r { if x.abs() + z.abs() <= r { s.soft(at2(t, x, -i, z), leaf); } } }
        }
        let t = at2(t, 0, -3, 0);
        let cross = |n: i32| [(n, 0), (-n, 0), (0, n), (0, -n)];
        let corner = |n: i32| [(n, n), (n, -n), (-n, n), (-n, -n)];
        for (x, z) in cross(4) { s.soft(at2(t, x, 0, z), air); }
        if vine.is_some() { for (x, z) in corner(1) { s.soft(at2(t, x, 0, z), air); } }
        let t = at2(t, 0, -1, 0);
        for (x, z) in cross(3) { s.soft(at2(t, x, 0, z), leaf); }
        if let Some(v) = vine {
            let t = at2(t, 0, -1, 0);
            let some = |s: &mut Site<'_>| {
                let mut r = v;
                for _ in 0..=s.cx.random().next_int_bound(3) { let k = SIDES[s.cx.random().next_int_bound(4) as usize].0; r = s.cx.metadata().with(r, k, "true").unwrap_or(r); }
                r
            };
            let up = |s: &Site<'_>, v: BlockState| s.cx.metadata().with(v, "up", "true").unwrap_or(v);
            for (x, z) in cross(3) { let r = some(&mut s); let r = up(&s, r); s.soft(at2(t, x, 0, z), r); }
            for (x, z) in corner(2) { let r = some(&mut s); let u = up(&s, r); s.soft(at2(t, x, 1, z), u); s.soft(at2(t, x, 0, z), r); }
        } else { for (x, z) in corner(1) { s.soft(at2(t, x, 0, z), leaf); } }
        s.distances();
        Ok(true)
    }
}
impl Fungus {
    fn free(s: &mut Site<'_>, p: Pos, plants: Option<TagKey>) -> bool {
        s.air(p) || s.cx.block_in_tag(p, s.tags.replaceable) == Some(true) || plants.is_some_and(|t| s.cx.block_in_tag(p, t) == Some(true))
    }
}
/// `HugeFungusFeature` de vanilla, con las reglas de suelo y altura de `SlimeFungusFeature`.
impl FeatureType for Fungus {
    fn place(&self, cx: &mut dyn FeatureContext, o: Pos) -> Result<bool, FeatureError> {
        let mut s = Site { cx, tags: &self.0, done: HashSet::new() };
        let (hat, stem, decor, air) = (s.state("hat")?, s.state("stem")?, s.state("decor")?, s.state("air")?);
        let planted = s.flag("planted");
        let ground = s.cx.block(at2(o, 0, -1, 0)).and_then(|b| s.cx.metadata().name(b.block()).ok().map(str::to_owned)).unwrap_or_default();
        let nylium = s.text("base").ends_with("nylium");
        if !slimy_soil(&ground) || nylium && !(ground.contains(":blood_") || ground.contains(":ichor_")) { return Ok(false); }
        let mut h = 4 + s.cx.random().next_int_bound(10);
        if s.cx.random().next_int_bound(12) == 0 { h *= 2; }
        if !planted && o[1] + h + 1 >= s.cx.max_y().unwrap_or(256) { return Ok(false); }
        let wide = !planted && s.cx.random().next_float() < 0.06;
        s.set(o, air);
        let plants = Some(self.0.air_leaves);
        let w = i32::from(wide);
        for x in -w..=w { for z in -w..=w {
            let corner = wide && x.abs() == w && z.abs() == w;
            for y in 0..h { let p = at2(o, x, y, z); if Self::free(&mut s, p, plants) && (planted || !corner || s.cx.random().next_float() < 0.1) { s.set(p, stem); } }
        } }
        let tall = (s.cx.random().next_int_bound(1 + h / 3) + 5).min(h);
        let from = h - tall;
        for y in from..=h {
            let mut r: i32 = if y < h - s.cx.random().next_int_bound(3) { 2 } else { 1 };
            if tall > 8 && y < from + 4 { r = 3; }
            if wide { r += 1; }
            for x in -r..=r { for z in -r..=r {
                let (ex, ez) = (x.abs() == r, z.abs() == r);
                let inside = !ex && !ez && y != h;
                let p = at2(o, x, y, z);
                if !Self::free(&mut s, p, None) { continue; }
                if y < from + 3 {
                    if !inside && (s.cx.block(at2(p, 0, -1, 0)).is_some_and(|b| b.block() == hat.block()) || s.cx.random().next_float() < 0.15) { s.set(p, hat); }
                    continue;
                }
                let (d, n) = if inside { (0.1, 0.2) } else if ex && ez { (0.01, 0.7) } else { (5.0e-4, 0.98) };
                if s.cx.random().next_float() < d { s.set(p, decor); } else if s.cx.random().next_float() < n { s.set(p, hat); }
            } }
        }
        Ok(true)
    }
}

// ------------------------------------------------------------------ bloques vivos
#[derive(Clone, Copy, PartialEq)]
enum Live { Sapling, Fungus, Propagule, Grass, Nylium, Vine, Bud, Bouncy, Sticky, Plant, EnderLeaves }
struct Alive { kind: Live, id: String }
/// Árboles por crecer: plantarlos pide el mundo entero, y se hace al acabar el tick.
static GROW: Mutex<Vec<(Option<mod_api::DimensionKey>, Pos, BlockState, String)>> = Mutex::new(vec![]);
fn foliage(id: &str) -> &str { short(id).split('_').next().unwrap_or("") }
fn grass_for(dirt: &str, foliage: &str) -> Option<String> {
    let d = match dirt { "minecraft:dirt" => "vanilla", d => d.strip_prefix("tconstruct:")?.strip_suffix("_slime_dirt")? };
    Some(format!("tconstruct:{foliage}_{d}_slime_grass"))
}
fn dirt_of(grass: &str) -> Option<String> {
    let d = grass.strip_prefix("tconstruct:")?.strip_suffix("_slime_grass")?.split('_').nth(1)?;
    Some(if d == "vanilla" { "minecraft:dirt".into() } else { format!("tconstruct:{d}_slime_dirt") })
}
impl Alive {
    fn sapling(&self, a: &mut Ticked<'_>, p: Pos, s: BlockState) {
        if self.kind != Live::Fungus && a.prop(s, "stage") == "0" { let n = a.with(s, "stage", "1"); a.put(p, n); return; }
        let f = foliage(&self.id);
        let feature = match self.kind {
            Live::Fungus => format!("tconstruct:{f}_slime_fungus"),
            Live::Propagule if a.rnd(100) < 85 => "tconstruct:ender_slime_tree_tall".into(),
            _ => format!("tconstruct:{f}_slime_tree"),
        };
        lock(&GROW).push((a.0.dimension(), p, s, feature));
    }
    /// `SlimeGrassBlock.growGrass`
    fn meadow(&self, a: &mut Ticked<'_>, p: Pos) {
        let (f, nether) = (foliage(&self.id), self.kind == Live::Nylium);
        'tries: for i in 0..128 {
            let mut t = at2(p, 0, 1, 0);
            for _ in 0..i / 16 {
                t = at2(t, a.rnd(3) - 1, (a.rnd(3) - 1) * a.rnd(3) / 2, a.rnd(3) - 1);
                let under = at2(t, 0, -1, 0);
                let soil = a.name_at(under);
                if a.solid(t) { continue 'tries; }
                if nether && let Some(g) = grass_for(&soil, f).and_then(|g| a.make(&g)) { a.put(under, g); continue 'tries; }
                if !soil.ends_with("_slime_grass") { continue 'tries; }
            }
            if !a.empty(t) { continue; }
            let n = a.rnd(32);
            let plant = if n == 0 && nether { "sapling" } else if n < 6 { "fern" } else { "tall_grass" };
            if slimy_soil(&a.name_at(at2(t, 0, -1, 0))) && let Some(s) = a.make(&format!("tconstruct:{f}_slime_{plant}")) { a.put(t, s); }
        }
    }
    /// Lo que sujeta una enredadera por cada lado, ahora mismo.
    fn held<H: LevelHost + ?Sized>(level: &H, p: Pos, s: BlockState) -> BlockState {
        let st = level.block_states();
        let up = level.block_state(at2(p, 0, 1, 0));
        let on = |s: BlockState, k: &str| st.property(s, k).ok().flatten() == Some("true");
        let full = |q: Pos| level.block_state(q).is_some_and(|b| st.is_solid(b).unwrap_or(false) && st.is_solid_render(b).unwrap_or(false));
        let leaves = up.is_some_and(|u| st.name(u.block()).is_ok_and(slimy_leaves));
        let mut n = s;
        if on(n, "up") && !full(at2(p, 0, 1, 0)) && !leaves { n = st.with(n, "up", "false").unwrap_or(n); }
        for (k, d) in SIDES {
            if !on(n, k) { continue; }
            let above = up.is_some_and(|u| u.block() == s.block() && on(u, k) && st.property(u, "stage").ok().flatten() != Some("end"));
            if !(full(at(p, d)) || leaves || above) { n = st.with(n, k, "false").unwrap_or(n); }
        }
        n
    }
    fn hanging<H: LevelHost + ?Sized>(level: &H, s: BlockState) -> bool { ["up", "north", "south", "east", "west"].iter().any(|k| level.block_states().property(s, k).ok().flatten() == Some("true")) }
}
fn view<R>(level: &LevelSide<'_>, f: impl FnOnce(&dyn LevelHost) -> R) -> R { match level { LevelSide::Server(l) => f(*l), LevelSide::Client(l) => f(*l) } }
#[mod_api::sunrise_part]
impl BlockPart for Alive {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut mod_api::RandomTickEvent) -> Flow {
        let (p, s): (Pos, _) = (xyz(event.pos), event.state);
        let light = level.raw_brightness(at2(p, 0, 1, 0), level.sky_darken().unwrap_or(0));
        let mut a = Ticked(level);
        match self.kind {
            Live::Sapling => if light >= 9 && a.rnd(7) == 0 { self.sapling(&mut a, p, s); },
            Live::Propagule => { if a.prop(s, "hanging") == "true" { return Flow::Continue; } if a.rnd(7) == 0 { self.sapling(&mut a, p, s); } }
            Live::Grass | Live::Nylium => {
                let up = at2(p, 0, 1, 0);
                let covered = a.get(up).is_some_and(|b| a.0.block_states().light_dampening(b).unwrap_or(0) >= 15) || a.0.fluid_state(up).is_some_and(|f| f.is_source()) ;
                if covered { if let Some(d) = dirt_of(&self.id).and_then(|d| a.make(&d)) { a.put(p, d); } }
                else if self.kind == Live::Grass && light >= 9 {
                    for _ in 0..4 {
                        let q = at2(p, a.rnd(3) - 1, a.rnd(5) - 3, a.rnd(3) - 1);
                        let Some(g) = grass_for(&a.name_at(q), foliage(&self.id)) else { continue };
                        let over = at2(q, 0, 1, 0);
                        if a.solid(over) || a.name_at(over) == "minecraft:water" { continue; }
                        if let Some(g) = a.make(&g) { a.put(q, g); }
                    }
                }
            }
            Live::Vine => {
                if SIDES.iter().any(|(k, _)| a.prop(s, k) == "true") { if a.rnd(4) == 0 { grow_vine(&mut a, p, s); } }
                else {
                    let leaves = slimy_leaves(&a.name_at(at2(p, 0, 1, 0)));
                    let mut n = s;
                    for (k, d) in SIDES { if (leaves || a.solid(at(p, d))) && a.rnd(6) == 0 { n = a.with(n, k, "true"); } }
                    if n != s { a.put(p, n); }
                }
            }
            Live::Bud => if a.rnd(5) == 0 {
                let (dir, d) = FACES[a.rnd(6) as usize];
                let q = at(p, d);
                let gem = self.id.strip_prefix("tconstruct:budding_").unwrap_or("").to_owned();
                let (old, now) = (a.get(q), a.name_at(q));
                let water = now == "minecraft:water" || old.is_some_and(|o| a.prop(o, "waterlogged") == "true");
                let next = match short(&now) {
                    _ if a.empty(q) || now == "minecraft:water" => format!("small_{gem}_bud"),
                    n if n == format!("small_{gem}_bud") => format!("medium_{gem}_bud"),
                    n if n == format!("medium_{gem}_bud") => format!("large_{gem}_bud"),
                    n if n == format!("large_{gem}_bud") => format!("{gem}_cluster"),
                    _ => return Flow::Cancel,
                };
                if let Some(b) = a.make(&format!("tconstruct:{next}")) { let b = a.with(b, "facing", dir); let b = a.with(b, "waterlogged", if water { "true" } else { "false" }); a.put(q, b); }
            },
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
    fn is_valid_bonemeal_target(&self, level: LevelSide, event: &mut mod_api::IsValidBonemealTargetEvent) -> Option<bool> {
        let p: Pos = xyz(event.pos);
        view(&level, |l| {
            let air = |q: Pos| l.block_state(q).and_then(|b| l.block_states().is_air(b)).unwrap_or(false);
            let is = |k: &str, v: &str| l.block_states().property(event.state, k).ok().flatten() == Some(v);
            Some(match self.kind {
                Live::Sapling | Live::Fungus => true,
                Live::Propagule => !(is("hanging", "true") && is("age", "4")),
                Live::Grass | Live::Nylium => air(at2(p, 0, 1, 0)),
                Live::EnderLeaves => air(at2(p, 0, -1, 0)),
                _ => return None,
            })
        })
    }
    fn is_bonemeal_success(&self, level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::IsBonemealSuccessEvent) {
        let hanging = level.block_states().property(event.state, "hanging").ok().flatten() == Some("true");
        event.success = match self.kind { Live::Sapling | Live::Propagule | Live::Fungus if !hanging => level.with_random(|r| r.next_float() < 0.45).unwrap_or(false), _ => true };
    }
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut mod_api::PerformBonemealEvent) {
        let (p, s): (Pos, _) = (xyz(event.pos), event.state);
        let mut a = Ticked(level);
        match self.kind {
            Live::Propagule if a.prop(s, "hanging") == "true" => { let n = a.prop(s, "age").parse::<i32>().unwrap_or(0) + 1; let s = a.with(s, "age", &n.min(4).to_string()); a.put(p, s); }
            Live::Sapling | Live::Fungus | Live::Propagule => self.sapling(&mut a, p, s),
            Live::Grass | Live::Nylium => self.meadow(&mut a, p),
            Live::EnderLeaves => if let Some(b) = a.make("tconstruct:ender_slime_sapling") { let b = a.with(b, "hanging", "true"); a.put(at2(p, 0, -1, 0), b); },
            _ => {}
        }
    }
    fn may_place_on(&self, level: LevelSide, event: &mut mod_api::MayPlaceOnEvent) -> Option<bool> {
        if !matches!(self.kind, Live::Sapling | Live::Fungus | Live::Propagule | Live::Plant) { return None; }
        view(&level, |l| l.block_states().name(event.ground.block()).ok().map(slimy_soil))
    }
    fn can_survive(&self, level: LevelSide, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        let p: Pos = xyz(event.pos);
        view(&level, |l| match self.kind {
            Live::Vine => Some(Self::hanging(l, Self::held(l, p, event.state))),
            Live::Propagule if l.block_states().property(event.state, "hanging").ok().flatten() == Some("true") => l.block_state(at2(p, 0, 1, 0)).map(|b| l.block_states().name(b.block()).is_ok_and(slimy_leaves)),
            Live::Sapling | Live::Fungus | Live::Propagule | Live::Plant => l.block_state(at2(p, 0, -1, 0)).map(|b| l.block_states().name(b.block()).is_ok_and(slimy_soil)),
            _ => None,
        })
    }
    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::UpdateShapeEvent) -> Option<BlockState> {
        if self.kind != Live::Vine || event.direction == mod_api::Direction::Down { return None; }
        let n = Self::held(level, xyz(event.pos), event.state);
        if Self::hanging(level, n) { Some(n) } else { level.block_state_id("minecraft:air") }
    }
    // el limo congelado y los bloques de limo
    fn fall_on(&self, _level: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::FallOnEvent<'_>) { if self.kind == Live::Bouncy { event.damage_multiplier = 0.0; } }
    fn bounce_restitution(&self, _level: LevelSide, event: &mut mod_api::BounceRestitutionEvent<'_>) { if self.kind == Live::Bouncy { event.factor = 1.0; } }
    fn is_slime_block(&self, _level: &dyn LevelHost, event: &mut mod_api::IsSlimeBlockEvent) { if self.kind == Live::Sticky { event.slime = true; } }
    fn is_sticky_block(&self, _level: &dyn LevelHost, event: &mut mod_api::IsStickyBlockEvent) { if self.kind == Live::Sticky { event.sticky = true; } }
    fn can_stick_to(&self, _level: &dyn LevelHost, event: &mut mod_api::CanStickToEvent) {
        if self.kind != Live::Sticky { return; }
        event.sticks = match short(&self.id) {
            "sky_slime" => true,
            "ichor_slime" => event.other.block() != event.state.block(),
            _ => event.other.block() == event.state.block(),
        };
    }
}
/// Los árboles que esperaban en este mundo.
pub fn grow(host: &mut dyn ServerHost, level: mod_api::LevelRef) {
    let here = Some(level.dimension());
    let due: Vec<_> = { let mut all = lock(&GROW); if all.is_empty() { return; } all.extract_if(.., |x| x.0.is_none() || x.0 == here).collect() };
    for (_, p, s, feature) in due {
        if level.block_state(host, p) != Some(s) { continue; }
        let Some(air) = host.block_key("minecraft:air").and_then(|b| host.block_states().default_state(b).ok()) else { return };
        let _ = level.set_block(host, p, air, BlockUpdateFlags::CLIENTS);
        let grown = level.place_feature(host, &feature, p);
        if !matches!(grown, Ok(true)) { log::debug!("{feature} no crece en {p:?}: {grown:?}"); let _ = level.set_block(host, p, s, BlockUpdateFlags::CLIENTS); }
    }
}
pub fn forget() { lock(&GROW).clear(); }

// ------------------------------------------------------------------ el color de las plantas
const FOLIAGE: [(&str, u32); 5] = [("earth", 0x8CD782), ("sky", 0x00F4DA), ("ichor", 0xD09800), ("ender", 0xA92DFF), ("blood", 0xB80000)];
/// `SlimeColorizer`: el tono depende del sitio y se repite cada 512 bloques; `far` es el desfase de hojas y enredaderas.
struct Tint { kind: usize, far: i32 }
impl mod_api::BlockTintSource for Tint {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 { 0xFF00_0000 | FOLIAGE[self.kind].1 }
    fn color_in_world(&self, _: &BlockState, _: &dyn BlockMetadata, _: &dyn mod_api::BlockAndTintGetter, p: Pos) -> u32 {
        let f = |v: i32| { let v = ((256.0 - f64::from((v + self.far).abs() % 512)) / 256.0).abs(); (v * 255.0) as usize / 4 };
        let (a, b) = (f(p[0]), f(p[2]));
        let i = (self.kind * 4096 + a.max(b) * 64 + a.min(b)) * 3;
        let m = include_bytes!("gen/foliage.bin");
        u32::from_be_bytes([255, m[i], m[i + 1], m[i + 2]])
    }
}
pub fn tints(event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>) {
    for (kind, (f, _)) in FOLIAGE.iter().enumerate() {
        let id = |n: &str| format!("tconstruct:{n}");
        let mut near: Vec<String> = ["vanilla", "earth", "sky", "ender", "ichor"].iter().map(|d| id(&format!("{f}_{d}_slime_grass"))).collect();
        near.extend([id(&format!("{f}_slime_fern")), id(&format!("{f}_slime_tall_grass")), id(&format!("potted_{f}_slime_fern"))]);
        let mut far = vec![id(&format!("{f}_slime_leaves"))];
        if matches!(*f, "sky" | "ender") { far.push(id(&format!("{f}_slime_vine"))); }
        for (l, o) in [(near, 0), (far, 128)] { event.sources.register(vec![mod_api::TintLayer::Source(Arc::new(Tint { kind, far: o }))], l); }
    }
}

/// Las semillas de hierba de limo, sobre tierra o sobre enredaderas de vanilla.
pub struct Seeds(pub &'static str);
#[mod_api::sunrise_part]
impl mod_api::ItemPart for Seeds {
    fn use_on(&self, mut host: HostSide, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = &mut host else { return None };
        let host: &mut dyn ServerHost = &mut **host;
        let (p, pos) = (host.player(event.player)?, event.pos);
        let level = p.level(host)?;
        let old = level.block_state(host, pos)?;
        let name = host.block_states().name(old.block()).ok()?.to_owned();
        let vines = match self.0 { "sky" => Some("tconstruct:sky_slime_vine"), "ender" => Some("tconstruct:ender_slime_vine"), _ => None };
        let id = if name == "minecraft:vine" { vines?.to_owned() } else { grass_for(&name, self.0)? };
        let new = {
            let st = host.block_states();
            let mut new = st.default_state(host.block_key(&id)?).ok()?;
            for (k, _) in FACES { if let Ok(Some(v)) = st.property(old, k) { new = st.with(new, k, v).unwrap_or(new); } }
            new
        };
        let _ = level.set_block(host, pos, new, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        level.play_sound(host, "minecraft:block.slime_block.place", pos.map(|v| f64::from(v) + 0.5), mod_api::SoundSource::Blocks, 1.0, 1.0, None);
        if p.is_creative(host) != Some(true) && let Some(l) = host.living(p.into()) { let _ = l.set_hand_item(host, event.hand, event.stack.clone().shrink(1)); }
        Some(InteractionResult::SuccessServer)
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.register_structure_type("island", IslandType);
    let text = |k: &str| DatapackField::required(k, DatapackFieldKind::Text { max_len: 128 });
    let int = |k: &str| DatapackField::required(k, DatapackFieldKind::Int { min: 0, max: 64 });
    let flag = |k: &str| DatapackField::with_default(k, DatapackFieldKind::Bool, DatapackValue::Bool(false));
    let air = || DatapackField::with_default("air", DatapackFieldKind::Text { max_len: 128 }, DatapackValue::Text("minecraft:air".into()));
    let mut tags = |leaves: &str| Tags { air_leaves: r.tag_key(leaves), soil: r.tag_key("tconstruct:slimy_soil"), dirt: r.tag_key("minecraft:dirt"), replaceable: r.tag_key("minecraft:replaceable") };
    let (tree, fungus) = (Tree(tags("minecraft:leaves")), Fungus(tags("tconstruct:slimy_fungus_can_grow_through")));
    r.register_feature_type("slime_tree", vec![text("leaves"), text("log"), text("vines"), int("base_height"), int("random_height"), flag("double"), air()], tree);
    r.register_feature_type("slime_fungus", vec![text("hat"), text("stem"), text("decor"), text("base"), text("through"), flag("planted"), air()], fungus);
    let mut part = |id: String, kind: Live| { let id = format!("tconstruct:{id}"); let k = r.block_key(&id); r.block_part(k, Alive { kind, id }); };
    for f in ["earth", "sky", "ender", "blood", "ichor"] {
        let nether = matches!(f, "blood" | "ichor");
        part(format!("{f}_slime_sapling"), if nether { Live::Fungus } else if f == "ender" { Live::Propagule } else { Live::Sapling });
        for d in ["vanilla", "earth", "sky", "ender", "ichor"] { part(format!("{f}_{d}_slime_grass"), if nether { Live::Nylium } else { Live::Grass }); }
        part(format!("{f}_slime_fern"), Live::Plant);
        part(format!("{f}_slime_tall_grass"), Live::Plant);
        if f != "blood" { part(format!("{f}_congealed_slime"), Live::Bouncy); part(format!("budding_{f}_slime_crystal"), Live::Bud); }
    }
    for v in ["sky", "ender"] { part(format!("{v}_slime_vine"), Live::Vine); }
    for s in ["sky", "ender", "ichor"] { part(format!("{s}_slime"), Live::Sticky); }
    part("ender_slime_leaves".into(), Live::EnderLeaves);
    for f in ["earth", "sky", "ender", "blood", "ichor"] { let k = r.item_key(&format!("tconstruct:{f}_slime_grass_seeds")); r.item_part(k, Seeds(f)); }
}
