//! WebAssembly build of the C library with a plain C ABI.
//!
//! On wasm32-unknown-unknown, pointers and `size_t` are 32-bit offsets into
//! the exported `memory`. A Rust panic stops the call with a WebAssembly trap,
//! so status 6 does not return to the caller.

// The re-export links capi, so this cdylib exports its C functions.
pub use ricemath_uncertain_capi as capi;

use core::alloc::Layout;
use std::alloc::{alloc, dealloc};

/// Allocates `size` bytes aligned to 8, returning null for zero size, an invalid
/// layout, or a failed allocation. Free a successful allocation with
/// `rm_wasm_free`, passing the same size.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(size: usize) -> *mut u8 {
    if size == 0 {
        return core::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(size, 8) else {
        return core::ptr::null_mut();
    };
    // SAFETY: layout has nonzero size and valid alignment.
    unsafe { alloc(layout) }
}

/// Frees a buffer from `rm_wasm_alloc`. A null pointer does nothing.
/// A non-null pointer with a size that forms no valid layout stops the process
/// (a trap in WebAssembly).
///
/// # Safety
/// A non-null `ptr` must be a live allocation returned by `rm_wasm_alloc`,
/// with `size` equal to that allocation's requested size. Free it exactly once,
/// with no remaining references or concurrent access to the buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_free(ptr: *mut u8, size: usize) {
    if ptr.is_null() {
        return;
    }
    // No allocation has an invalid layout, so this size breaks the contract.
    let Ok(layout) = Layout::from_size_align(size, 8) else {
        std::process::abort();
    };
    // SAFETY: the caller supplies a live allocation and its original layout.
    unsafe { dealloc(ptr, layout) };
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_wasm_host_call(callback: u32, x: *const f64, n: usize) -> f64;
}

#[cfg(target_arch = "wasm32")]
unsafe extern "C" fn trampoline(x: *const f64, n: usize, user_data: *mut core::ffi::c_void) -> f64 {
    // The address is the u32 callback id, so the conversion does not fail.
    let Ok(callback) = u32::try_from(user_data.addr()) else {
        return f64::NAN;
    };
    // SAFETY: the host accepts the registered callback id and the live sample slice.
    unsafe { rm_wasm_host_call(callback, x, n) }
}

/// Runs Monte Carlo through a registered host callback, writing mean, standard
/// deviation, low and high quantiles. Null output returns status 5; errors leave
/// output unchanged. Other statuses follow `capi::rm_uncertain_monte_carlo`.
///
/// # Safety
/// Non-null `inputs` must be aligned and readable for `n` live handles; non-null
/// `out` must be aligned and writable for four doubles. The host must accept
/// `callback` and copy the sample slice during each call without unwinding.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_monte_carlo(
    inputs: *const *mut capi::RmUncertain,
    n: usize,
    callback: u32,
    samples: usize,
    seed: u64,
    out: *mut f64,
) -> i32 {
    if out.is_null() {
        return capi::RM_UNCERTAIN_NULL_POINTER;
    }
    let mut result = capi::RmUncertainMcResult {
        mean: 0.0,
        std_dev: 0.0,
        low: 0.0,
        high: 0.0,
        samples: 0,
    };
    // SAFETY: caller supplies the input array and registered host callback;
    // result is a live writable result and user_data carries only the callback id.
    let status = unsafe {
        capi::rm_uncertain_monte_carlo(
            inputs,
            n,
            Some(trampoline),
            core::ptr::without_provenance_mut(callback as usize),
            samples,
            seed,
            &raw mut result,
        )
    };
    if status == capi::RM_UNCERTAIN_OK {
        for (i, value) in [result.mean, result.std_dev, result.low, result.high]
            .into_iter()
            .enumerate()
        {
            // SAFETY: caller supplies four doubles and i is less than four.
            let slot = unsafe { out.add(i) };
            // SAFETY: the slot is writable; input reads have ended.
            unsafe { slot.write(value) };
        }
    }
    status
}

/// Returns the exponential through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Returns the natural logarithm through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_ln(x: f64) -> f64 {
    libm::log(x)
}

/// Returns the sine through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Returns the cosine through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_cos(x: f64) -> f64 {
    libm::cos(x)
}

#[cfg(test)]
mod tests {
    use super::{rm_wasm_alloc, rm_wasm_free};

    #[test]
    fn libm_exports_match_bits() {
        for x in [-1.5, 0.5, 3.0] {
            assert_eq!(super::rm_wasm_libm_exp(x).to_bits(), libm::exp(x).to_bits());
            assert_eq!(super::rm_wasm_libm_ln(x).to_bits(), libm::log(x).to_bits());
            assert_eq!(super::rm_wasm_libm_sin(x).to_bits(), libm::sin(x).to_bits());
            assert_eq!(super::rm_wasm_libm_cos(x).to_bits(), libm::cos(x).to_bits());
        }
    }

    #[test]
    fn allocation_is_aligned_and_holds_three_f64_values() {
        let ptr = rm_wasm_alloc(24);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 8, 0);
        // SAFETY: ptr owns 24 writable bytes and no other references exist.
        let bytes = unsafe { core::slice::from_raw_parts_mut(ptr, 24) };
        // SAFETY: every bit pattern is valid for f64; the allocation is exclusive.
        let (prefix, values, suffix) = unsafe { bytes.align_to_mut::<f64>() };
        assert!(prefix.is_empty());
        assert!(suffix.is_empty());
        assert_eq!(values.len(), 3);
        for (index, value) in [3.0, 0.4, -2.0].into_iter().enumerate() {
            // SAFETY: the allocation is aligned to 8 and index is below three.
            let slot = unsafe { values.as_mut_ptr().add(index) };
            // SAFETY: slot points to one writable f64 in the live allocation.
            unsafe { slot.write(value) };
            // SAFETY: slot was initialized above and the allocation is still live.
            assert_eq!(unsafe { slot.read() }, value);
        }
        // SAFETY: ptr is the live allocation returned with size 24, freed once.
        unsafe { rm_wasm_free(ptr, 24) };
    }

    #[test]
    fn zero_size_and_invalid_layout_return_null() {
        assert!(rm_wasm_alloc(0).is_null());
        assert!(rm_wasm_alloc(usize::MAX).is_null());
    }

    #[test]
    fn freeing_null_does_nothing() {
        // SAFETY: a null pointer is accepted for any size.
        unsafe { rm_wasm_free(core::ptr::null_mut(), 0) };
    }
}
