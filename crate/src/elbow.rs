use serde_json::{Value, json};

use crate::common::{
    NO_BODY, PlanError, SKETCH_CREATE, Step, choice, cone_axis_step, cone_step, cylinder_axis_step,
    cylinder_step, field, number,
    round, sketch_ref,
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

impl Request {
    /// The narrowest bore diameter at the lower and the upper port.
    pub fn bores(&self) -> [f64; 2] {
        [(self.dia_a, &self.fit_a), (self.dia_b, &self.fit_b)].map(|(dia, fit)| {
            let (_, _, tip, base) = end_dims(dia, fit, self.wall, self.taper);
            tip.min(base)
        })
    }
}

/// Radius of the bend's inner side: how far a hose cuff over one end stays clear of the other end.
const INNER_BEND: f64 = 5.0;

/// Heights and radii of the elbow. The lower port widens or narrows to the upper port's size on the
/// vertical leg, so the bend and the angled leg have one size and both sleeves stay free.
struct Layout {
    /// Bottom of the transition's bore and of its outside. Both lean 45°; the shift between them
    /// keeps the wall at full thickness.
    bore_z: f64,
    outside_z: f64,
    /// Height of each transition cone, 0 when both ends have the same size.
    cone: f64,
    /// Where the bend starts.
    bend_z: f64,
    /// Radius of the bend's centre line.
    bend_radius: f64,
}

fn layout(r: &Request, od_a: f64, od_b: f64) -> Layout {
    // Outside and bore step by the same amount: every end is a wall and a half taper thick at its base.
    let step = (od_b - od_a) / 2.0;
    let cone = round(step.abs());
    let shift = if cone > 0.0 {
        r.wall * 22.5_f64.to_radians().tan()
    } else {
        0.0
    };
    let (bore_shift, outside_shift) = if step > 0.0 { (shift, 0.0) } else { (0.0, shift) };
    Layout {
        bore_z: round(r.sleeve_length + bore_shift),
        outside_z: round(r.sleeve_length + outside_shift),
        cone,
        bend_z: round(r.sleeve_length + shift + cone),
        bend_radius: round(od_b / 2.0 + INNER_BEND),
    }
}

/// A circle on the bend's lower end, turned about the bend's axis.
fn bend_steps(sketch: usize, c: [f64; 2], diameter: f64, r: &Request, l: &Layout, op: &str) -> [Step; 4] {
    let sketching = |command: &'static str, params: Value| Step {
        command,
        params,
        part: NO_BODY,
        creates: false,
    };
    [
        sketching(SKETCH_CREATE, json!({"plane": "XY", "offset": l.bend_z})),
        sketching(
            "sketch.circle.center",
            json!({"center": c, "diameter": round(diameter)}),
        ),
        sketching("sketch.finish", json!({})),
        Step {
            command: "solid.revolve",
            params: json!({
                "sketch": sketch_ref(sketch),
                "axis": {"origin": [round(c[0] + l.bend_radius), c[1], l.bend_z], "dir": [0.0, 1.0, 0.0]},
                "angle": r.angle_deg,
                "operation": op,
            }),
            part: 0,
            creates: false,
        },
    ]
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let (od_a_tip, od_a, id_a_tip, id_a_base) = end_dims(r.dia_a, &r.fit_a, r.wall, r.taper);
    let (od_b_tip, od_b, id_b_tip, id_b_base) = end_dims(r.dia_b, &r.fit_b, r.wall, r.taper);
    let id_a = id_a_tip.min(id_a_base);
    let id_b = id_b_tip.min(id_b_base);
    let l = layout(r, od_a, od_b);

    let reach = round(od_a.max(od_b) / 2.0);
    let c = [round(origin_x + reach), reach];
    let at = |z: f64| [c[0], c[1], z];
    let rad = r.angle_deg.to_radians();
    let dir = [round(rad.sin()), 0.0, round(rad.cos())];
    // Where the bend ends and the angled sleeve starts
    let b_start = [
        round(c[0] + l.bend_radius * (1.0 - rad.cos())),
        c[1],
        round(l.bend_z + l.bend_radius * rad.sin()),
    ];
    let mut out = Vec::new();

    // Lower sleeve, transition, bend and angled sleeve
    if od_a - od_a_tip > 1e-6 {
        out.push(Step {
            command: "solid.cone",
            params: json!({
                "base": at(0.0),
                "diameter": od_a_tip,
                "top_diameter": od_a,
                "height": r.sleeve_length,
                "body_name": BODY,
            }),
            part: 0,
            creates: true,
        });
        if l.outside_z > r.sleeve_length {
            out.push(cylinder_step(
                0,
                false,
                None,
                at(r.sleeve_length),
                od_a,
                l.outside_z - r.sleeve_length,
                Some("join"),
            ));
        }
    } else {
        out.push(cylinder_step(0, true, Some(BODY), at(0.0), od_a, l.outside_z, None));
    }
    if l.cone > 0.0 {
        out.push(cone_step(0, at(l.outside_z), od_a, od_b, l.cone, "join"));
        let top = round(l.outside_z + l.cone);
        if l.bend_z > top {
            out.push(cylinder_step(0, false, None, at(top), od_b, l.bend_z - top, Some("join")));
        }
    }
    out.extend(bend_steps(0, c, od_b, r, &l, "join"));
    out.push(cone_or_cylinder(b_start, od_b, od_b_tip, r.sleeve_length, dir));

    // Bore: the same pieces, cut through both ends
    out.push(cylinder_step(
        0,
        false,
        None,
        at(-OVERRUN),
        id_a,
        l.bore_z + OVERRUN,
        Some("cut"),
    ));
    if l.cone > 0.0 {
        out.push(cone_step(0, at(l.bore_z), id_a, id_b, l.cone, "cut"));
        let top = round(l.bore_z + l.cone);
        if l.bend_z > top {
            out.push(cylinder_step(0, false, None, at(top), id_b, l.bend_z - top, Some("cut")));
        }
    }
    // An inner fit widens towards its end, so the hose goes in easily and jams at the bottom
    if id_a_tip > id_a {
        let (d, h) = past_the_end(id_a, id_a_tip, r.sleeve_length);
        out.push(cone_axis_step(0, at(r.sleeve_length), id_a, d, h, Some([0.0, 0.0, -1.0]), "cut"));
    }
    out.extend(bend_steps(1, c, id_b, r, &l, "cut"));
    let bore = round(r.sleeve_length + OVERRUN);
    out.push(cylinder_axis_step(0, b_start, id_b, bore, dir, "cut"));
    if id_b_tip > id_b {
        let (d, h) = past_the_end(id_b, id_b_tip, r.sleeve_length);
        out.push(cone_axis_step(0, b_start, id_b, d, h, Some(dir), "cut"));
    }
    out
}

