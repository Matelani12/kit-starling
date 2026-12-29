#!/bin/bash
# formas4.sh DIR : reglas que cobran, reglas mal hechas y vueltas sin fin.
cd /home/user/lab; D=$1; rm -rf $D; mkdir -p $D/game/sunrise-mods; C=command
cat > $D/game/sunrise-mods/puente-reglas.json <<'J'
{"reglas":[
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"falta"},"paga":{"prueba_magia:aura":5},"suma":{"nadie:cosa":1}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"lleno"},"paga":{"prueba_magia:aura":5},"suma":{"puente:comida":3}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"caro"},"paga":{"prueba_magia:aura":5,"prueba_clima:sed":3},"suma":{"puente:niveles":1}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"bien"},"paga":{"prueba_magia:aura":5},"suma":{"puente:niveles":2,"prueba_clima:sed":3}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"vida"},"suma":{"puente:vida":-100}},
 {"al_ocurrir":"prueba_magia:hechizo","si":{"elemento":"raro"},"efectos":{"nadie:efecto":{"segundos":3}}},
 {"al_ocurrir":"prueba_clima:cambio","suma":{"prueba_clima:temperatura":1}},
 {"al_ocurrir":"prueba_clima:cambio","suma":{"prueba_clima:temperatura":10}},
 {"al_ocurrir":"prueba_magia:hechizo","suma":{"prueba_clima:temperatura":100},"si":{"elemento":"bucle"}},
 {"al_ocurrir":"prueba_magia:hechizo","sumar":{"x:y":1}}
],"apagar":["prueba_reglas:poder_da_sed"]}
J
v="command magia ver"; x="command xp query @s levels"; k="command clima ver"; L="command magia lanza"
MODS="puente prueba_magia prueba_clima prueba_reglas" scripts/partida.sh $D FORMAS "$C tp @s 1000.5 201 1008.5" "sleep 2" "$C fill 995 199 995 1012 199 1012 minecraft:stone" "$C tp @s 1003.5 200 1008.5" "$C puente reglas" \
 "$L falta nada" "$v" "$L lleno nada" "$v" "$L caro nada" "$v" "$x" "$L bien nada" "$v" "$x" "$k" "$L caro nada" "$v" "$x" "$k" "$L raro nada" "$L vida nada" "sleep 1" "$C data get entity @s Health" "$L bucle nada" "$k" "$C puente" > logs/$D.ctl.txt
grep -hE "\[(magia|clima|puente)\]|panick|experience levels|following entity" $D/home/logs/latest.log | sed -E 's/^\[[0-9:]+\] \[[^]]*\]: //' | grep -v "  \(puente\|prueba\)\|Tipos\|Funciones\|Detalle" > logs/$D.formas.txt
