ffi-lint
========

Static checks for a Rust C ABI surface (2024).
The checks come from real bugs:

* a renamed `#[no_mangle]` function silently broke
  the Go bindings (eriknovak98/rustcore-bindings)
  because the binding side had no manifest
* an error code was reused after being "retired"
* a function had no doc comment, so the generated
  .d.ts (seam-gen) had no JSDoc

What it does
------------
    ffi-lint check --src ffi.rs --manifest abi.txt

Checks
------
    1. every `#[no_mangle] pub extern "C"` fn has
       a doc comment
    2. the exported names are a subset of the
       manifest (new name = error, requires
       updating the manifest in the same commit)
    3. the manifest names are a subset of the
       exports (retired name = warning; the
       consumer may still call it)
    4. `pub const RC_*: i32` values are unique

Exit 0 = clean, 1 = error, 2 = usage.
