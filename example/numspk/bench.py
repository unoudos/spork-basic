import numpy as np, time
a = (np.arange(1000000) % 1000).astype(float); b = a.copy(); r = a.copy()
def mide(nombre, f, veces=100):
    t = time.time()
    for k in range(veces): f()
    print(nombre, int((time.time() - t) * 1000), "ms")
mide("a + b     ", lambda: np.add(a, b, out=r))
mide("total     ", lambda: a.sum())
mide("producto  ", lambda: a @ b)
mide("raíz      ", lambda: np.sqrt(a, out=r))
x = (np.arange(250000) % 7).astype(float).reshape(500, 500)
mide("matmul 500", lambda: x @ x, 1)
