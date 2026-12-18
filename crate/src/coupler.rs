use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, choice, cone_step, cylinder_step, field, number, round,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const DIA_RANGE: (f64, f64) = (10.0, 200.0);
const SLEEVE_RANGE: (f64, f64) = (12.0, 120.0);
const WALL_RANGE: (f64, f64) = (1.2, 10.0);
const TAPER_RANGE: (f64, f64) = (0.0, 3.0);
const COLLAR_W_RANGE: (f64, f64) = (2.0, 30.0);
const COLLAR_RIM_RANGE: (f64, f64) = (1.0, 15.0);
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Vacuum coupler";

#[derive(Debug, Clone, PartialEq)]
pub struct EndSpec {
    pub diameter: f64,
    pub fit: String,
    pub od_tip: f64,
    pub od_base: f64,
    pub id_tip: f64,
    pub id_base: f64,
}

impl EndSpec {
    fn new(diameter: f64, fit: String, wall: f64, taper: f64) -> Self {
        if fit == "outer" {
            let od_tip = round(diameter - taper * 0.5);
            let od_base = round(diameter + taper * 0.5);
            let id = round(od_tip - 2.0 * wall);
            Self {
                diameter,
                fit,
                od_tip,
                od_base,
                id_tip: id,
                id_base: id,
            }
        } else {
            let id_tip = round(diameter + taper * 0.5);
            let id_base = round(diameter - taper * 0.5);
            let od = round(id_tip + 2.0 * wall);
            Self {
                diameter,
                fit,
                od_tip: od,
                od_base: od,
                id_tip,
                id_base,
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub lower: EndSpec,
    pub upper: EndSpec,
    pub swapped: bool,
    pub sleeve_length: f64,
    pub wall: f64,
    pub taper: f64,
    pub collar: bool,
    pub collar_width: f64,
    pub collar_rim: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let preset_a = choice(params, "preset_a", "vac-35", PRESETS)?;
    let custom_a = number(params, "diameter_a", 35.0, DIA_RANGE)?;
    let dia_a = resolve_diameter(&preset_a, custom_a, "preset_a")?;
    let fit_a = choice(params, "fit_a", "outer", FITS)?;

    let preset_b = choice(params, "preset_b", "shopvac-50", PRESETS)?;
    let custom_b = number(params, "diameter_b", 50.0, DIA_RANGE)?;
    let dia_b = resolve_diameter(&preset_b, custom_b, "preset_b")?;
    let fit_b = choice(params, "fit_b", "outer", FITS)?;

    let sleeve_length = number(params, "sleeve_length", 35.0, SLEEVE_RANGE)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;
    let taper = number(params, "taper", 0.5, TAPER_RANGE)?;
    let collar = boolean(params, "collar", true)?;
    let collar_width = number(params, "collar_width", 6.0, COLLAR_W_RANGE)?;
    let collar_rim = number(params, "collar_rim", 3.0, COLLAR_RIM_RANGE)?;

    let end_a = EndSpec::new(dia_a, fit_a, wall, taper);
    let end_b = EndSpec::new(dia_b, fit_b, wall, taper);

    if end_a.id_base.min(end_b.id_base) < 4.0 {
        return Err(field(
            "wall",
            "leaves too narrow a bore (minimum 4 mm inside diameter)",
        ));
    }

    let (lower, upper, swapped) = if end_b.od_base > end_a.od_base {
        (end_b, end_a, true)
    } else {
        (end_a, end_b, false)
    };

    Ok(Request {
        lower,
        upper,
        swapped,
        sleeve_length,
        wall,
        taper,
        collar,
        collar_width,
        collar_rim,
    })
}

impl Request {
    pub fn collar_od(&self) -> f64 {
        round(self.lower.od_base.max(self.upper.od_base) + 2.0 * self.collar_rim)
    }

    pub fn transition_height(&self) -> f64 {
        if self.collar {
            let c_od = self.collar_od();
            let up_slope = ((c_od - self.upper.od_base) / 2.0).max(2.0);
            round(self.collar_rim + self.collar_width + up_slope)
        } else {
            let diff = (self.lower.od_base - self.upper.od_base).abs();
            round((diff / 2.0).max(4.0))
        }
    }

    pub fn total_height(&self) -> f64 {
        round(2.0 * self.sleeve_length + self.transition_height())
    }

    pub fn reach(&self) -> f64 {
        let max_od = if self.collar {
            self.collar_od()
        } else {
            self.lower.od_base.max(self.upper.od_base)
        };
        round(max_od / 2.0)
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach = r.reach();
    let c = [round(origin_x + reach), reach];
    let sl = r.sleeve_length;
    let trans_h = r.transition_height();
    let total_h = r.total_height();
    let mut out = Vec::new();

    // Lower sleeve (Z = 0 .. sl)
    let mut first = Step {
        command: "solid.cone",
        params: json!({
            "base": [c[0], c[1], 0.0],
            "diameter": r.lower.od_tip,
            "top_diameter": r.lower.od_base,
            "height": sl,
            "body_name": BODY,
        }),
        part: 0,
        creates: true,
    };
    if (r.lower.od_tip - r.lower.od_base).abs() < 1e-6 {
        first = cylinder_step(0, true, Some(BODY), [c[0], c[1], 0.0], r.lower.od_tip, sl, None);
    }
    out.push(first);

    // Middle transition / collar (Z = sl .. sl + trans_h)
    if r.collar {
        let c_od = r.collar_od();
        out.push(cone_step(
            0,
            [c[0], c[1], sl],
            r.lower.od_base,
            c_od,
            r.collar_rim,
            "join",
        ));
        out.push(cylinder_step(
            0,
            false,
            None,
            [c[0], c[1], round(sl + r.collar_rim)],
            c_od,
            r.collar_width,
            Some("join"),
        ));
        let up_slope = round(((c_od - r.upper.od_base) / 2.0).max(2.0));
        out.push(cone_step(
            0,
            [c[0], c[1], round(sl + r.collar_rim + r.collar_width)],
            c_od,
            r.upper.od_base,
            up_slope,
            "join",
        ));
    } else {
        out.push(cone_step(
            0,
            [c[0], c[1], sl],
            r.lower.od_base,
            r.upper.od_base,
            trans_h,
            "join",
        ));
    }

    // Upper sleeve (Z = sl + trans_h .. total_h)
    let z_up = round(sl + trans_h);
    if (r.upper.od_base - r.upper.od_tip).abs() < 1e-6 {
        out.push(cylinder_step(
            0,
            false,
            None,
            [c[0], c[1], z_up],
            r.upper.od_base,
            sl,
            Some("join"),
        ));
    } else {
        out.push(cone_step(
            0,
            [c[0], c[1], z_up],
            r.upper.od_base,
            r.upper.od_tip,
            sl,
            "join",
        ));
    }

    // Through-bore cut
    let min_id = r.lower.id_base.min(r.upper.id_base).min(r.lower.id_tip).min(r.upper.id_tip);
    out.push(cylinder_step(
        0,
        false,
        None,
        [c[0], c[1], -OVERRUN],
        min_id,
        total_h + 2.0 * OVERRUN,
        Some("cut"),
    ));

    // Lower bore taper / step
    if (r.lower.id_tip - min_id).abs() > 1e-6 || (r.lower.id_base - min_id).abs() > 1e-6 {
        out.push(cone_step(
            0,
            [c[0], c[1], -OVERRUN],
            r.lower.id_tip,
            r.lower.id_base,
            sl + OVERRUN,
            "cut",
        ));
        if r.lower.id_base > min_id + 1e-6 {
            let slope = round(((r.lower.id_base - min_id) / 2.0).max(2.0).min(trans_h));
            out.push(cone_step(
                0,
                [c[0], c[1], sl],
                r.lower.id_base,
                min_id,
                slope,
                "cut",
            ));
        }
    }

    // Upper bore taper / step
    if (r.upper.id_tip - min_id).abs() > 1e-6 || (r.upper.id_base - min_id).abs() > 1e-6 {
        if r.upper.id_base > min_id + 1e-6 {
            let slope = round(((r.upper.id_base - min_id) / 2.0).max(2.0).min(trans_h));
            out.push(cone_step(
                0,
                [c[0], c[1], round(z_up - slope)],
                min_id,
                r.upper.id_base,
                slope,
                "cut",
            ));
        }
        out.push(cone_step(
            0,
            [c[0], c[1], z_up],
            r.upper.id_base,
            r.upper.id_tip,
            sl + OVERRUN,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let mut notes = vec![
        "Print upright as built without supports (45° transition slopes).".to_string(),
        "Use 3–4 perimeters so the tapered sleeves stay airtight and rigid.".to_string(),
    ];
    if r.swapped {
        notes.push("Ends were ordered with the larger outer diameter at the bottom.".to_string());
    }
    json!({
        "body": body,
        "lower_diameter": r.lower.diameter,
        "lower_fit": r.lower.fit,
        "upper_diameter": r.upper.diameter,
        "upper_fit": r.upper.fit,
        "total_height": r.total_height(),
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_swaps() {
        let r = request(&json!({"preset_a": "vac-35", "preset_b": "shopvac-50"})).unwrap();
        assert!(r.swapped);
        assert_eq!(r.lower.diameter, 50.0);
        assert_eq!(r.upper.diameter, 35.0);

        assert!(request(&json!({"preset_a": "custom", "diameter_a": 10.0, "wall": 4.0})).is_err());
        assert!(request(&json!({"preset_a": "unknown"})).is_err());
    }

    #[test]
    fn generates_steps() {
        let r = request(&json!({})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert!(s.len() >= 6 && s.len() <= 12);
    }
}