/// End diameter and height of a bore's cone that is `tip` wide at `length` and runs on past it.
fn past_the_end(base: f64, tip: f64, length: f64) -> (f64, f64) {
    let height = length + OVERRUN;
    (round(base + (tip - base) * height / length), round(height))
}

/// The angled sleeve's outside: a cone when it tapers.
fn cone_or_cylinder(base: [f64; 3], od: f64, od_tip: f64, length: f64, dir: [f64; 3]) -> Step {
    if od - od_tip > 1e-6 {
        cone_axis_step(0, base, od, od_tip, length, Some(dir), "join")
    } else {
        cylinder_axis_step(0, base, od, length, dir, "join")
    }
}

pub fn reply(r: &Request, body: &str) -> Value {
    let printing = if r.angle_deg < 60.0 {
        "45° elbow prints upright on Z = 0 without supports."
    } else {
        "90° elbow prints upright on Z = 0; the horizontal end needs supports."
    };
    json!({
        "body": body,
        "angle_deg": r.angle_deg,
        "notes": [printing],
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

    fn all_sizes() -> Vec<Request> {
        let mut out = Vec::new();
        for angle in ["45", "90"] {
            for (a, b) in [(35.0, 35.0), (100.0, 27.0), (27.0, 100.0), (150.0, 10.0), (10.0, 150.0)] {
                for (fit_a, fit_b) in [("outer", "outer"), ("inner", "outer"), ("outer", "inner")] {
                    out.push(
                        request(&json!({
                            "preset_a": "custom", "diameter_a": a, "fit_a": fit_a,
                            "preset_b": "custom", "diameter_b": b, "fit_b": fit_b,
                            "angle": angle,
                        }))
                        .unwrap(),
                    );
                }
            }
        }
        out
    }

    fn num(v: &Value) -> f64 {
        v.as_f64().unwrap()
    }

    #[test]
    fn the_bore_runs_past_both_ends() {
        for r in all_sizes() {
            let s = steps(&r, 0.0);
            let cuts: Vec<_> = s.iter().filter(|x| x.params["operation"] == "cut").collect();
            assert!(num(&cuts[0].params["base"][2]) < -0.5, "{r:?}");
            let bore = &cuts.last().unwrap().params;
            assert!(num(&bore["height"]) > r.sleeve_length + 0.5, "{r:?}");
        }
    }

    #[test]
    fn an_inner_fit_tapers_its_bore() {
        let r = request(&json!({"fit_a": "inner", "fit_b": "inner", "taper": 1.0})).unwrap();
        let s = steps(&r, 0.0);
        let cones: Vec<_> = s
            .iter()
            .filter(|x| x.command == "solid.cone" && x.params["operation"] == "cut")
            .collect();
        assert_eq!(cones.len(), 2);
        for cone in cones {
            let p = &cone.params;
            let (base, top) = (num(&p["diameter"]), num(&p["top_diameter"]));
            assert!((base - 34.5).abs() < 1e-9, "nominal minus half the taper at the bottom");
            let at_end = base + (top - base) * r.sleeve_length / num(&p["height"]);
            assert!((at_end - 35.5).abs() < 1e-6, "nominal plus half the taper at the end");
        }
        let straight = request(&json!({"fit_a": "inner", "fit_b": "inner", "taper": 0})).unwrap();
        assert!(steps(&straight, 0.0).iter().all(|x| x.command != "solid.cone"));
    }

    #[test]
    fn both_sleeves_stay_free_of_the_rest() {
        for r in all_sizes() {
            let (_, od_a, ..) = end_dims(r.dia_a, &r.fit_a, r.wall, r.taper);
            let (_, od_b, ..) = end_dims(r.dia_b, &r.fit_b, r.wall, r.taper);
            let l = layout(&r, od_a, od_b);
            assert!(l.bore_z >= r.sleeve_length && l.outside_z >= r.sleeve_length, "{r:?}");
            // The lowest point of the angled sleeve is above the lower sleeve
            let rad = r.angle_deg.to_radians();
            let lowest = l.bend_z + l.bend_radius * rad.sin() - od_b / 2.0 * rad.sin();
            assert!(lowest > r.sleeve_length, "{r:?}");
        }
    }

    #[test]
    fn the_transition_leans_45_degrees_at_full_wall_thickness() {
        for r in all_sizes() {
            let (_, od_a, id_a_tip, id_a) = end_dims(r.dia_a, &r.fit_a, r.wall, r.taper);
            let (_, od_b, id_b_tip, id_b) = end_dims(r.dia_b, &r.fit_b, r.wall, r.taper);
            let l = layout(&r, od_a, od_b);
            let bore_step = (id_b.min(id_b_tip) - id_a.min(id_a_tip)) / 2.0;
            assert!((bore_step - (od_b - od_a) / 2.0).abs() < 1e-6, "{r:?}");
            assert!((bore_step.abs() - l.cone).abs() < 1e-6, "{r:?}");
            if l.cone > 0.0 {
                let across = (od_a - id_a.min(id_a_tip)) / 2.0 + (l.outside_z - l.bore_z).abs();
                assert!(across * std::f64::consts::FRAC_1_SQRT_2 >= r.wall - 1e-6, "{r:?}");
            }
        }
    }
}
