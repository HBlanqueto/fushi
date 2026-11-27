# fit.py FILE [v0 v1]: fit a motion sampled as lines "t value" (t in ms).
# v0, v1 default to the first and last values. Prints t10/t50/t90/settle (progress 0.1/0.5/0.9/0.98, linear
# interpolation between samples), then three fits with their rms error in value units:
#   bezier  CSS cubic-bezier(x1,y1,x2,y2) from start ts over duration D (all free)
#   easeout cubic-bezier(0,0,x2,1) family, ts and D free
#   spring  damped spring from rest, start ts, natural frequency w0 (rad/s) and damping ratio z free;
#           also as SwiftUI/BK Spring(duration = 2*pi/w0, bounce = 1 - z) when z <= 1
import sys, math
rows = [tuple(map(float, l.split()[:2])) for l in open(sys.argv[1]) if l.strip() and not l.startswith('#')]
T = [r[0] for r in rows]; V = [r[1] for r in rows]
v0 = float(sys.argv[2]) if len(sys.argv) > 3 else V[0]; v1 = float(sys.argv[3]) if len(sys.argv) > 3 else V[-1]
P = [(v - v0) / (v1 - v0) for v in V]

def cross(q):
    for i in range(1, len(P)):
        if (P[i - 1] - q) * (P[i] - q) <= 0 and P[i] != P[i - 1]:
            return T[i - 1] + (q - P[i - 1]) / (P[i] - P[i - 1]) * (T[i] - T[i - 1])
    return float('nan')
settle = next((T[i] for i in range(len(P)) if all(abs(1 - p) <= 0.02 for p in P[i:])), float('nan'))
print(f'samples {len(P)}, {v0:g} -> {v1:g}; t10 {cross(.1):.1f} t50 {cross(.5):.1f} t90 {cross(.9):.1f} settle(2%) {settle:.1f} ms')

def bez(x1, y1, x2, y2, x):
    if x <= 0: return 0.0
    if x >= 1: return 1.0
    lo, hi = 0.0, 1.0
    for _ in range(40):
        s = (lo + hi) / 2; xs = 3 * (1 - s) ** 2 * s * x1 + 3 * (1 - s) * s * s * x2 + s ** 3
        lo, hi = (s, hi) if xs < x else (lo, s)
    s = (lo + hi) / 2
    return 3 * (1 - s) ** 2 * s * y1 + 3 * (1 - s) * s * s * y2 + s ** 3

def spring(w, z, t):
    if t <= 0: return 0.0
    if z < 1:
        wd = w * math.sqrt(1 - z * z)
        return 1 - math.exp(-z * w * t) * (math.cos(wd * t) + z * w / wd * math.sin(wd * t))
    if z == 1: return 1 - math.exp(-w * t) * (1 + w * t)
    r1 = -w * (z - math.sqrt(z * z - 1)); r2 = -w * (z + math.sqrt(z * z - 1))
    return 1 - (r2 * math.exp(r1 * t) - r1 * math.exp(r2 * t)) / (r2 - r1)

def rms(f):
    return math.sqrt(sum((f(t) - p) ** 2 for t, p in zip(T, P)) / len(P)) * abs(v1 - v0)

def nm(f, x0, steps):  # Nelder-Mead
    n = len(x0); pts = [list(x0)] + [[x0[j] + (steps[j] if j == i else 0) for j in range(n)] for i in range(n)]
    val = [f(p) for p in pts]
    for _ in range(600):
        o = sorted(range(n + 1), key=lambda i: val[i]); pts = [pts[i] for i in o]; val = [val[i] for i in o]
        c = [sum(p[j] for p in pts[:-1]) / n for j in range(n)]
        r = [c[j] + (c[j] - pts[-1][j]) for j in range(n)]; fr = f(r)
        if fr < val[0]:
            e = [c[j] + 2 * (c[j] - pts[-1][j]) for j in range(n)]; fe = f(e)
            pts[-1], val[-1] = (e, fe) if fe < fr else (r, fr)
        elif fr < val[-2]: pts[-1], val[-1] = r, fr
        else:
            k = [c[j] + 0.5 * (pts[-1][j] - c[j]) for j in range(n)]; fk = f(k)
            if fk < val[-1]: pts[-1], val[-1] = k, fk
            else:
                pts = [pts[0]] + [[pts[0][j] + 0.5 * (p[j] - pts[0][j]) for j in range(n)] for p in pts[1:]]; val = [f(p) for p in pts]
    i = min(range(n + 1), key=lambda i: val[i]); return pts[i], val[i]

