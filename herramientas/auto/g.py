"""G(partida)("orden") manda una orden al juego abierto (socket de lab/xdg) y devuelve su JSON.
Órdenes: command X, screen, interact x y z, click-slot N [right|shift], inventory, screenshot ruta, quit…"""
import json, os, socket, time

LAB = os.environ.get('LAB', '/home/user/lab')


class G:
    def __init__(self, partida):
        for _ in range(600):
            try:
                s = socket.socket(socket.AF_UNIX)
                s.connect(f'{LAB}/xdg/{partida}.sock')
                break
            except OSError:
                time.sleep(0.5)
        self.f = s.makefile('rw')

    def __call__(self, orden):
        self.f.write(orden + '\n')
        self.f.flush()
        r = self.f.readline()
        try:
            return json.loads(r)
        except ValueError:
            return {'raw': r}
