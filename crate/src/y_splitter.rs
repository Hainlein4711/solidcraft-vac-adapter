use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, choice, cylinder_axis_step, cylinder_step, field, number, round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (10.0, 150.0);
const SLEEVE_RANGE: (f64, f64) = (15.0, 100.0);
const WALL_RANGE: (f64, f64) = (1.6, 10.0);
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Vacuum Y-splitter";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub main_dia: f64,
    pub main_fit: String,
    pub branch_dia: f64,
    pub branch_fit: String,
    pub branch_angle: f64,
    pub sleeve_length: f64,
    pub wall: f64,
}

fn pipe_od_id(dia: f64, fit: &str, wall: f64) -> (f64, f64) {
    if fit == "outer" {
        (round(dia), round(dia - 2.0 * wall))
    } else {
        (round(dia + 2.0 * wall), round(dia))
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let main_preset = choice(params, "main_preset", "shopvac-50", PRESETS)?;
    let main_custom = number(params, "main_diameter", 50.0, DIA_RANGE)?;
    let main_dia = resolve_diameter(&main_preset, main_custom, "main_preset")?;
    let main_fit = choice(params, "main_fit", "outer", FITS)?;

    let branch_preset = choice(params, "branch_preset", "vac-35", PRESETS)?;
    let branch_custom = number(params, "branch_diameter", 35.0, DIA_RANGE)?;
    let branch_dia = resolve_diameter(&branch_preset, branch_custom, "branch_preset")?;
    let branch_fit = choice(params, "branch_fit", "outer", FITS)?;

    let branch_angle = number(params, "branch_angle", 35.0, (25.0, 45.0))?;
    let sleeve_length = number(params, "sleeve_length", 30.0, SLEEVE_RANGE)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;

    let (_, main_id) = pipe_od_id(main_dia, &main_fit, wall);
    let (_, branch_id) = pipe_od_id(branch_dia, &branch_fit, wall);
    if main_id.min(branch_id) < 4.0 {
        return Err(field("wall", "leaves too narrow a bore (minimum 4 mm)"));
    }

    Ok(Request {
        main_dia,
        main_fit,
        branch_dia,
        branch_fit,
        branch_angle,
        sleeve_length,
        wall,
    })
}

impl Request {
    /// The bore diameters of the main port and of each branch.
    pub fn bores(&self) -> [f64; 2] {
        [(self.main_dia, &self.main_fit), (self.branch_dia, &self.branch_fit)]
            .map(|(dia, fit)| pipe_od_id(dia, fit, self.wall).1)
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let (main_od, main_id) = pipe_od_id(r.main_dia, &r.main_fit, r.wall);
    let (br_od, br_id) = pipe_od_id(r.branch_dia, &r.branch_fit, r.wall);

    let rad = r.branch_angle.to_radians();
    let total_branch_len = round(r.sleeve_length + br_od * 0.65);
    let half_span_x = (rad.sin() * total_branch_len + br_od * 0.55).max(main_od * 0.55);
    let reach_y = round(main_od.max(br_od) / 2.0);
    let cx = round(origin_x + half_span_x);
    let cy = reach_y;
    let z_split = round(r.sleeve_length + main_od * 0.3);

    let mut out = Vec::new();

    // 1. Main vertical port (Z = 0 .. z_split + overlap)
    out.push(cylinder_step(
        0,
        true,
        Some(BODY),
        [cx, cy, 0.0],
        main_od,
        round(z_split + br_od * 0.35),
        None,
    ));

    // 2. Two symmetric upper branches at ±branch_angle from +Z
    for sign in [-1.0_f64, 1.0_f64] {
        let dir = [round(sign * rad.sin()), 0.0, round(rad.cos())];
        let start = [
            round(cx - dir[0] * br_od * 0.35),
            cy,
            round(z_split - dir[2] * br_od * 0.35),
        ];
        out.push(cylinder_axis_step(
            0,
            start,
            br_od,
            total_branch_len,
            dir,
            "join",
        ));
    }

    // 3. Main vertical bore cut
    out.push(cylinder_step(
        0,
        false,
        None,
        [cx, cy, -OVERRUN],
        main_id,
        round(z_split + br_od * 0.25 + OVERRUN),
        Some("cut"),
    ));

    // 4. Two branch bore cuts meeting inside the main bore
    for sign in [-1.0_f64, 1.0_f64] {
        let dir = [round(sign * rad.sin()), 0.0, round(rad.cos())];
        let start = [
            round(cx - dir[0] * br_od * 0.3),
            cy,
            round(z_split - dir[2] * br_od * 0.3),
        ];
        out.push(cylinder_axis_step(
            0,
            start,
            br_id,
            round(total_branch_len + OVERRUN),
            dir,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "branch_angle": r.branch_angle,
        "notes": [
            "Print upright on Z = 0 without supports (branch overhang stays within 45°).",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_y_splitter() {
        let r = request(&json!({"branch_angle": 35.0})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert_eq!(s.len(), 6);
    }
}
