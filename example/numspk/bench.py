import numpy as np, time
a = (np.arange(1000000) % 1000).astype(float); b = a.copy(); r = a.copy()
# cada prueba se repite 10 veces y se apunta la mejor, como en bench.sb
def mide(nombre, f, veces=100):
    mejor = float("inf")
    for vuelta in range(10):
        t = time.perf_counter()
        for k in range(veces): f()
        mejor = min(mejor, time.perf_counter() - t)
    print(nombre, round(mejor * 1000), "ms")
mide("a + b     ", lambda: np.add(a, b, out=r))
mide("total     ", lambda: a.sum())
mide("producto  ", lambda: a @ b)
mide("raíz      ", lambda: np.sqrt(a, out=r))
x = (np.arange(250000) % 7).astype(float).reshape(500, 500)
mide("matmul 500", lambda: x @ x, 1)
