#![allow(dead_code,unused_imports,unexpected_cfgs)]
mod layout; mod input_mode { #[derive(Clone,Copy,PartialEq,Debug)] pub enum InputMode { Touch, Pad, KeyboardMouse } }
mod custom; pub use custom::CustomButton; pub use layout::*;
mod keybinds { pub const MAPPINGS:&[(&str,&str,&str)]=&[]; pub fn key_code(t:&str)->Option<()>{ t.strip_prefix("key.keyboard.").map(|_|()) } pub fn mouse_button(t:&str)->Option<()>{ t.strip_prefix("key.mouse.").map(|_|()) } }
mod log { macro_rules! aviso { ($($t:tt)*) => { eprintln!($($t)*) } } pub(crate) use aviso as warn; }
fn main(){ let a:Vec<String>=std::env::args().collect(); let h=std::path::Path::new(&a[2]);
 let st=if a[3]=="goy"{ControlStyle::GoyControl}else{ControlStyle::Mcpe};
 let f=h.join("sunrise-touch.json");
 match a[1].as_str(){
  "nuevo"=>{ let mut s=Settings::default_for_style(st); s.select_preset(h,st,"default"); }
  "elige"=>{ let mut s=Settings::load_from(&f); println!("{:?}",Settings::list_presets(h,st).iter().map(|p|(p.name.clone(),p.description.clone())).collect::<Vec<_>>()); s.select_preset(h,st,&a[4]);
     println!("{} {:?} {}",s.preset_id,s.control_style,s.custom_buttons.len()); }
  _=>{ let s=Settings::load_from(&f); for (i,r) in s.layouts.iter().enumerate(){ for p in r{ if p.visible_in_game{ println!("{} . {:?}",i,p.rect(2.2)); } } for b in &s.custom_buttons{ println!("{} {} [{}] {:?} {}",i,b.label().replace(' ',"_"),b.key,b.layouts[i].rect(2.2),b.layouts[i].visible_in_game); } } }
 }}
