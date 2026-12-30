// node graba.js IDIOMA DESDE HASTA CARPETA [paso]
const {chromium}=require('playwright'),fs=require('fs'),[,,id,d,h,dir,paso]=process.argv;
const T={en:{g1:'You have lots of mods.',g2:"But they don't talk to each other.",lema:'Connect your mods',m1:'Different mods, different mechanics.',m2:'Now they work together.',nuevo:'NEW',
conv:['Turn one thing into another','The converter block turns coal, fluids or energy into mana, heat… and back.'],
jug:['Link what you carry','Mana, thirst, health, effects: pick what it takes and what it gives. No typing.'],
dat:["Connect mods that don't know Puente",'Look at the block, tap the number that changes and name it. Done.'],
bot:['Made for phones','Turn mod keys into buttons on the screen.'],
lista:['Links recipes from different mods','In English and Spanish','Free and open source'],para:'For Starling · by Matelani12',aviso:'Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.'},es:{g1:'Tienes muchos mods.',g2:'Pero no se hablan entre ellos.',lema:'Conecta tus mods',m1:'Distintos mods, distintas mecánicas.',m2:'Ahora trabajan juntos.',nuevo:'NUEVO',
conv:['Cambia una cosa por otra','El bloque conversor convierte carbón, líquidos o energía en maná, calor… y al revés.'],
jug:['Une lo que llevas','Maná, sed, vida, efectos: elige qué te quita y qué te da. Sin escribir nada.'],
dat:['Conecta mods que no conocen Puente','Mira el bloque, toca el número que cambia y ponle nombre. Listo.'],
bot:['Hecho para el teléfono','Convierte las teclas de los mods en botones de la pantalla.'],
lista:['Une recetas de distintos mods','En español y en inglés','Gratis y de código abierto'],para:'Para Starling · por Matelani12',aviso:'No es un producto oficial de Minecraft. No está aprobado por Mojang ni Microsoft, ni asociado con ellos.'}}[id];
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1920,height:1080}});
fs.writeFileSync(`m_${id}_${d}.html`,fs.readFileSync('montaje.html','utf8').replace('TEXTOS',JSON.stringify(T)));
await p.route('http://v.local/**',r=>r.fulfill({path:__dirname+new URL(r.request().url()).pathname}));await p.goto(`http://v.local/m_${id}_${d}.html`);
const l=[];for(let i=0;i<75;i++)l.push(`a/${String(i).padStart(3,'0')}.jpg`);for(let i=0;i<90;i++)l.push(`b/${String(i).padStart(3,'0')}.jpg`);
for(const n of 'conv0 conv1 conv3 jug2 jug3 jug4 jug5 jug6 dat0 dat1 dat2 dat3 bot1 bot2 bot3'.split(' '))l.push(n+'.jpg');
await p.evaluate(l=>carga(l),l);fs.mkdirSync(dir,{recursive:true});
for(let f=+d;f<+h;f+=+(paso||1)){const u=await p.evaluate(t=>{pinta(t);return c.toDataURL('image/jpeg',.93)},f/30);fs.writeFileSync(`${dir}/${String(f).padStart(5,'0')}.jpg`,Buffer.from(u.slice(23),'base64'))}
await b.close()})();
