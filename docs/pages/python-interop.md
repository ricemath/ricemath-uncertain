# Python: use values of uncertainties and pint

Many Python users hold their values in the packages `uncertainties` or `pint`. The module `pyrmathuncertain.interop` takes these values and gives them back. The two packages are not required. Install them with `pip install pyrmathuncertain[interop]`.

Names of pint (`magnitude`, `units`) are not checked against pint.

## Take a ufloat in

`from_ufloat` takes any object with `nominal_value` and `std_dev`.

```python
from pyrmathuncertain.interop import from_ufloat

value = from_ufloat(some_ufloat)
```

`from_ufloats` keeps the correlations when `uncertainties` can be imported. If not, the values are independent.

## Give a ufloat back

`to_ufloat` needs the package `uncertainties`. If it is not installed, it raises ImportError.

```python
from pyrmathuncertain.interop import to_ufloat

back = to_ufloat(value)
```

## Show a value in a notebook

A value shows as Latex and as Html in Jupyter. You can also pick a form with a format text: `.1u`, `.2u`, `S`, `L`, `P`, `e`. An unknown text raises ValueError.

```python
value = Uncertain(0.2, 0.01)
format(value, ".1u")   # 0.20+/-0.01
format(value, ".1uS")  # 0.20(1)
format(value, ".2u")   # 0.200+/-0.010
```

These display methods are on the ctypes value type. The compiled module has no display methods yet.
