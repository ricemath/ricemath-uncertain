"""Reference values for src/line_bayes.rs (route O: Python only, no Rust code).

Writes tests/fixtures/line_bayes.json. Version 1. Seed 20261224.
Three parts:
  closed:  exact data (sx = sy = 0, no limit): the posterior mean and variance of the slope and
           of sigma^2 by exact rational arithmetic (derived: slope variance S / ((n - 6) Sxx),
           sigma^2 mean S / (n - 6)).
  grid:    sx = 0 with measured points and upper limits: the product over the points of
           N(y; a + b x, s2 + sy^2) or Phi((u - a - b x) / sqrt(s2 + sy^2)), integrated on a
           grid over (a, b, ln s2) with the flat prior of s2 (Jacobian s2).
  chain:   the first 50 sweeps of the sampler of the task text, written again here with its own
           xoshiro256** / SplitMix64 / Box-Muller, errors in both variables, one correlation
           and two upper limits.
"""
import json
import math
import random
from fractions import Fraction

rng0 = random.Random(20261224)
M64 = (1 << 64) - 1


def dy(k, d):
    return rng0.randint(-k, k) / d


class Gen:
    def __init__(self, seed):
        st = seed

        def sm():
            nonlocal st
            st = (st + 0x9E3779B97F4A7C15) & M64
            z = st
            z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M64
            z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M64
            return z ^ (z >> 31)

        self.s = [sm(), sm(), sm(), sm()]
        self.spare = None

    def u64(self):
        s = self.s
        rot = lambda v, k: ((v << k) | (v >> (64 - k))) & M64
        r = (rot((s[1] * 5) & M64, 7) * 9) & M64
        t = (s[1] << 17) & M64
        s[2] ^= s[0]; s[3] ^= s[1]; s[1] ^= s[2]; s[0] ^= s[3]
        s[2] ^= t
        s[3] = rot(s[3], 45)
        return r

    def uni(self):
        return ((self.u64() >> 11) + 1) / 9007199254740992.0

    def norm(self):
        if self.spare is not None:
            z, self.spare = self.spare, None
            return z
        u1 = self.uni(); u2 = self.uni()
        r = math.sqrt(-2.0 * math.log(u1)); t = 2.0 * math.pi * u2
        self.spare = r * math.sin(t)
        return r * math.cos(t)

    def chi2(self, m):
        s = 0.0
        for _ in range(m // 2):
            s += math.log(self.uni())
        out = -2.0 * s
        if m % 2:
            z = self.norm(); out += z * z
        return out

    def gam(self, j):
        s = 0.0
        for _ in range(j):
            s += math.log(self.uni())
        return -s

    def trunc(self, t):
        if t >= 0:
            while True:
                z = self.norm()
                if z < t:
                    return z
        h = -t
        g = (h + math.sqrt(h * h + 4)) / 2
        while True:
            v = h - math.log(self.uni()) / g
            u2 = self.uni()
            if u2 <= math.exp(-(v - g) ** 2 / 2):
                return -v


def sweeps(x, y, sx, sy, rho, ul, K, seed, nsweep):
    n = len(x)
    g = Gen(seed)
    mx = sum(x) / n
    sxx0 = sum((a - mx) ** 2 for a in x)
    my = sum(y) / n
    beta = sum((x[i] - mx) * (y[i] - my) for i in range(n)) / sxx0
    alpha = my - beta * mx
    s2 = sum((y[i] - alpha - beta * x[i]) ** 2 for i in range(n)) / (n - 2)
    xi = list(x); eta = list(y); yv = list(y)
    lab = [i % K for i in range(n)]
    pi = [1.0 / K] * K; mu = [mx] * K; tau2 = [sxx0 / n] * K
    mu0 = mx; u2 = sxx0 / n; w2 = sxx0 / n
    out = []
    for _ in range(nsweep):
        for i in range(n):
            if ul[i]:
                yv[i] = eta[i] + sy[i] * g.trunc((y[i] - eta[i]) / sy[i])
        for i in range(n):
            if sx[i] == 0:
                xi[i] = x[i]; continue
            k = lab[i]; sxy = rho[i] * sx[i] * sy[i]; om = 1 - rho[i] ** 2
            px = 1 / (sx[i] ** 2 * om)
            xh = x[i] + sxy / sy[i] ** 2 * (eta[i] - yv[i]) if sy[i] > 0 else x[i]
            S = 1 / (px + beta ** 2 / s2 + 1 / tau2[k])
            m = S * (xh * px + beta * (eta[i] - alpha) / s2 + mu[k] / tau2[k])
            xi[i] = m + math.sqrt(S) * g.norm()
        for i in range(n):
            if sy[i] == 0:
                eta[i] = yv[i]; continue
            sxy = rho[i] * sx[i] * sy[i]; om = 1 - rho[i] ** 2
            py = 1 / (sy[i] ** 2 * om)
            sh = sxy * (xi[i] - x[i]) / sx[i] ** 2 if sx[i] > 0 else 0.0
            E = 1 / (py + 1 / s2)
            m = E * ((yv[i] + sh) * py + (alpha + beta * xi[i]) / s2)
            eta[i] = m + math.sqrt(E) * g.norm()
        for i in range(n):
            lw = [math.log(pi[k]) - 0.5 * math.log(tau2[k]) - 0.5 * (xi[i] - mu[k]) ** 2 / tau2[k] for k in range(K)]
            b = max(lw); w = [math.exp(l - b) for l in lw]; t = sum(w)
            u = g.uni(); c = 0.0; pick = K - 1
            for k in range(K):
                c += w[k] / t
                if c >= u:
                    pick = k; break
            lab[i] = pick
        mxi = sum(xi) / n; me = sum(eta) / n
        sxx = sum((a - mxi) ** 2 for a in xi)
        sxe = sum((xi[i] - mxi) * (eta[i] - me) for i in range(n))
        beta = sxe / sxx + math.sqrt(s2 / sxx) * g.norm()
        alpha = me + math.sqrt(s2 / n) * g.norm() - beta * mxi
        r = sum((eta[i] - alpha - beta * xi[i]) ** 2 for i in range(n))
        s2 = r / g.chi2(n - 2)
        nk = [0] * K; sk = [0.0] * K
        for i in range(n):
            nk[lab[i]] += 1; sk[lab[i]] += xi[i]
        gs = [g.gam(nk[k] + 1) for k in range(K)]
        pi = [v / sum(gs) for v in gs]
        for k in range(K):
            sm = 1 / (1 / u2 + nk[k] / tau2[k])
            mu[k] = sm * (mu0 / u2 + sk[k] / tau2[k]) + math.sqrt(sm) * g.norm()
        ss = [0.0] * K
        for i in range(n):
            ss[lab[i]] += (xi[i] - mu[lab[i]]) ** 2
        for k in range(K):
            tau2[k] = (w2 + ss[k]) / g.chi2(nk[k] + 1)
        mu0 = sum(mu) / K + math.sqrt(u2 / K) * g.norm()
        u2 = (w2 + sum((m - mu0) ** 2 for m in mu)) / g.chi2(K + 1)
        w2 = g.chi2(K + 3) / (1 / u2 + sum(1 / t for t in tau2))
        out.append([alpha, beta, s2])
    return out


def closed():
    n = 24
    x = [Fraction(i, 2) + Fraction(rng0.randint(-3, 3), 8) for i in range(n)]
    y = [Fraction(1) + Fraction(3, 4) * x[i] + Fraction(rng0.randint(-8, 8), 8) for i in range(n)]
    mx = sum(x) / n; my = sum(y) / n
    sxx = sum((a - mx) ** 2 for a in x)
    b = sum((x[i] - mx) * (y[i] - my) for i in range(n)) / sxx
    a = my - b * mx
    S = sum((y[i] - a - b * x[i]) ** 2 for i in range(n))
    return {"x": [float(v) for v in x], "y": [float(v) for v in y], "n": n,
            "slope_mean": float(b), "intercept_mean": float(a),
            "slope_var": float(S / ((n - 6) * sxx)), "sigma2_mean": float(S / (n - 6))}


def grid():
    n = 10
    x = [float(i) for i in range(n)]
    sy = [0.5 + rng0.randint(0, 2) / 4 for _ in range(n)]
    y = [1.0 + 0.5 * x[i] + dy(8, 8) for i in range(n)]
    ul = [False] * n
    for i in (3, 8):
        ul[i] = True; y[i] = 1.0 + 0.5 * x[i] + 1.0
    def ll(a, b, s2):
        t = 0.0
        for i in range(n):
            v = s2 + sy[i] ** 2; mu = a + b * x[i]; sd = math.sqrt(v)
            if ul[i]:
                t += math.log(max(0.5 * math.erfc(-(y[i] - mu) / sd / math.sqrt(2)), 1e-300))
            else:
                t += -0.5 * math.log(2 * math.pi * v) - 0.5 * (y[i] - mu) ** 2 / v
        return t
    As = [-3 + 6 * i / 60 for i in range(61)]
    Bs = [0.0 + 1.0 * i / 60 for i in range(61)]
    Ls = [math.log(0.0025) + (math.log(16.0) - math.log(0.0025)) * i / 60 for i in range(61)]
    W = []
    for a in As:
        for b in Bs:
            for l in Ls:
                s2 = math.exp(l)
                W.append((ll(a, b, s2) + l, a, b, s2))  # + l: Jacobian of ln s2
    mx_ = max(w[0] for w in W)
    tot = sum(math.exp(w[0] - mx_) for w in W)
    def mom(f):
        m = sum(math.exp(w[0] - mx_) * f(w) for w in W) / tot
        v = sum(math.exp(w[0] - mx_) * (f(w) - m) ** 2 for w in W) / tot
        return m, math.sqrt(v)
    ma, sa = mom(lambda w: w[1]); mb, sb = mom(lambda w: w[2]); ms, ss = mom(lambda w: math.sqrt(w[3]))
    return {"x": x, "y": y, "sy": sy, "upper": ul, "alpha": [ma, sa], "beta": [mb, sb], "sigma": [ms, ss]}


def chain():
    n = 12
    x = [i * 0.5 + dy(3, 8) for i in range(n)]
    sx = [0.25 + rng0.randint(0, 4) / 8 for _ in range(n)]
    sy = [0.25 + rng0.randint(0, 4) / 8 for _ in range(n)]
    y = [1.0 + 0.75 * x[i] + dy(8, 8) + sy[i] * dy(4, 8) for i in range(n)]
    rho = [0.0] * n
    rho[2] = 0.375
    ul = [False] * n
    for i in (5, 9):
        ul[i] = True; rho[i] = 0.0; y[i] += 0.5
    seed = 20261224
    ch = sweeps(x, y, sx, sy, rho, ul, 3, seed, 50)
    return {"x": x, "y": y, "sx": sx, "sy": sy, "rho": rho, "upper": ul, "seed": seed,
            "components": 3, "chain": ch}


out = {"generator": "gen_line_bayes.py", "version": 1, "precision": "binary64 (Python floats)",
       "date": "2026-12-24", "tolerance_chain_rel": 1e-8, "closed": closed(), "grid": grid(), "chain": chain()}
json.dump(out, open("tests/fixtures/line_bayes.json", "w"), indent=1)
