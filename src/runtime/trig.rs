//! Pure, width-specific math kernels shared by bytecode and native code.

#[export_name = "__joky_sin_f32"]
pub(crate) extern "C" fn sin_f32(angle: f32) -> f32 {
    libm::sinf(angle)
}

#[export_name = "__joky_cos_f32"]
pub(crate) extern "C" fn cos_f32(angle: f32) -> f32 {
    libm::cosf(angle)
}

#[export_name = "__joky_atan2_f32"]
pub(crate) extern "C" fn atan2_f32(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

#[export_name = "__joky_sin_f64"]
pub(crate) extern "C" fn sin_f64(angle: f64) -> f64 {
    libm::sin(angle)
}

#[export_name = "__joky_cos_f64"]
pub(crate) extern "C" fn cos_f64(angle: f64) -> f64 {
    libm::cos(angle)
}

#[export_name = "__joky_atan2_f64"]
pub(crate) extern "C" fn atan2_f64(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

pub(crate) fn symbols() -> [(&'static str, *const u8); 6] {
    [
        ("__joky_sin_f32", sin_f32 as *const u8),
        ("__joky_cos_f32", cos_f32 as *const u8),
        ("__joky_atan2_f32", atan2_f32 as *const u8),
        ("__joky_sin_f64", sin_f64 as *const u8),
        ("__joky_cos_f64", cos_f64 as *const u8),
        ("__joky_atan2_f64", atan2_f64 as *const u8),
    ]
}
