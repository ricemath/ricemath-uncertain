# Worked examples

Each example starts from a task of daily work.
Each one shows the Rust code, the Python code and the printed result.

## Find the area of a board

A board is 10.0 m long, with a standard deviation of 0.5 m.
It is 3.0 m wide, with a standard deviation of 0.2 m.

```rust
use ricemath_uncertain::Uncertain;

fn main() -> Result<(), ricemath_uncertain::UncertainError> {
    let length = Uncertain::new(10.0, 0.5)?; // m
    let width = Uncertain::new(3.0, 0.2)?; // m
    let area = &length * &width;
    println!(
        "area = {:.2} m2, standard deviation = {:.2} m2",
        area.nominal(),
        area.std_dev()
    );
    Ok(())
}
```

```python
from pyrmathuncertain import Uncertain

length = Uncertain(10.0, 0.5)  # m
width = Uncertain(3.0, 0.2)  # m
area = length * width
print(f"area = {area.nominal:.2f} m2, standard deviation = {area.std_dev:.2f} m2")
```

```text
area = 30.00 m2, standard deviation = 2.50 m2
```

You can report the area as 30.00 m2, with a spread of 2.50 m2.

## Find the natural log of a ratio

A ratio of two counts is 2.0, with a standard deviation of 0.125.
The ratio has no unit.

```rust
use ricemath_uncertain::Uncertain;

fn main() -> Result<(), ricemath_uncertain::UncertainError> {
    let ratio = Uncertain::new(2.0, 0.125)?; // dimensionless
    let logarithm = ratio.ln();
    println!(
        "ln(ratio) = {:.4} +/- {:.4}",
        logarithm.nominal(),
        logarithm.std_dev()
    );
    Ok(())
}
```

```python
from pyrmathuncertain import Uncertain

ratio = Uncertain(2.0, 0.125)  # dimensionless
logarithm = ratio.ln()
print(f"ln(ratio) = {logarithm.nominal:.4f} +/- {logarithm.std_dev:.4f}")
```

```text
ln(ratio) = 0.6931 +/- 0.0625
```

The log of the ratio is 0.6931, with a spread of 0.0625.

## Find the side of a square plate from its area

A square plate has an area of 16.0 m2, with a standard deviation of 0.4 m2.
Its side is the square root of the area.

```rust
use ricemath_uncertain::Uncertain;

fn main() -> Result<(), ricemath_uncertain::UncertainError> {
    let area = Uncertain::new(16.0, 0.4)?; // m2
    let side = area.sqrt();
    println!(
        "side = {:.4} m +/- {:.4} m",
        side.nominal(),
        side.std_dev()
    );
    Ok(())
}
```

```python
from pyrmathuncertain import Uncertain

area = Uncertain(16.0, 0.4)  # m2
side = area.sqrt()
print(f"side = {side.nominal:.4f} m +/- {side.std_dev:.4f} m")
```

```text
side = 4.0000 m +/- 0.0500 m
```

The side is 4.0000 m, with a spread of 0.0500 m.
