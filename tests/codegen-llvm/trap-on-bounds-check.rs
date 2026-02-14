//@ compile-flags: -Ztrap-on-bounds-check -Copt-level=0

#![crate_type = "lib"]

// CHECK-LABEL: @trap_on_bounds_check(
#[no_mangle]
pub fn trap_on_bounds_check(x: &[u8], i: usize) -> u8 {
    // CHECK: call void @llvm.trap()
    // CHECK-NOT: panic_bounds_check
    x[i]
}
