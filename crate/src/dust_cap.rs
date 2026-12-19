use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, number, round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (10.0, 200.0);
const SLEEVE_RANGE: (f64, f64) = (10.0, 100.0);
const WALL_RANGE: (f64, f64) = (1.6, 10.0);
const TAPER_RANGE: (f64, f64) = (0.0, 3.0);
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Dust cap";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub diameter: f64,
    pub fit: String,
    pub sleeve_length: f64,
    pub wall: f64,
    pub taper: f64,
    pub pull_tab: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset = choice(params, "preset", "vac-35", PRESETS)?;
    let custom_d = number(params, "diameter", 35.0, DIA_RANGE)?;
    let diameter = resolve_diameter(&preset, custom_d, "preset")?;
    let fit = choice(params, "fit", "outer", FITS)?;
    let sleeve_length = number(params, "sleeve_length", 25.0, SLEEVE_RANGE)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;
    let taper = number(params, "taper", 0.5, TAPER_RANGE)?;
    let pull_tab = boolean(params, "pull_tab", true)?;

    if fit == "outer" && diameter - taper * 0.5 - 2.0 * wall < 4.0 {
        return Err(field("wall", "leaves too narrow an interior bore"));
    }

    Ok(Request {
        diameter,
        fit,
        sleeve_length,
        wall,
        taper,
        pull_tab,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let (od_base, od_top, id_base, id_top) = if r.fit == "outer" {
        let od_base = round(r.diameter + r.taper * 0.5);
        let od_top = round(r.diameter - r.taper * 0.5);
        let id = round(od_top - 2.0 * r.wall);
        (od_base, od_top, id, id)
    } else {
        let id_base = round(r.diameter - r.taper * 0.5);
        let id_top = round(r.diameter + r.taper * 0.5);
        let od = round(id_top + 2.0 * r.wall);
        (od, od, id_base, id_top)
    };

    let end_wall = r.wall.max(2.4);
    let reach = round(od_base / 2.0);
    let cx = round(origin_x + reach);
    let cy = reach;

    let mut out = Vec::new();
    // Base end cap plate + tapered sleeve (closed at Z = 0, open at top Z = total_h)
    out.push(cylinder_step(0, true, Some(BODY), [cx, cy, 0.0], od_base, end_wall, None));
    if (od_base - od_top).abs() < 1e-6 {
        out.push(cylinder_step(
            0,
            false,
            None,
            [cx, cy, end_wall],
            od_base,
            r.sleeve_length,
            Some("join"),
        ));
    } else {
        out.push(cone_step(
            0,
            [cx, cy, end_wall],
            od_base,
            od_top,
            r.sleeve_length,
            "join",
        ));
    }

    // Hollow interior cavity starting at Z = end_wall
    if (id_base - id_top).abs() < 1e-6 {
        out.push(cylinder_step(
            0,
            false,
            None,
            [cx, cy, end_wall],
            id_base,
            round(r.sleeve_length + OVERRUN),
            Some("cut"),
        ));
    } else {
        out.push(cone_step(
            0,
            [cx, cy, end_wall],
            id_base,
            id_top,
            round(r.sleeve_length + OVERRUN),
            "cut",
        ));
    }

    // Optional grip rim / pull tab on closed base (extends outward radially at Z = 0..end_wall)
    if r.pull_tab {
        let tab_l = 12.0;
        let tab_w = (od_base * 0.45).clamp(10.0, 24.0);
        out.push(box_step(
            0,
            false,
            None,
            [round(cx + od_base * 0.45), round(cy - tab_w / 2.0), 0.0],
            [tab_l, tab_w, end_wall],
            Some("join"),
        ));
        out.push(cylinder_step(
            0,
            false,
            None,
            [round(cx + od_base * 0.45 + tab_l - 4.0), cy, -OVERRUN],
            4.5,
            round(end_wall + 2.0 * OVERRUN),
            Some("cut"),
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "diameter": r.diameter,
        "fit": r.fit,
        "notes": [
            "Print closed-end down on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_dust_cap() {
        let r = request(&json!({"preset": "vac-35", "pull_tab": true})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert!(s.len() >= 4);
    }
}
