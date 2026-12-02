use pyo3::{
    buffer::{Element, PyBuffer},
    exceptions::PyBufferError,
    prelude::*,
    types::{PyMemoryView, PySlice},
};
use ricemath_uncertain::{BatchError, UncertainN};

type Buf<'a, 'py> = (&'static str, &'a Bound<'py, PyAny>);

fn open<T: Element>(name: &str, obj: &Bound<'_, PyAny>, writable: bool) -> PyResult<PyBuffer<T>> {
    let problem = |text: &str| PyBufferError::new_err(format!("{name}: {text}"));
    let buffer = PyBuffer::<T>::get(obj)
        .or_else(|error| {
            let view = PyMemoryView::from(obj)?;
            if view.getattr("nbytes")?.extract::<usize>()? != 0 {
                return Err(error);
            }
            if writable && view.getattr("readonly")?.extract::<bool>()? {
                return Err(problem("read-only output buffer"));
            }
            // Empty arrays can expose unaligned sentinel pointers. An aligned empty
            // view of the same format validates the type without accessing any lane.
            let py = obj.py();
            let format = view.getattr("format")?.extract::<String>()?;
            let storage = py.import("array")?.getattr("array")?.call1((format, [0]))?;
            let empty = PyMemoryView::from(&storage)?.get_item(PySlice::new(py, 0, 0, 1))?;
            PyBuffer::<T>::get(&empty)
        })
        .map_err(|error| problem(&format!("wrong format for this call: {error}")))?;
    if !buffer.is_c_contiguous() {
        return Err(problem("not C-contiguous"));
    }
    if writable && buffer.readonly() {
        return Err(problem("read-only output buffer"));
    }
    Ok(buffer)
}

macro_rules! lanes {
    ($name:ident, $t:ty) => {
        fn $name(
            py: Python<'_>,
            args: [Buf<'_, '_>; 6],
            status: &PyBuffer<i32>,
            op: fn(
                &[UncertainN<$t, 2>],
                &[UncertainN<$t, 2>],
                &mut [UncertainN<$t, 2>],
            ) -> Result<(), BatchError>,
        ) -> PyResult<()> {
            let [a_n, a_s, b_n, b_s, o_n, o_s] = args;
            let (a_n, a_s) = (
                open::<$t>(a_n.0, a_n.1, false)?,
                open::<$t>(a_s.0, a_s.1, false)?,
            );
            let (b_n, b_s) = (
                open::<$t>(b_n.0, b_n.1, false)?,
                open::<$t>(b_s.0, b_s.1, false)?,
            );
            let (o_n, o_s) = (
                open::<$t>(o_n.0, o_n.1, true)?,
                open::<$t>(o_s.0, o_s.1, true)?,
            );
            let lengths = [
                a_n.item_count(),
                a_s.item_count(),
                b_n.item_count(),
                b_s.item_count(),
                o_n.item_count(),
                o_s.item_count(),
                status.item_count(),
            ];
            if lengths.iter().any(|&length| length != a_n.item_count()) {
                return Err(crate::errors::length_mismatch(py, lengths));
            }
            let (an, asd) = (a_n.to_vec(py)?, a_s.to_vec(py)?);
            let (bn, bsd) = (b_n.to_vec(py)?, b_s.to_vec(py)?);
            let computed = py.detach(|| {
                let (mut a, mut b, mut valid) = (vec![], vec![], vec![]);
                for ((&x, &xs), (&y, &ys)) in an.iter().zip(&asd).zip(bn.iter().zip(&bsd)) {
                    let pair = (UncertainN::input(0, x, xs), UncertainN::input(1, y, ys));
                    valid.push(pair.0.is_some() && pair.1.is_some());
                    a.push(pair.0.unwrap_or(UncertainN::exact(0.0)));
                    b.push(pair.1.unwrap_or(UncertainN::exact(0.0)));
                }
                let mut out = a.clone();
                op(&a, &b, &mut out).ok()?;
                let nan = |ok: &bool, v: $t| if *ok { v } else { <$t>::NAN };
                let nominal: Vec<$t> = out
                    .iter()
                    .zip(&valid)
                    .map(|(o, ok)| nan(ok, o.nominal()))
                    .collect();
                let spread: Vec<$t> = out
                    .iter()
                    .zip(&valid)
                    .map(|(o, ok)| nan(ok, o.std_dev()))
                    .collect();
                let flags: Vec<i32> = valid.iter().map(|&ok| i32::from(!ok)).collect();
                Some((nominal, spread, flags))
            });
            let (nominal, spread, flags) =
                computed.ok_or_else(|| crate::errors::length_mismatch(py, lengths))?;
            o_n.copy_from_slice(py, &nominal)?;
            o_s.copy_from_slice(py, &spread)?;
            status.copy_from_slice(py, &flags)
        }
    };
}
lanes!(lanes_f64, f64);
lanes!(lanes_f32, f32);

macro_rules! batch_functions {
    ($($name:ident)+) => {$(
        #[pyfunction]
        pub(crate) fn $name(
            a_nominal: &Bound<'_, PyAny>,
            a_std_dev: &Bound<'_, PyAny>,
            b_nominal: &Bound<'_, PyAny>,
            b_std_dev: &Bound<'_, PyAny>,
            out_nominal: &Bound<'_, PyAny>,
            out_std_dev: &Bound<'_, PyAny>,
            out_status: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let status = open::<i32>("out_status", out_status, true)?;
            let args = [
                ("a_nominal", a_nominal),
                ("a_std_dev", a_std_dev),
                ("b_nominal", b_nominal),
                ("b_std_dev", b_std_dev),
                ("out_nominal", out_nominal),
                ("out_std_dev", out_std_dev),
            ];
            if open::<f64>("a_nominal", a_nominal, false).is_ok() {
                lanes_f64(a_nominal.py(), args, &status, ricemath_uncertain::$name::<f64, 2>)
            } else {
                lanes_f32(a_nominal.py(), args, &status, ricemath_uncertain::$name::<f32, 2>)
            }
        }
    )+};
}
batch_functions! { add_batch sub_batch mul_batch div_batch }

#[pyfunction]
pub(crate) fn batch_kernel() -> &'static str {
    ricemath_uncertain::batch_kernel()
}
