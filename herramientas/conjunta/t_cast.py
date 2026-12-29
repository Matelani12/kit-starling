import sys; sys.argv=['','ML']; sys.path.insert(0,'/home/user/kit-starling/herramientas/auto'); sys.dont_write_bytecode=True
exec(open('/home/user/kit-starling/herramientas/auto/exp.py').read())
lava(); print(melt('minecraft:gold_ingot'), cast('minecraft:iron_ingot'))