ts0 = T[next(i for i, p in enumerate(P) if abs(p) > 0.02)] if any(abs(p) > 0.02 for p in P) else T[0]
D0 = max(1.0, settle - ts0) if settle == settle else T[-1] - ts0
best = None
for g in [(0.25, 0.1, 0.25, 1), (0.42, 0, 0.58, 1), (0, 0, 0.58, 1), (0.3, 0, 0.2, 1)]:
    def fb(p):
        x1, y1, x2, y2, ts, D = p
        if not (0 <= x1 <= 1 and 0 <= x2 <= 1 and D > 1): return 1e9
        return rms(lambda t: bez(x1, y1, x2, y2, (t - ts) / D))
    r = nm(fb, list(g) + [ts0 - 6, D0 * 1.1], [0.1, 0.1, 0.1, 0.1, 5, 20])
    if best is None or r[1] < best[1]: best = r
x1, y1, x2, y2, ts, D = best[0]
print(f'bezier  cubic-bezier({x1:.2f}, {y1:.2f}, {x2:.2f}, {y2:.2f}) start {ts:.1f} ms, duration {D:.1f} ms; rms {best[1]:.2f}')
def fe(p):
    x2, ts, D = p
    if not (0 <= x2 <= 1 and D > 1): return 1e9
    return rms(lambda t: bez(0, 0, x2, 1, (t - ts) / D))
r = nm(fe, [0.58, ts0 - 6, D0 * 1.1], [0.1, 5, 20])
print(f'easeout cubic-bezier(0, 0, {r[0][0]:.2f}, 1) start {r[0][1]:.1f} ms, duration {r[0][2]:.1f} ms; rms {r[1]:.2f}')
best = None
for z0 in (0.6, 0.85, 1.0, 1.3):
    def fs(p):
        w, z, ts = p
        if w <= 0 or z <= 0.05: return 1e9
        return rms(lambda t: spring(w, z, (t - ts) / 1000))
    r = nm(fs, [25.0, z0, ts0 - 6], [5, 0.1, 5])
    if best is None or r[1] < best[1]: best = r
w, z, ts = best[0]
extra = f' = Spring(duration {2 * math.pi / w * 1000:.0f} ms, bounce {1 - z:.2f})' if z <= 1 else ''
print(f'spring  w0 {w:.1f} rad/s, zeta {z:.2f}, start {ts:.1f} ms{extra}; rms {best[1]:.2f}')
import os
if os.environ.get('Z'):  # env Z=zeta: spring with that damping ratio fixed (Z=1: critically damped)
    zf = float(os.environ['Z'])
    def fz(p):
        w, ts = p
        return 1e9 if w <= 0 else rms(lambda t: spring(w, zf, (t - ts) / 1000))
    r = nm(fz, [25.0, ts0 - 6], [5, 5])
    print(f'spring  zeta fixed {zf:g}: w0 {r[0][0]:.1f} rad/s, start {r[0][1]:.1f} ms; rms {r[1]:.2f}')
if os.environ.get('W'):  # env W=w0,zeta: rms of that spring with only the start free
    wf, zf = map(float, os.environ['W'].split(','))
    r = nm(lambda p: rms(lambda t: spring(wf, zf, (t - p[0]) / 1000)), [ts0 - 6], [5])
    print(f'spring  given w0 {wf:g} zeta {zf:g}: start {r[0][0]:.1f} ms; rms {r[1]:.2f}')
