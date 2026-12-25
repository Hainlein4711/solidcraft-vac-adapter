use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, choice, cone_axis_step, cylinder_axis_step, cylinder_step, field, number,
    round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (10.0, 150.0);
const SLEEVE_RANGE: (f64, f64) = (14.0, 100.0);
const WALL_RANGE: (f64, f64) = (1.6, 10.0);
const TAPER_RANGE: (f64, f64) = (0.0, 3.0);
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Vacuum elbow";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub dia_a: f64,
    pub fit_a: String,
    pub dia_b: f64,
    pub fit_b: String,
    pub angle_deg: f64,
    pub sleeve_length: f64,
    pub wall: f64,
    pub taper: f64,
}

fn end_dims(dia: f64, fit: &str, wall: f64, taper: f64) -> (f64, f64, f64, f64) {
    if fit == "outer" {
        let od_tip = round(dia - taper * 0.5);
        let od_base = round(dia + taper * 0.5);
        let id = round(od_tip - 2.0 * wall);
        (od_tip, od_base, id, id)
    } else {
        let id_tip = round(dia + taper * 0.5);
        let id_base = round(dia - taper * 0.5);
        let od = round(id_tip + 2.0 * wall);
        (od, od, id_tip, id_base)
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset_a = choice(params, "preset_a", "vac-35", PRESETS)?;
    let custom_a = number(params, "diameter_a", 35.0, DIA_RANGE)?;
    let dia_a = resolve_diameter(&preset_a, custom_a, "preset_a")?;
    let fit_a = choice(params, "fit_a", "outer", FITS)?;

    let preset_b = choice(params, "preset_b", "vac-35", PRESETS)?;
    let custom_b = number(params, "diameter_b", 35.0, DIA_RANGE)?;
    let dia_b = resolve_diameter(&preset_b, custom_b, "preset_b")?;
    let fit_b = choice(params, "fit_b", "outer", FITS)?;

    let angle_str = choice(params, "angle", "45", &["45", "90"])?;
    let angle_deg = if angle_str == "90" { 90.0 } else { 45.0 };

    let sleeve_length = number(params, "sleeve_length", 30.0, SLEEVE_RANGE)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;
    let taper = number(params, "taper", 0.5, TAPER_RANGE)?;

    let (_, _, id_a, _) = end_dims(dia_a, &fit_a, wall, taper);
    let (_, _, id_b, _) = end_dims(dia_b, &fit_b, wall, taper);
    if id_a.min(id_b) < 4.0 {
        return Err(field("wall", "leaves too narrow a bore (minimum 4 mm)"));
    }

    Ok(Request {
        dia_a,
        fit_a,
        dia_b,
        fit_b,
        angle_deg,
        sleeve_length,
        wall,
        taper,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let (od_a_tip, od_a_base, id_a_tip, id_a_base) = end_dims(r.dia_a, &r.fit_a, r.wall, r.taper);
    let (od_b_tip, od_b_base, id_b_tip, id_b_base) = end_dims(r.dia_b, &r.fit_b, r.wall, r.taper);

    let max_od = od_a_base.max(od_b_base);
    let reach = round(max_od / 2.0);
    let cx = round(origin_x + reach);
    let cy = reach;
    let rad = r.angle_deg.to_radians();
    let dir = [round(rad.sin()), 0.0, round(rad.cos())];

    let z_elbow = round(r.sleeve_length + max_od * 0.45);
    let overlap = round(max_od * 0.48);
    let mut out = Vec::new();

    // Lower vertical leg (Z = 0 .. z_elbow + overlap)
    out.push(cylinder_step(
        0,
        true,
        Some(BODY),
        [cx, cy, 0.0],
        od_a_base,
        round(z_elbow + overlap * 0.45),
        None,
    ));
    if (od_a_base - od_a_tip).abs() > 1e-6 {
        // Tapered outer sleeve at bottom
        out.push(cone_axis_step(
            0,
            [cx, cy, 0.0],
            od_a_tip,
            od_a_base,
            r.sleeve_length,
            None,
            "join",
        ));
    }

    // Angled upper leg starting slightly behind elbow center for seamless miter overlap
    let b_start = [
        round(cx - dir[0] * overlap * 0.55),
        cy,
        round(z_elbow - dir[2] * overlap * 0.55),
    ];
    let b_len = round(r.sleeve_length + overlap * 0.55);
    out.push(cylinder_axis_step(
        0,
        b_start,
        od_b_base,
        b_len,
        dir,
        "join",
    ));
    if (od_b_base - od_b_tip).abs() > 1e-6 {
        let tip_start = [
            round(cx + dir[0] * overlap * 0.1),
            cy,
            round(z_elbow + dir[2] * overlap * 0.1),
        ];
        out.push(cone_axis_step(
            0,
            tip_start,
            od_b_base,
            od_b_tip,
            r.sleeve_length,
            Some(dir),
            "join",
        ));
    }

    // Lower vertical bore cut
    let id_a_min = id_a_tip.min(id_a_base);
    out.push(cylinder_step(
        0,
        false,
        None,
        [cx, cy, -OVERRUN],
        id_a_min,
        round(z_elbow + overlap * 0.35 + OVERRUN),
        Some("cut"),
    ));

    // Upper angled bore cut
    let id_b_min = id_b_tip.min(id_b_base);
    let bore_b_start = [
        round(cx - dir[0] * overlap * 0.3),
        cy,
        round(z_elbow - dir[2] * overlap * 0.3),
    ];
    out.push(cylinder_axis_step(
        0,
        bore_b_start,
        id_b_min,
        // The outer cone of a tapered end starts 0.1 overlap past the elbow's centre.
        round(r.sleeve_length + overlap * 0.4 + OVERRUN),
        dir,
        "cut",
    ));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "angle_deg": r.angle_deg,
        "notes": [
            "45° elbow prints upright on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_elbow() {
        for ang in ["45", "90"] {
            let r = request(&json!({"angle": ang})).unwrap();
            let s = steps(&r, 0.0);
            assert!(s[0].creates);
        }
    }

    #[test]
    fn the_angled_bore_runs_past_every_part_of_its_end() {
        for angle in ["45", "90"] {
            for fit in ["outer", "inner"] {
                let r = request(&json!({"angle": angle, "fit_b": fit})).unwrap();
                let s = steps(&r, 0.0);
                let bore = s.last().unwrap();
                let axis = &bore.params["axis"];
                // how far a step reaches along the angled leg
                let end = |p: &Value| {
                    (0..3)
                        .map(|i| p["base"][i].as_f64().unwrap() * axis[i].as_f64().unwrap())
                        .sum::<f64>()
                        + p["height"].as_f64().unwrap()
                };
                for joined in s
                    .iter()
                    .filter(|x| x.params["operation"] == "join" && x.params["axis"] == *axis)
                {
                    assert!(end(&bore.params) > end(&joined.params) + 0.5, "{angle} {fit}");
                }
            }
        }
    }
}
