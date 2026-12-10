// Package uncertaincgo wraps Rust handles and Monte Carlo callbacks; it requires cgo and
// target/release/libricemath_uncertain_capi.a. The pure Go package uncertain is the default.
//
// This package is for tests in a clone of the repository. Its files carry the build tag
// ricemath_capi, so without the tag the package is empty and "go build ./..." passes. Build
// the C library first (cargo build --release of the capi crate, as tools/gate.sh does). Then
// run "go test -tags ricemath_capi ./cgo/..." in go/. It does not work from the module cache.
package uncertaincgo
