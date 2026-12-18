use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, number, round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (20.0, 150.0);
const SLEEVE_RANGE: (f64, f64) = (15.0, 80.0);
const WALL_RANGE: (f64, f64) = (1.6, 8.0);
const GATE_T_RANGE: (f64, f64) = (2.4, 8.0);
const CLEARANCE_RANGE: (f64, f64) = (0.1, 1.0);
const OVERRUN: f64 = 1.0;
const PART_GAP: f64 = 12.0;

pub const HOUSING: &str = "Blast gate housing";
pub const PADDLE: &str = "Blast gate paddle";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub diameter: f64,
    pub fit: String,
    pub wall: f64,
    pub sleeve_length: f64,
    pub gate_thickness: f64,
    pub clearance: f64,
    pub mount_holes: bool,
    pub od: f64,
    pub bore: f64,
    pub box_w: f64,
    pub box_h: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset = choice(params, "preset", "shopvac-50", PRESETS)?;
    let custom_d = number(params, "diameter", 50.0, DIA_RANGE)?;
    let diameter = resolve_diameter(&preset, custom_d, "preset")?;
    let fit = choice(params, "fit", "outer", FITS)?;
    let wall = number(params, "wall", 2.6, WALL_RANGE)?;
    let sleeve_length = number(params, "sleeve_length", 28.0, SLEEVE_RANGE)?;
    let gate_thickness = number(params, "gate_thickness", 4.0, GATE_T_RANGE)?;
    let clearance = number(params, "clearance", 0.35, CLEARANCE_RANGE)?;
    let mount_holes = boolean(params, "mount_holes", true)?;

    let (od, bore) = if fit == "outer" {
        (round(diameter), round(diameter - 2.0 * wall))
    } else {
        (round(diameter + 2.0 * wall), round(diameter))
    };
    if bore < 8.0 {
        return Err(field("wall", "leaves too narrow a bore (minimum 8 mm)"));
    }

    let box_w = round(od + 24.0);
    let box_h = round(2.0 * wall + gate_thickness + 2.0 * clearance + 4.0);

    Ok(Request {
        diameter,
        fit,
        wall,
        sleeve_length,
        gate_thickness,
        clearance,
        mount_holes,
        od,
        bore,
        box_w,
        box_h,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let mut out = Vec::new();
    let w = r.box_w;
    let h = r.box_h;
    let cx = round(origin_x + w / 2.0);
    let cy = round(w / 2.0);

    // 1. Housing block (Part 0)
    out.push(box_step(
        0,
        true,
        Some(HOUSING),
        [origin_x, 0.0, 0.0],
        [w, w, h],
        None,
    ));

    // Top hose sleeve on Z = h
    let flare = 2.0;
    out.push(cone_step(
        0,
        [cx, cy, h],
        round(r.od + 2.0 * flare),
        r.od,
        flare,
        "join",
    ));
    out.push(cylinder_step(
        0,
        false,
        None,
        [cx, cy, h],
        r.od,
        r.sleeve_length,
        Some("join"),
    ));

    // Central bore cut
    let total_h = round(h + r.sleeve_length);
    out.push(cylinder_step(
        0,
        false,
        None,
        [cx, cy, -OVERRUN],
        r.bore,
        total_h + 2.0 * OVERRUN,
        Some("cut"),
    ));

    // Horizontal paddle slot open on -Y face, leaving rear stop wall
    let slot_w = round(r.bore + 2.0 * r.wall + 2.0 * r.clearance + 4.0);
    let slot_h = round(r.gate_thickness + 2.0 * r.clearance);
    let slot_z = round((h - slot_h) / 2.0);
    let slot_depth = round(w - r.wall - 2.0);
    out.push(box_step(
        0,
        false,
        None,
        [round(cx - slot_w / 2.0), -OVERRUN, slot_z],
        [slot_w, slot_depth + OVERRUN, slot_h],
        Some("cut"),
    ));

    // 4 Corner mounting holes
    if r.mount_holes {
        let off = round(w / 2.0 - 6.0);
        for [hx, hy] in [
            [cx - off, cy - off],
            [cx + off, cy - off],
            [cx + off, cy + off],
            [cx - off, cy + off],
        ] {
            out.push(cylinder_step(
                0,
                false,
                None,
                [round(hx), round(hy), -OVERRUN],
                4.5,
                h + 2.0 * OVERRUN,
                Some("cut"),
            ));
        }
    }

    // 2. Sliding paddle (Part 1) laid flat beside housing
    let px = round(origin_x + w + PART_GAP);
    let pw = round(slot_w - 2.0 * r.clearance);
    let pl = round(w + 18.0);
    let gt = r.gate_thickness;
    out.push(box_step(
        1,
        true,
        Some(PADDLE),
        [px, 0.0, 0.0],
        [pw, pl, gt],
        None,
    ));
    // Thumb pull bar at front (-Y end)
    out.push(box_step(
        1,
        false,
        None,
        [px, 0.0, gt],
        [pw, 8.0, 6.0],
        Some("join"),
    ));
    // Flow hole centered at back half of paddle
    out.push(cylinder_step(
        1,
        false,
        None,
        [round(px + pw / 2.0), round(pl - w / 2.0), -OVERRUN],
        r.bore,
        gt + 2.0 * OVERRUN,
        Some("cut"),
    ));

    out
}

pub fn reply(r: &Request, housing: &str, paddle: &str) -> Value {
    json!({
        "housing": housing,
        "paddle": paddle,
        "diameter": r.diameter,
        "bore": r.bore,
        "clearance": r.clearance,
        "notes": [
            "Housing and paddle are placed side by side on Z = 0.",
            "Slide the paddle into the front slot; adjust clearance if the fit is too tight.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_housing_and_paddle() {
        let r = request(&json!({})).unwrap();
        let s = steps(&r, 0.0);
        let creators: Vec<usize> = s.iter().filter(|x| x.creates).map(|x| x.part).collect();
        assert_eq!(creators, vec![0, 1]);
        assert!(s.len() <= 16);
    }
}
