//! WebAssembly build of the C library with a plain C ABI.
//!
//! On wasm32-unknown-unknown, pointers and `size_t` are 32-bit offsets into
//! the exported `memory`. A Rust panic stops the call with a WebAssembly trap,
//! so status 6 does not return to the caller.

// The re-export links capi, so this cdylib exports its C functions.
pub use ricemath_uncertain_capi as capi;

use std::alloc::{Layout, alloc, dealloc};

/// Allocates `size` bytes aligned to 8, returning null for zero size, an invalid
/// layout, or a failed allocation. Free a successful allocation with
/// `rm_wasm_free`, passing the same size.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(size: usize) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(size, 8) else {
        return std::ptr::null_mut();
    };
    // SAFETY: layout has nonzero size and valid alignment.
    unsafe { alloc(layout) }
}

/// Frees a buffer from `rm_wasm_alloc`. A null pointer does nothing.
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
    let layout = Layout::from_size_align(size, 8).expect("original allocation layout");
    // SAFETY: the caller supplies a live allocation and its original layout.
    unsafe { dealloc(ptr, layout) };
}

#[cfg(test)]
mod tests {
    use super::{rm_wasm_alloc, rm_wasm_free};

    #[test]
    fn allocation_is_aligned_and_holds_three_f64_values() {
        let ptr = rm_wasm_alloc(24);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 8, 0);
        // SAFETY: ptr owns 24 writable bytes aligned for three f64 values.
        unsafe {
            let values = ptr.cast::<f64>();
            for (index, value) in [3.0, 0.4, -2.0].into_iter().enumerate() {
                values.add(index).write(value);
                assert_eq!(values.add(index).read(), value);
            }
            rm_wasm_free(ptr, 24);
        }
    }

    #[test]
    fn zero_size_and_invalid_layout_return_null() {
        assert!(rm_wasm_alloc(0).is_null());
        assert!(rm_wasm_alloc(usize::MAX).is_null());
    }

    #[test]
    fn freeing_null_does_nothing() {
        // SAFETY: a null pointer is accepted for any size.
        unsafe { rm_wasm_free(std::ptr::null_mut(), 0) };
    }
}
