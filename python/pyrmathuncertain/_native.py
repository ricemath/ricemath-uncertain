"""Load the C library and declare its complete ABI."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

from ._library_error import LibraryNotFoundError

rm_uncertain_mc_fn = c.CFUNCTYPE(
    c.c_double, c.POINTER(c.c_double), c.c_size_t, c.c_void_p
)


class FitStats(c.Structure):
    """Fit statistics in header field order."""

    _fields_ = [("chi2", c.c_double), ("dof", c.c_size_t), ("scale", c.c_double)]


class FormatOptions(c.Structure):
    """Text options in header field order."""

    _fields_ = [(n, c.c_int32) for n in ("digits", "style", "exponent", "always_sign")]


class CombineStats(c.Structure):
    """Weighted mean statistics in header field order."""

    _fields_ = [
        ("mean", c.c_double),
        ("u_internal", c.c_double),
        ("chi2", c.c_double),
        ("dof", c.c_size_t),
        ("birge_ratio", c.c_double),
        ("u_external", c.c_double),
    ]


class BcesStats(c.Structure):
    """BCES means and intrinsic variance in header field order."""

    _fields_ = [
        ("mean_x", c.c_double),
        ("mean_y", c.c_double),
        ("intrinsic_variance", c.c_double),
    ]


class RatioIntervalStruct(c.Structure):
    """Ratio interval in header field order."""

    _fields_ = [("kind", c.c_int32), ("low", c.c_double), ("high", c.c_double)]


class LineScatterFit(c.Structure):
    """Scatter fit result in header field order."""

    _fields_ = [("intrinsic_sd", c.c_double), ("chi2", c.c_double), ("dof", c.c_size_t)]


class LineScatterMlFit(c.Structure):
    """Maximum-likelihood scatter result in header field order."""

    _fields_ = [(n, c.c_double) for n in ("intrinsic_sd", "intrinsic_variance")] + [
        ("intrinsic_variance_sd", c.c_double),
        ("ln_likelihood", c.c_double),
    ]


class LineBayesOptions(c.Structure):
    """Options of the Bayesian line fit in header field order."""

    _fields_ = [
        (n, c.c_size_t) for n in ("components", "burn_in", "samples", "thin")
    ] + [("seed", c.c_uint64)]


class LineBayesFit(c.Structure):
    """Bayesian line fit result in header field order."""

    _fields_ = [
        ("scatter_mean", c.c_double),
        ("scatter_sd", c.c_double),
        ("samples", c.c_size_t),
    ]


class MonteCarloResult(c.Structure):
    """Monte Carlo output in header field order."""

    _fields_ = [(name, c.c_double) for name in ("mean", "std_dev", "low", "high")] + [
        ("samples", c.c_size_t)
    ]


def _text_groups(
    handle: type[c.c_void_p], double: type[c.c_double], size: type[c.c_size_t]
) -> list[tuple[str, list[object]]]:
    """Prototypes of the text and weighted mean functions."""
    doubles, i32, stats = c.POINTER(double), c.c_int32, c.POINTER(CombineStats)
    options, text, sizes = (
        c.POINTER(FormatOptions),
        c.POINTER(c.c_uint8),
        c.POINTER(size),
    )
    return [
        ("format", [double, double, options, text, size, sizes]),
        ("format_f32", [c.c_float, c.c_float, options, text, size, sizes]),
        ("parse", [c.c_char_p, size, i32, doubles, doubles, c.POINTER(i32), sizes]),
        ("weighted_mean weighted_mean_scaled", [doubles, doubles, size, stats]),
        ("combine_work_len", [size, sizes]),
        ("weighted_mean_correlated", [doubles, doubles, size, doubles, size, stats]),
        ("weights_of_mean", [doubles, size, doubles]),
        (
            "agrees_within",
            [double, double, double, double, double, double, c.POINTER(i32)],
        ),
        ("weighted_mean_of", [c.POINTER(handle), size, c.POINTER(handle), stats]),
    ]


def _module_file() -> str | None:
    """Return the path of the compiled module file, found without importing it."""
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    return None if spec is None else spec.origin


def load() -> c.CDLL:
    """Load the selected shared library and set every function prototype."""
    filename = {
        "darwin": "libricemath_uncertain_capi.dylib",
        "win32": "ricemath_uncertain_capi.dll",
    }.get(sys.platform, "libricemath_uncertain_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_UNCERTAIN_LIB")
    module_file = _module_file()
    if configured is not None:
        selected = configured
    elif bundled.is_file():
        selected = str(bundled)
    elif fallback.is_file() or module_file is None:
        selected = str(fallback)
    else:
        selected = module_file
    try:
        lib = c.CDLL(selected)
    except OSError as error:
        message = (
            f"Cannot load the C library {selected!r}; tried in order: "
            f"RICEMATH_UNCERTAIN_LIB={configured!r}, installed wheel library: {bundled}, "
            f"repository default: {fallback}, compiled module file: {module_file}"
        )
        raise LibraryNotFoundError(message) from error
    handle, double, size = c.c_void_p, c.c_double, c.c_size_t
    output, doubles, handles = c.POINTER(handle), c.POINTER(double), c.POINTER(handle)
    five = [doubles] * 5
    tail = [doubles, doubles, c.POINTER(FitStats)]
    groups = [
        ("new", [double, double, output]),
        ("exact", [double, output]),
        ("exact_i64", [c.c_int64, output]),
        (
            (
                "clone neg exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt "
                "sin cos tan asin acos atan "
                "sinh cosh tanh asinh acosh atanh "
                "abs erf erfc gamma"
            ),
            [handle, output],
        ),
        ("add sub mul div pow atan2 hypot", [handle, handle, output]),
        ("nominal std_dev variance", [handle, doubles]),
        ("covariance correlation derivative", [handle, handle, doubles]),
        ("log powf", [handle, double, output]),
        ("powi", [handle, c.c_int32, output]),
        ("correlated_values", [doubles, doubles, size, handles]),
        ("covariance_matrix", [handles, size, doubles]),
        (
            "monte_carlo",
            [
                handles,
                size,
                rm_uncertain_mc_fn,
                handle,
                size,
                c.c_uint64,
                c.POINTER(MonteCarloResult),
            ],
        ),
        ("fit_work_len_normal", [size, c.POINTER(size)]),
        ("fit_work_len_gls", [size, size, c.POINTER(size)]),
        (
            "fit_line_weighted",
            [doubles, doubles, doubles, size, c.c_int32, *tail],
        ),
        (
            "fit_line_york",
            [doubles, doubles, doubles, doubles, doubles, size, c.c_int32, *tail],
        ),
        (
            "fit_polynomial",
            [
                doubles,
                doubles,
                doubles,
                size,
                size,
                c.c_int32,
                doubles,
                doubles,
                doubles,
                size,
                c.POINTER(FitStats),
            ],
        ),
        (
            "fit_linear_model fit_gls",
            [
                doubles,
                size,
                doubles,
                doubles,
                size,
                c.c_int32,
                doubles,
                doubles,
                doubles,
                size,
                c.POINTER(FitStats),
            ],
        ),
        (
            "fit_line_bces",
            [*five, size, c.c_int32, doubles, doubles, c.POINTER(BcesStats)],
        ),
        ("line_chi2 line_ln_likelihood", [*five, size, doubles, double, doubles]),
        (
            "fit_line_scatter",
            [*five, size, doubles, doubles, c.POINTER(LineScatterFit)],
        ),
        (
            "line_scatter_at_chi2",
            [*five, size, double, doubles, doubles, c.POINTER(LineScatterFit)],
        ),
        (
            "fit_line_scatter_ml",
            [*five, size, doubles, doubles, c.POINTER(LineScatterMlFit)],
        ),
        ("line_bayes_work_len", [size, size, c.POINTER(size)]),
        (
            "fit_line_bayes",
            [
                *five,
                c.POINTER(c.c_uint8),
                size,
                c.POINTER(LineBayesOptions),
                doubles,
                size,
                doubles,
                size,
                doubles,
                doubles,
                c.POINTER(LineBayesFit),
            ],
        ),
        ("line_predict", [doubles, doubles, double, doubles, doubles]),
        ("ratio_interval", [double] * 6 + [c.POINTER(RatioIntervalStruct)]),
        ("ratio_interval_of", [handle, handle, double, c.POINTER(RatioIntervalStruct)]),
        ("fit_parameters", [doubles, doubles, size, handles]),
        *_text_groups(handle, double, size),
    ]
    for names, arguments in groups:
        for name in names.split():
            function = getattr(lib, f"rm_uncertain_{name}")
            function.argtypes, function.restype = arguments, c.c_int32
    lib.rm_uncertain_free.argtypes, lib.rm_uncertain_free.restype = [handle], None
    lib.rm_uncertain_status_name.argtypes = [c.c_int32]
    lib.rm_uncertain_status_name.restype = c.c_char_p
    lib.rm_uncertain_version.argtypes, lib.rm_uncertain_version.restype = [], c.c_char_p
    return lib


lib = load()
