#!/bin/bash
# b.sh SRC NAME: compila y enseña los primeros errores
cd /home/user/lab; timeout 590 scripts/build.sh "$1" "$2" >/dev/null 2>&1; r=$?; grep -E "^Built|previous error" logs/b-$2.log
[ $r = 0 ] || python3 -I -c '
import json,glob,sys,os
f=max(glob.glob("/root/.cache/sunrise-mod/work/*/build.log"),key=os.path.getmtime); seen=0
for l in open(f):
    if l.startswith("{"):
        m=json.loads(l).get("message")
        if m and m.get("level")=="error" and m.get("spans") and seen<6: print(m["rendered"][:700]); seen+=1
'
