for m in puente puente_prueba; do
  python3 /home/user/lab/scripts/comprobar.py /home/user/lab /home/user/puente-starling/entrega/$m-0.1.0.smod --build > /home/user/lab/logs/and-$m.log 2>&1
  echo "$m exit $?"
done
echo FIN
