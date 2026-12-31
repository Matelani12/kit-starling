#!/bin/bash
# jp.sh DIR CLASE [METODO] : javap limpio; con METODO, solo su código y sin ruido
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS; cd "$1"
if [ -z "$3" ]; then javap -p -cp . "$2" 2>/dev/null | sed -E 's/net\.minecraft\.([a-z]+\.)*//g; s/[a-z]+(\.[a-z]+)+\.([A-Z])/\2/g' | grep -v 'Compiled\|lambda' | cut -c1-170
else javap -p -c -cp . "$2" 2>/dev/null | awk -v m=" $3(" 'index($0,m)&&/;$/{p=1} p{print} /^$/{p=0}' | sed -E 's/^ +[0-9]+: //; s/#[0-9]+(, +[0-9]+)? *//; s/net\/minecraft\/([a-z]+\/)*//g; s/\/\/ (Method|Field|InterfaceMethod|class|String) /\1 /' | grep -vE '^(aload|dup|pop|checkcast|astore)' | cut -c1-150; fi
