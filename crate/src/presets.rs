use crate::common::{PlanError, field};

pub const PRESETS: &[&str] = &[
    "custom",
    "festool-d27",
    "makita-28",
    "vac-32",
    "vac-35",
    "festool-d36",
    "vac-38",
    "ht-40",
    "shopvac-50",
    "shopvac-63",
    "dust-100",
];

pub const FITS: &[&str] = &["outer", "inner"];

pub fn resolve_diameter(
    preset: &str,
    custom_diameter: f64,
    field_name: &'static str,
) -> Result<f64, PlanError> {
    match preset {
        "festool-d27" => Ok(27.0),
        "makita-28" => Ok(28.0),
        "vac-32" => Ok(32.0),
        "vac-35" => Ok(35.0),
        "festool-d36" => Ok(36.0),
        "vac-38" => Ok(38.0),
        "ht-40" => Ok(40.0),
        "shopvac-50" => Ok(50.0),
        "shopvac-63" => Ok(63.5),
        "dust-100" => Ok(100.0),
        "custom" => Ok(custom_diameter),
        _ => Err(field(field_name, "unknown hose preset")),
    }
}
