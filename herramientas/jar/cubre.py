"""Qué funciones de bloque del juego existen y cuáles hace ya cada comportamiento nuestro. Lo usan traduce.py e informe.py."""
HACE = {"useWithoutItem": "tocarlo con la mano", "useItemOn": "usar un objeto en él", "entityInside": "lo que hace al tocarlo o atravesarlo",
        "stepOn": "lo que hace al pisarlo", "fallOn": "caer encima", "neighborChanged": "reaccionar a redstone o vecinos", "randomTick": "crecer o cambiar con el tiempo",
        "tick": "acciones programadas", "animateTick": "partículas y sonidos de ambiente", "onProjectileHit": "que le dé un proyectil", "attack": "golpearlo",
        "newBlockEntity": "guardar cosas o datos dentro", "getSignal": "dar señal de redstone", "getAnalogOutputSignal": "señal para comparadores",
        "performBonemeal": "polvo de hueso", "playerWillDestroy": "algo especial al romperlo", "isFlammable": "arder", "getFlammability": "arder",
        "updateShape": "cambiar o caerse según lo que tenga al lado", "canSurvive": "dónde puede colocarse", "setPlacedBy": "algo especial al colocarlo"}
TODO = set(HACE); CUBRE = {"PuertaDoble": TODO, "PuertaEnrollable": TODO, "VallaApilable": {"updateShape", "neighborChanged"}, "CambiaConHerramienta": {"useItemOn"},
    "PuertaConSonido": {"useWithoutItem", "neighborChanged"}, "Dana": {"entityInside"}, "Enciende": {"useWithoutItem", "useItemOn", "neighborChanged"},
    "Guarda": {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal", "tick"}, "CambiaDibujo": {"useWithoutItem"}, "MeteObjeto": {"useItemOn"}, "Rellena": {"useItemOn"},
    "Persiana": {"useWithoutItem", "useItemOn", "neighborChanged"}}
# Lo mismo para las piezas sueltas (`piezas/<modulo>.json`), de bloques y de objetos. Las tijeras no descuentan nada: si el mod
# les cambia algo, falta.
PIEZA = {"horno": {"useWithoutItem", "newBlockEntity", "getAnalogOutputSignal"}, "placa": {"entityInside", "tick", "getSignal", "canSurvive", "updateShape"},
         "pista": {"appendHoverText"}, "arco_normal": {"use", "releaseUsing"}, "cubo": {"use", "useOn", "interactLivingEntity", "finishUsingItem", "getBurnTime"}}
