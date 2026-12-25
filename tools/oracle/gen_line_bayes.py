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
from collections.abc import Callable
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

rng0 = random.Random(20261224)  # noqa: S311 - fixed seed, not for security
M64 = (1 << 64) - 1


def dy(k: int, d: int) -> float:
    """Return a dyadic number."""
    return rng0.randint(-k, k) / d


class Gen:
    """xoshiro256** seeded by SplitMix64, with Box-Muller normals."""

    def __init__(self, seed: int) -> None:
        """Seed the four state words from SplitMix64."""
        st = seed

        def sm() -> int:
            nonlocal st
            st = (st + 0x9E3779B97F4A7C15) & M64
            z = st
            z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M64
            z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M64
            return z ^ (z >> 31)

        self.s = [sm(), sm(), sm(), sm()]
        self.spare = None

    def u64(self) -> int:
        """Return the next 64-bit word."""
        s = self.s

        def rot(v: int, k: int) -> int:
            return ((v << k) | (v >> (64 - k))) & M64
        r = (rot((s[1] * 5) & M64, 7) * 9) & M64
        t = (s[1] << 17) & M64
        s[2] ^= s[0]
        s[3] ^= s[1]
        s[1] ^= s[2]
        s[0] ^= s[3]
        s[2] ^= t
        s[3] = rot(s[3], 45)
        return r

    def uni(self) -> float:
        """Return a uniform number in (0, 1]."""
        return ((self.u64() >> 11) + 1) / 9007199254740992.0

    def norm(self) -> float:
        """Return a standard normal number (Box-Muller, with a spare)."""
        if self.spare is not None:
            z, self.spare = self.spare, None
            return z
        u1 = self.uni()
        u2 = self.uni()
        r = math.sqrt(-2.0 * math.log(u1))
        t = 2.0 * math.pi * u2
        self.spare = r * math.sin(t)
        return r * math.cos(t)

    def chi2(self, m: int) -> float:
        """Return a chi-square number with m degrees of freedom."""
        s = 0.0
        for _ in range(m // 2):
            s += math.log(self.uni())
        out = -2.0 * s
        if m % 2:
            z = self.norm()
            out += z * z
        return out

    def gam(self, j: int) -> float:
        """Return a Gamma(j, 1) number."""
        s = 0.0
        for _ in range(j):
            s += math.log(self.uni())
        return -s

    def trunc(self, t: float) -> float:
        """Return a standard normal number below t."""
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


class Sampler:
    """The Gibbs sampler of the task text, sweep by sweep."""

    def __init__(  # noqa: PLR0913, PLR0917 - the data, the mixture size and the seed
        self, x: list[float], y: list[float], sx: list[float], sy: list[float],
        rho: list[float], ul: list[bool], K: int, seed: int,
    ) -> None:
        """Start from the least-squares line and K equal components."""
        n = len(x)
        self.x, self.y, self.sx, self.sy, self.rho, self.ul = x, y, sx, sy, rho, ul
        self.n, self.K, self.g = n, K, Gen(seed)
        mx = sum(x) / n
        sxx0 = sum((a - mx) ** 2 for a in x)
        my = sum(y) / n
        self.beta = sum((x[i] - mx) * (y[i] - my) for i in range(n)) / sxx0
        self.alpha = my - self.beta * mx
        self.s2 = sum((y[i] - self.alpha - self.beta * x[i]) ** 2 for i in range(n)) / (n - 2)
        self.xi = list(x)
        self.eta = list(y)
        self.yv = list(y)
        self.lab = [i % K for i in range(n)]
        self.pi = [1.0 / K] * K
        self.mu = [mx] * K
        self.tau2 = [sxx0 / n] * K
        self.mu0 = mx
        self.u2 = sxx0 / n
        self.w2 = sxx0 / n

    def step_limits(self) -> None:
        """Draw the censored y values."""
        for i in range(self.n):
            if self.ul[i]:
                self.yv[i] = self.eta[i] + self.sy[i] * self.g.trunc(
                    (self.y[i] - self.eta[i]) / self.sy[i])

    def step_xi(self) -> None:
        """Draw the true x values."""
        x, sx, sy, rho, eta, yv = self.x, self.sx, self.sy, self.rho, self.eta, self.yv
        for i in range(self.n):
            if sx[i] == 0:
                self.xi[i] = x[i]
                continue
            k = self.lab[i]
            sxy = rho[i] * sx[i] * sy[i]
            px = 1 / (sx[i] ** 2 * (1 - rho[i] ** 2))
            xh = x[i] + sxy / sy[i] ** 2 * (eta[i] - yv[i]) if sy[i] > 0 else x[i]
            S = 1 / (px + self.beta ** 2 / self.s2 + 1 / self.tau2[k])
            m = S * (xh * px + self.beta * (eta[i] - self.alpha) / self.s2
                     + self.mu[k] / self.tau2[k])
            self.xi[i] = m + math.sqrt(S) * self.g.norm()

    def step_eta(self) -> None:
        """Draw the true y values."""
        x, sx, sy, rho, xi, yv = self.x, self.sx, self.sy, self.rho, self.xi, self.yv
        for i in range(self.n):
            if sy[i] == 0:
                self.eta[i] = yv[i]
                continue
            sxy = rho[i] * sx[i] * sy[i]
            py = 1 / (sy[i] ** 2 * (1 - rho[i] ** 2))
            sh = sxy * (xi[i] - x[i]) / sx[i] ** 2 if sx[i] > 0 else 0.0
            E = 1 / (py + 1 / self.s2)
            m = E * ((yv[i] + sh) * py + (self.alpha + self.beta * xi[i]) / self.s2)
            self.eta[i] = m + math.sqrt(E) * self.g.norm()

    def step_labels(self) -> None:
        """Draw the component labels."""
        K, xi = self.K, self.xi
        for i in range(self.n):
            lw = [math.log(self.pi[k]) - 0.5 * math.log(self.tau2[k])
                  - 0.5 * (xi[i] - self.mu[k]) ** 2 / self.tau2[k] for k in range(K)]
            b = max(lw)
            w = [math.exp(v - b) for v in lw]
            t = sum(w)
            u = self.g.uni()
            c = 0.0
            pick = K - 1
            for k in range(K):
                c += w[k] / t
                if c >= u:
                    pick = k
                    break
            self.lab[i] = pick

    def step_line(self) -> None:
        """Draw slope, intercept and sigma squared."""
        n, xi, eta, g = self.n, self.xi, self.eta, self.g
        mxi = sum(xi) / n
        me = sum(eta) / n
        sxx = sum((a - mxi) ** 2 for a in xi)
        sxe = sum((xi[i] - mxi) * (eta[i] - me) for i in range(n))
        self.beta = sxe / sxx + math.sqrt(self.s2 / sxx) * g.norm()
        self.alpha = me + math.sqrt(self.s2 / n) * g.norm() - self.beta * mxi
        r = sum((eta[i] - self.alpha - self.beta * xi[i]) ** 2 for i in range(n))
        self.s2 = r / g.chi2(n - 2)

    def step_mixture(self) -> None:
        """Draw the weights, means and variances of the components."""
        K, g, xi, lab = self.K, self.g, self.xi, self.lab
        nk = [0] * K
        sk = [0.0] * K
        for i in range(self.n):
            nk[lab[i]] += 1
            sk[lab[i]] += xi[i]
        gs = [g.gam(nk[k] + 1) for k in range(K)]
        self.pi = [v / sum(gs) for v in gs]
        for k in range(K):
            sm = 1 / (1 / self.u2 + nk[k] / self.tau2[k])
            self.mu[k] = (sm * (self.mu0 / self.u2 + sk[k] / self.tau2[k])
                          + math.sqrt(sm) * g.norm())
        ss = [0.0] * K
        for i in range(self.n):
            ss[lab[i]] += (xi[i] - self.mu[lab[i]]) ** 2
        for k in range(K):
            self.tau2[k] = (self.w2 + ss[k]) / g.chi2(nk[k] + 1)

    def step_hyper(self) -> None:
        """Draw the hyper-parameters."""
        K, g = self.K, self.g
        self.mu0 = sum(self.mu) / K + math.sqrt(self.u2 / K) * g.norm()
        self.u2 = (self.w2 + sum((m - self.mu0) ** 2 for m in self.mu)) / g.chi2(K + 1)
        self.w2 = g.chi2(K + 3) / (1 / self.u2 + sum(1 / t for t in self.tau2))

    def sweep(self) -> list[float]:
        """Run one sweep and return [alpha, beta, s2]."""
        self.step_limits()
        self.step_xi()
        self.step_eta()
        self.step_labels()
        self.step_line()
        self.step_mixture()
        self.step_hyper()
        return [self.alpha, self.beta, self.s2]


def sweeps(  # noqa: PLR0913, PLR0917 - the data, the mixture size, the seed and the length
    x: list[float], y: list[float], sx: list[float], sy: list[float], rho: list[float],
    ul: list[bool], K: int, seed: int, nsweep: int,
) -> list[list[float]]:
    """Return the first nsweep sweeps."""
    st = Sampler(x, y, sx, sy, rho, ul, K, seed)
    return [st.sweep() for _ in range(nsweep)]


def closed() -> dict:
    """Return the closed-form part."""
    n = 24
    x = [Fraction(i, 2) + Fraction(rng0.randint(-3, 3), 8) for i in range(n)]
    y = [Fraction(1) + Fraction(3, 4) * x[i] + Fraction(rng0.randint(-8, 8), 8) for i in range(n)]
    mx = sum(x) / n
    my = sum(y) / n
    sxx = sum((a - mx) ** 2 for a in x)
    b = sum((x[i] - mx) * (y[i] - my) for i in range(n)) / sxx
    a = my - b * mx
    S = sum((y[i] - a - b * x[i]) ** 2 for i in range(n))
    return {"x": [float(v) for v in x], "y": [float(v) for v in y], "n": n,
            "slope_mean": float(b), "intercept_mean": float(a),
            "slope_var": float(S / ((n - 6) * sxx)), "sigma2_mean": float(S / (n - 6))}


def grid() -> dict:
    """Return the grid-integration part."""
    n = 10
    x = [float(i) for i in range(n)]
    sy = [0.5 + rng0.randint(0, 2) / 4 for _ in range(n)]
    y = [1.0 + 0.5 * x[i] + dy(8, 8) for i in range(n)]
    ul = [False] * n
    for i in (3, 8):
        ul[i] = True
        y[i] = 1.0 + 0.5 * x[i] + 1.0

    def ll(a: float, b: float, s2: float) -> float:
        t = 0.0
        for i in range(n):
            v = s2 + sy[i] ** 2
            mu = a + b * x[i]
            sd = math.sqrt(v)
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
            for ln_s2 in Ls:
                s2 = math.exp(ln_s2)
                W.append((ll(a, b, s2) + ln_s2, a, b, s2))  # + ln_s2: Jacobian of ln s2
    mx_ = max(w[0] for w in W)
    tot = sum(math.exp(w[0] - mx_) for w in W)

    def mom(f: Callable[[tuple], float]) -> tuple[float, float]:
        m = sum(math.exp(w[0] - mx_) * f(w) for w in W) / tot
        v = sum(math.exp(w[0] - mx_) * (f(w) - m) ** 2 for w in W) / tot
        return m, math.sqrt(v)
    ma, sa = mom(itemgetter(1))
    mb, sb = mom(itemgetter(2))
    ms, ss = mom(lambda w: math.sqrt(w[3]))
    return {"x": x, "y": y, "sy": sy, "upper": ul, "alpha": [ma, sa], "beta": [mb, sb],
            "sigma": [ms, ss]}


def chain() -> dict:
    """Return the sampler part."""
    n = 12
    x = [i * 0.5 + dy(3, 8) for i in range(n)]
    sx = [0.25 + rng0.randint(0, 4) / 8 for _ in range(n)]
    sy = [0.25 + rng0.randint(0, 4) / 8 for _ in range(n)]
    y = [1.0 + 0.75 * x[i] + dy(8, 8) + sy[i] * dy(4, 8) for i in range(n)]
    rho = [0.0] * n
    rho[2] = 0.375
    ul = [False] * n
    for i in (5, 9):
        ul[i] = True
        rho[i] = 0.0
        y[i] += 0.5
    seed = 20261224
    ch = sweeps(x, y, sx, sy, rho, ul, 3, seed, 50)
    return {"x": x, "y": y, "sx": sx, "sy": sy, "rho": rho, "upper": ul, "seed": seed,
            "components": 3, "chain": ch}


out = {"generator": "gen_line_bayes.py", "version": 1, "precision": "binary64 (Python floats)",
       "date": "2026-12-24", "tolerance_chain_rel": 1e-8, "closed": closed(), "grid": grid(),
       "chain": chain()}
with Path("tests/fixtures/line_bayes.json").open("w") as fh:
    json.dump(out, fh, indent=1)
