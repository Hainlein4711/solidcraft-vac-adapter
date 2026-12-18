use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, number, round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (10.0, 200.0);
const SLEEVE_RANGE: (f64, f64) = (10.0, 120.0);
const WALL_RANGE: (f64, f64) = (1.2, 10.0);
const TAPER_RANGE: (f64, f64) = (0.0, 3.0);
const PLATE_T_RANGE: (f64, f64) = (2.0, 15.0);
const HOLE_RANGE: (f64, f64) = (0.0, 14.0);
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Vacuum flange";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub diameter: f64,
    pub fit: String,
    pub wall: f64,
    pub sleeve_length: f64,
    pub taper: f64,
    pub shape: String,
    pub plate_size: f64,
    pub plate_thickness: f64,
    pub hole_diameter: f64,
    pub countersink: bool,
    pub od_base: f64,
    pub od_tip: f64,
    pub id_base: f64,
    pub id_tip: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset = choice(params, "preset", "vac-35", PRESETS)?;
    let custom_d = number(params, "diameter", 35.0, DIA_RANGE)?;
    let diameter = resolve_diameter(&preset, custom_d, "preset")?;
    let fit = choice(params, "fit", "outer", FITS)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;
    let sleeve_length = number(params, "sleeve_length", 30.0, SLEEVE_RANGE)?;
    let taper = number(params, "taper", 0.4, TAPER_RANGE)?;
    let shape = choice(params, "shape", "round", &["round", "square"])?;
    let plate_thickness = number(params, "plate_thickness", 4.0, PLATE_T_RANGE)?;
    let hole_diameter = number(params, "hole_diameter", 4.5, HOLE_RANGE)?;
    let countersink = boolean(params, "countersink", true)?;

    let (od_base, od_tip, id_base, id_tip) = if fit == "outer" {
        let od_t = round(diameter - taper * 0.5);
        let od_b = round(diameter + taper * 0.5);
        let id = round(od_t - 2.0 * wall);
        (od_b, od_t, id, id)
    } else {
        let id_t = round(diameter + taper * 0.5);
        let id_b = round(diameter - taper * 0.5);
        let od = round(id_t + 2.0 * wall);
        (od, od, id_b, id_t)
    };

    if id_base < 4.0 {
        return Err(field("wall", "leaves too narrow a bore (minimum 4 mm)"));
    }

    let min_plate = round(od_base + 16.0);
    let raw_plate = number(params, "plate_size", 0.0, (0.0, 300.0))?;
    let plate_size = if raw_plate == 0.0 {
        round(od_base + 28.0)
    } else if raw_plate < min_plate {
        return Err(field(
            "plate_size",
            format!("must be 0 (auto) or at least {min_plate} mm"),
        ));
    } else {
        raw_plate
    };

    Ok(Request {
        diameter,
        fit,
        wall,
        sleeve_length,
        taper,
        shape,
        plate_size,
        plate_thickness,
        hole_diameter,
        countersink,
        od_base,
        od_tip,
        id_base,
        id_tip,
    })
}

impl Request {
    pub fn total_height(&self) -> f64 {
        round(self.plate_thickness + self.sleeve_length)
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let half = round(r.plate_size / 2.0);
    let c = [round(origin_x + half), half];
    let pt = r.plate_thickness;
    let total_h = r.total_height();
    let mut out = Vec::new();

    if r.shape == "round" {
        out.push(cylinder_step(
            0,
            true,
            Some(BODY),
            [c[0], c[1], 0.0],
            r.plate_size,
            pt,
            None,
        ));
    } else {
        out.push(box_step(
            0,
            true,
            Some(BODY),
            [origin_x, 0.0, 0.0],
            [r.plate_size, r.plate_size, pt],
            None,
        ));
    }

    // 45° reinforcement flare at sleeve base
    let flare = 2.5_f64.min((r.plate_size - r.od_base) * 0.25);
    if flare >= 0.8 {
        out.push(cone_step(
            0,
            [c[0], c[1], pt],
            r.od_base + 2.0 * flare,
            r.od_base,
            flare,
            "join",
        ));
    }

    // Hose sleeve
    if (r.od_base - r.od_tip).abs() < 1e-6 {
        out.push(cylinder_step(
            0,
            false,
            None,
            [c[0], c[1], pt],
            r.od_base,
            r.sleeve_length,
            Some("join"),
        ));
    } else {
        out.push(cone_step(
            0,
            [c[0], c[1], pt],
            r.od_base,
            r.od_tip,
            r.sleeve_length,
            "join",
        ));
    }

    // Central bore
    let min_id = r.id_base.min(r.id_tip);
    out.push(cylinder_step(
        0,
        false,
        None,
        [c[0], c[1], -OVERRUN],
        min_id,
        total_h + 2.0 * OVERRUN,
        Some("cut"),
    ));
    if (r.id_tip - r.id_base).abs() > 1e-6 {
        out.push(cone_step(
            0,
            [c[0], c[1], pt],
            r.id_base,
            r.id_tip,
            r.sleeve_length + OVERRUN,
            "cut",
        ));
    }

    // 4 Mounting holes
    if r.hole_diameter >= 1.5 {
        let margin = (r.hole_diameter * 1.1).max(6.0);
        let hole_pts: [[f64; 2]; 4] = if r.shape == "round" {
            let r_bolt = (r.od_base / 2.0 + half) / 2.0;
            let d = round(r_bolt * std::f64::consts::FRAC_1_SQRT_2);
            [
                [c[0] - d, c[1] - d],
                [c[0] + d, c[1] - d],
                [c[0] + d, c[1] + d],
                [c[0] - d, c[1] + d],
            ]
        } else {
            let off = round(half - margin);
            [
                [c[0] - off, c[1] - off],
                [c[0] + off, c[1] - off],
                [c[0] + off, c[1] + off],
                [c[0] - off, c[1] + off],
            ]
        };

        let cs_depth = (pt * 0.45).min(r.hole_diameter * 0.5);
        for p in hole_pts {
            out.push(cylinder_step(
                0,
                false,
                None,
                [round(p[0]), round(p[1]), -OVERRUN],
                r.hole_diameter,
                pt + 2.0 * OVERRUN,
                Some("cut"),
            ));
            if r.countersink && cs_depth >= 0.6 {
                out.push(cone_step(
                    0,
                    [round(p[0]), round(p[1]), round(pt - cs_depth)],
                    r.hole_diameter,
                    round(r.hole_diameter + 2.0 * (cs_depth + 0.3)),
                    round(cs_depth + 0.3),
                    "cut",
                ));
            }
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "shape": r.shape,
        "diameter": r.diameter,
        "fit": r.fit,
        "plate_size": r.plate_size,
        "total_height": r.total_height(),
        "notes": [
            "Print flat with the flange plate on Z = 0; no supports required.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_and_square_flanges() {
        let r1 = request(&json!({"shape": "round"})).unwrap();
        assert!(steps(&r1, 0.0).len() >= 10);
        let r2 = request(&json!({"shape": "square", "preset": "shopvac-50", "countersink": false})).unwrap();
        assert!(steps(&r2, 0.0).len() >= 7);
        assert!(request(&json!({"plate_size": 20.0})).is_err());
    }
}
