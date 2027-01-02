use serde_json::{Value, json};

use crate::common::{
    NO_BODY, PlanError, SKETCH_CREATE, Step, choice, cylinder_step, field, number, round,
    sketch_ref,
};
use crate::presets::{FITS, PRESETS, resolve_diameter};

const PORT_RANGE: (f64, f64) = (5.0, 300.0);
const RADIUS_RANGE: (f64, f64) = (0.0, 50.0);
const MIN_RADIUS: f64 = 0.5;
const DIA_RANGE: (f64, f64) = (10.0, 200.0);
const PORT_SLEEVE_RANGE: (f64, f64) = (10.0, 120.0);
const HOSE_SLEEVE_RANGE: (f64, f64) = (12.0, 120.0);
const TRANSITION_RANGE: (f64, f64) = (0.0, 300.0);
const MIN_TRANSITION: f64 = 5.0;
const MIN_AUTO_TRANSITION: f64 = 10.0;
const WALL_RANGE: (f64, f64) = (1.2, 10.0);
const MIN_BORE: f64 = 4.0;
const MAX_PRINT_ANGLE: f64 = 45.0;
const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Rect-to-round adapter";

/// A rectangular outline centred on the adapter's axis; `radius` 0 means sharp corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

impl Rect {
    pub fn area(&self) -> f64 {
        self.width * self.height - (4.0 - std::f64::consts::PI) * self.radius * self.radius
    }

    /// The largest radial distance between this outline and a centred circle of `diameter`,
    /// taken at the points the loft pairs up: the side middles, the corner arcs' ends and the
    /// corner arcs' middles. The loft's walls lean at most this far over the transition.
    fn radial_step(&self, diameter: f64) -> f64 {
        let (a, b, r) = (self.width / 2.0, self.height / 2.0, self.radius);
        let c = diameter / 2.0;
        [
            a,
            b,
            (a - r).hypot(b),
            a.hypot(b - r),
            (a - r).hypot(b - r) + r,
        ]
        .iter()
        .map(|d| (d - c).abs())
        .fold(0.0, f64::max)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub port_width: f64,
    pub port_height: f64,
    pub port_fit: String,
    pub corner_radius: f64,
    pub port_sleeve_length: f64,
    pub hose_diameter: f64,
    pub hose_fit: String,
    pub hose_sleeve_length: f64,
    pub transition_length: f64,
    pub transition_auto: bool,
    pub wall: f64,
    pub outer: Rect,
    pub inner: Rect,
    pub hose_od: f64,
    pub hose_id: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let port_width = number(params, "port_width", 100.0, PORT_RANGE)?;
    let port_height = number(params, "port_height", 30.0, PORT_RANGE)?;
    let port_fit = choice(params, "port_fit", "inner", FITS)?;
    let corner_radius = number(params, "corner_radius", 3.0, RADIUS_RANGE)?;
    let port_sleeve_length = number(params, "port_sleeve_length", 30.0, PORT_SLEEVE_RANGE)?;

    let hose_preset = choice(params, "hose_preset", "shopvac-50", PRESETS)?;
    let custom = number(params, "hose_diameter", 50.0, DIA_RANGE)?;
    let hose_diameter = resolve_diameter(&hose_preset, custom, "hose_preset")?;
    let hose_fit = choice(params, "hose_fit", "outer", FITS)?;
    let hose_sleeve_length = number(params, "hose_sleeve_length", 35.0, HOSE_SLEEVE_RANGE)?;

    let raw_transition = number(params, "transition_length", 0.0, TRANSITION_RANGE)?;
    let wall = number(params, "wall", 2.4, WALL_RANGE)?;

    let max_radius = round(port_width.min(port_height) / 2.0 - 0.5);
    if corner_radius > 0.0 && corner_radius < MIN_RADIUS {
        return Err(field(
            "corner_radius",
            format!("must be 0 (sharp corners) or at least {MIN_RADIUS} mm"),
        ));
    }
    if corner_radius > max_radius {
        return Err(field(
            "corner_radius",
            format!("must be at most {max_radius} mm (half the shorter port side less 0.5 mm)"),
        ));
    }

    let given = Rect {
        width: port_width,
        height: port_height,
        radius: corner_radius,
    };
    let (outer, inner) = if port_fit == "outer" {
        // The port's duct slides over the adapter: the wall goes inside the given size. An inner
        // corner arc thinner than MIN_RADIUS would be a sliver, so the bore corner stays sharp
        // and only the corner wall gets a little thicker.
        let inner_radius = corner_radius - wall;
        let inner = Rect {
            width: round(port_width - 2.0 * wall),
            height: round(port_height - 2.0 * wall),
            radius: if inner_radius >= MIN_RADIUS {
                round(inner_radius)
            } else {
                0.0
            },
        };
        (given, inner)
    } else {
        let outer = Rect {
            width: round(port_width + 2.0 * wall),
            height: round(port_height + 2.0 * wall),
            radius: if corner_radius > 0.0 {
                round(corner_radius + wall)
            } else {
                0.0
            },
        };
        (outer, given)
    };
    if inner.width.min(inner.height) < MIN_BORE {
        return Err(field(
            "wall",
            "leaves too narrow a rectangular bore (minimum 4 mm)",
        ));
    }

    let (hose_od, hose_id) = if hose_fit == "outer" {
        (round(hose_diameter), round(hose_diameter - 2.0 * wall))
    } else {
        (round(hose_diameter + 2.0 * wall), round(hose_diameter))
    };
    if hose_id < MIN_BORE {
        return Err(field("wall", "leaves too narrow a hose bore (minimum 4 mm)"));
    }

    if raw_transition != 0.0 && raw_transition < MIN_TRANSITION {
        return Err(field(
            "transition_length",
            format!("must be 0 (auto) or at least {MIN_TRANSITION} mm"),
        ));
    }

    let mut r = Request {
        port_width,
        port_height,
        port_fit,
        corner_radius,
        port_sleeve_length,
        hose_diameter,
        hose_fit,
        hose_sleeve_length,
        transition_length: raw_transition,
        transition_auto: raw_transition == 0.0,
        wall,
        outer,
        inner,
        hose_od,
        hose_id,
    };
    if r.transition_auto {
        r.transition_length = r.support_free_length();
    }
    Ok(r)
}

impl Request {
    /// How far the transition's walls move sideways, outside or bore, whichever is more.
    fn radial_step(&self) -> f64 {
        round(
            self.outer
                .radial_step(self.hose_od)
                .max(self.inner.radial_step(self.hose_id)),
        )
    }

    /// The steepest lean of the transition's walls from vertical, in degrees.
    pub fn wall_angle_deg(&self) -> f64 {
        self.radial_step()
            .atan2(self.transition_length)
            .to_degrees()
    }

    /// The shortest whole-millimetre transition whose walls stay within 45° of vertical.
    pub fn support_free_length(&self) -> f64 {
        let tan = MAX_PRINT_ANGLE.to_radians().tan();
        round((self.radial_step() / tan).ceil().max(MIN_AUTO_TRANSITION))
    }

    pub fn support_free(&self) -> bool {
        self.wall_angle_deg() <= MAX_PRINT_ANGLE + 1e-9
    }

    pub fn total_height(&self) -> f64 {
        round(self.port_sleeve_length + self.transition_length + self.hose_sleeve_length)
    }
}

fn sketch_steps(z: f64, drawing: Step) -> [Step; 3] {
    let on_plane = |command: &'static str, params: Value| Step {
        command,
        params,
        part: NO_BODY,
        creates: false,
    };
    [
        on_plane(SKETCH_CREATE, json!({"plane": "XY", "offset": round(z)})),
        drawing,
        on_plane("sketch.finish", json!({})),
    ]
}

fn rect_step(c: [f64; 2], rect: &Rect) -> Step {
    let p0 = [round(c[0] - rect.width / 2.0), round(c[1] - rect.height / 2.0)];
    let p1 = [round(c[0] + rect.width / 2.0), round(c[1] + rect.height / 2.0)];
    let (command, params) = if rect.radius > 0.0 {
        (
            "sketch.rectangle.rounded",
            json!({"p0": p0, "p1": p1, "radius": round(rect.radius)}),
        )
    } else {
        ("sketch.rectangle.two_point", json!({"p0": p0, "p1": p1}))
    };
    Step {
        command,
        params,
        part: NO_BODY,
        creates: false,
    }
}

fn circle_step(c: [f64; 2], diameter: f64) -> Step {
    Step {
        command: "sketch.circle.center",
        params: json!({"center": c.map(round), "diameter": round(diameter)}),
        part: NO_BODY,
        creates: false,
    }
}

/// Extrudes sketch `sketch` downwards by `distance`: the port sleeve or its bore.
fn extrude_down_step(sketch: usize, distance: f64, creates: bool) -> Step {
    let mut params = json!({
        "sketch": sketch_ref(sketch),
        "distance": round(distance),
        "direction": "negative",
        "operation": if creates { "new" } else { "cut" },
    });
    if creates {
        params["body_name"] = json!(BODY);
    }
    Step {
        command: "solid.extrude",
        params,
        part: 0,
        creates,
    }
}

fn loft_step(from: usize, to: usize, op: &str) -> Step {
    Step {
        command: "solid.loft",
        params: json!({
            "sections": [{"sketch": sketch_ref(from)}, {"sketch": sketch_ref(to)}],
            "operation": op,
        }),
        part: 0,
        creates: false,
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach_x = round(r.outer.width.max(r.hose_od) / 2.0);
    let reach_y = round(r.outer.height.max(r.hose_od) / 2.0);
    let c = [round(origin_x + reach_x), reach_y];
    let z_port = r.port_sleeve_length;
    let z_hose = round(z_port + r.transition_length);
    let mut out = Vec::new();

    // Port sleeve (Z = 0 .. z_port), extruded down from the outer outline (sketch 0)
    out.extend(sketch_steps(z_port, rect_step(c, &r.outer)));
    out.push(extrude_down_step(0, z_port, true));

    // Transition (Z = z_port .. z_hose): an exact loft to the hose's outer circle (sketch 1)
    out.extend(sketch_steps(z_hose, circle_step(c, r.hose_od)));
    out.push(loft_step(0, 1, "join"));

    // Hose sleeve (Z = z_hose .. top)
    out.push(cylinder_step(
        0,
        false,
        None,
        [c[0], c[1], z_hose],
        r.hose_od,
        r.hose_sleeve_length,
        Some("join"),
    ));

    // Bore: the same three pieces from the inner outlines (sketches 2 and 3), cut through
    out.extend(sketch_steps(z_port, rect_step(c, &r.inner)));
    out.push(extrude_down_step(2, z_port + OVERRUN, false));
    out.extend(sketch_steps(z_hose, circle_step(c, r.hose_id)));
    out.push(loft_step(2, 3, "cut"));
    out.push(cylinder_step(
        0,
        false,
        None,
        [c[0], c[1], z_hose],
        r.hose_id,
        r.hose_sleeve_length + OVERRUN,
        Some("cut"),
    ));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let angle = (r.wall_angle_deg() * 10.0).round() / 10.0;
    let mut notes = Vec::new();
    if r.support_free() {
        notes.push(
            "Print upright with the rectangular port on Z = 0 without supports (transition walls within 45° of vertical)."
                .to_string(),
        );
    } else {
        notes.push(format!(
            "The transition walls lean up to {angle}° from vertical: set transition_length to at least {} mm to print upright without supports, or add supports.",
            r.support_free_length()
        ));
    }
    if r.transition_auto {
        notes.push(format!(
            "transition_length 0 (auto) picked {} mm, the shortest support-free transition.",
            r.transition_length
        ));
    }
    notes.push("Use 3–4 perimeters so the flat rectangular walls stay airtight and rigid.".to_string());
    json!({
        "body": body,
        "port_width": r.port_width,
        "port_height": r.port_height,
        "port_fit": r.port_fit,
        "hose_diameter": r.hose_diameter,
        "hose_fit": r.hose_fit,
        "transition_length": r.transition_length,
        "wall_angle_deg": angle,
        "support_free": r.support_free(),
        "total_height": r.total_height(),
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::{NO_BODY, SKETCH_CREATE, sketch_ref};

    fn field_of(params: Value) -> &'static str {
        match request(&params) {
            Err(PlanError::Field { field, .. }) => field,
            Ok(_) => "<accepted>",
        }
    }

    fn by_command<'a>(s: &'a [Step], command: &str) -> Vec<&'a Step> {
        s.iter().filter(|x| x.command == command).collect()
    }

    fn all_finite(v: &Value) -> bool {
        match v {
            Value::Number(n) => n.as_f64().is_some_and(f64::is_finite),
            Value::Array(a) => a.iter().all(all_finite),
            Value::Object(o) => o.values().all(all_finite),
            _ => true,
        }
    }

    #[test]
    fn defaults_follow_the_fits() {
        let r = request(&json!({})).unwrap();
        // Inner port fit: the 100 x 30 port slides into the adapter, so the wall goes outside.
        assert_eq!(r.inner, Rect { width: 100.0, height: 30.0, radius: 3.0 });
        assert_eq!(r.outer, Rect { width: 104.8, height: 34.8, radius: 5.4 });
        // Outer hose fit on a 50 mm hose: the hose slides over the adapter.
        assert_eq!((r.hose_od, r.hose_id), (50.0, 45.2));
        assert!(r.transition_auto);
        assert_eq!(r.total_height(), r.port_sleeve_length + r.transition_length + r.hose_sleeve_length);
    }

    #[test]
    fn outer_port_fit_puts_the_wall_inside() {
        let r = request(&json!({"port_fit": "outer", "corner_radius": 6.0})).unwrap();
        assert_eq!(r.outer, Rect { width: 100.0, height: 30.0, radius: 6.0 });
        assert_eq!(r.inner, Rect { width: 95.2, height: 25.2, radius: 3.6 });
        let r = request(&json!({"hose_fit": "inner", "hose_preset": "vac-35"})).unwrap();
        assert_eq!((r.hose_od, r.hose_id), (39.8, 35.0));
    }

    #[test]
    fn auto_transition_is_the_shortest_support_free_length() {
        // Largest radial step of the default outlines: the corner of the 104.8 x 34.8 outline
        // (radius 5.4) against the 50 mm circle, sqrt(47^2 + 12^2) + 5.4 - 25 = 28.908 mm.
        let r = request(&json!({})).unwrap();
        assert_eq!(r.transition_length, 29.0);
        assert_eq!(r.support_free_length(), 29.0);
        assert!(r.wall_angle_deg() <= 45.0);
        assert!((r.wall_angle_deg() - 28.908_f64.atan2(29.0).to_degrees()).abs() < 0.01);

        for params in [
            json!({"port_width": 200.0, "port_height": 20.0, "hose_preset": "dust-100"}),
            json!({"port_width": 40.0, "port_height": 20.0, "hose_preset": "shopvac-63"}),
            json!({"port_width": 60.0, "port_height": 60.0, "corner_radius": 0.0}),
            json!({"port_width": 52.0, "port_height": 48.0, "hose_preset": "shopvac-50", "hose_fit": "inner"}),
        ] {
            let r = request(&params).unwrap();
            assert!(r.transition_auto);
            assert!(r.transition_length >= 10.0, "{params}");
            assert!(r.wall_angle_deg() <= 45.0, "{params}: {}", r.wall_angle_deg());
            assert_eq!(reply(&r, BODY)["support_free"], json!(true), "{params}");
        }
    }

    #[test]
    fn a_steep_transition_is_reported_not_refused() {
        let r = request(&json!({"transition_length": 15.0})).unwrap();
        assert!(!r.transition_auto);
        assert_eq!(r.transition_length, 15.0);
        assert!(r.wall_angle_deg() > 45.0);
        let out = reply(&r, BODY);
        assert_eq!(out["support_free"], json!(false));
        assert_eq!(out["wall_angle_deg"], json!(62.6));
        assert_eq!(out["transition_length"], json!(15.0));
        let notes = out["notes"].to_string();
        assert!(notes.contains("transition_length") && notes.contains("29 mm"), "{notes}");
    }

    #[test]
    fn reply_reports_the_part() {
        let r = request(&json!({})).unwrap();
        let out = reply(&r, "Body7");
        assert_eq!(out["body"], json!("Body7"));
        assert_eq!(out["port_width"], json!(100.0));
        assert_eq!(out["port_height"], json!(30.0));
        assert_eq!(out["port_fit"], json!("inner"));
        assert_eq!(out["hose_diameter"], json!(50.0));
        assert_eq!(out["hose_fit"], json!("outer"));
        assert_eq!(out["transition_length"], json!(29.0));
        assert_eq!(out["wall_angle_deg"], json!(44.9));
        assert_eq!(out["support_free"], json!(true));
        assert_eq!(out["total_height"], json!(94.0));
    }

    #[test]
    fn invalid_input_names_its_field() {
        // Radius must stay below half the shorter port side (less 0.5 mm): 30 / 2 - 0.5 = 14.5.
        assert_eq!(field_of(json!({"corner_radius": 14.6})), "corner_radius");
        assert_eq!(field_of(json!({"corner_radius": 0.3})), "corner_radius");
        assert_eq!(field_of(json!({"corner_radius": 14.5})), "<accepted>");
        // Outer port fit on an 8 mm high port: 8 - 2 * 2.4 = 3.2 mm bore.
        assert_eq!(field_of(json!({"port_fit": "outer", "port_height": 8.0, "corner_radius": 0.0})), "wall");
        assert_eq!(field_of(json!({"hose_preset": "custom", "hose_diameter": 10.0, "wall": 4.0})), "wall");
        assert_eq!(field_of(json!({"transition_length": 3.0})), "transition_length");
        assert_eq!(field_of(json!({"transition_length": 301.0})), "transition_length");
        assert_eq!(field_of(json!({"hose_preset": "nope"})), "hose_preset");
        assert_eq!(field_of(json!({"port_fit": "loose"})), "port_fit");
        assert_eq!(field_of(json!({"port_width": "wide"})), "port_width");
        assert_eq!(field_of(json!({"port_height": 4.0})), "port_height");
        assert_eq!(field_of(json!({"wall": 0.5})), "wall");
        assert_eq!(field_of(json!([1, 2])), "params");
    }

    #[test]
    fn steps_build_sleeves_transition_and_bore() {
        let r = request(&json!({})).unwrap();
        let s = steps(&r, 10.0);

        // Four sketches: outer and inner outline at each end of the transition.
        let sketches = by_command(&s, SKETCH_CREATE);
        let offsets: Vec<Value> = sketches.iter().map(|x| x.params["offset"].clone()).collect();
        assert_eq!(offsets, vec![json!(30.0), json!(59.0), json!(30.0), json!(59.0)]);
        for x in s.iter().filter(|x| x.command.starts_with("sketch.")) {
            assert_eq!(x.part, NO_BODY, "{}", x.command);
            assert!(!x.creates);
        }

        // The body starts as the port sleeve, extruded down from the first outline to Z = 0.
        let first_solid = s.iter().find(|x| x.command.starts_with("solid.")).unwrap();
        assert!(first_solid.creates);
        assert_eq!(first_solid.command, "solid.extrude");
        assert_eq!(first_solid.params["sketch"], sketch_ref(0));
        assert_eq!(first_solid.params["direction"], json!("negative"));
        assert_eq!(first_solid.params["distance"], json!(30.0));
        assert_eq!(first_solid.params["operation"], json!("new"));
        assert_eq!(first_solid.params["body_name"], json!(BODY));
        assert_eq!(s.iter().filter(|x| x.creates).count(), 1);
        for x in s.iter().filter(|x| x.command.starts_with("solid.") && !x.creates) {
            assert_eq!(x.part, 0, "{}", x.command);
        }

        // An exact loft joins the outer outlines; a second loft cuts the bore between the inner ones.
        let lofts = by_command(&s, "solid.loft");
        assert_eq!(lofts.len(), 2);
        assert_eq!(lofts[0].params["operation"], json!("join"));
        assert_eq!(
            lofts[0].params["sections"],
            json!([{"sketch": sketch_ref(0)}, {"sketch": sketch_ref(1)}])
        );
        assert_eq!(lofts[1].params["operation"], json!("cut"));
        assert_eq!(
            lofts[1].params["sections"],
            json!([{"sketch": sketch_ref(2)}, {"sketch": sketch_ref(3)}])
        );

        // Placement: the part starts at origin_x and at Y = 0 (the 50 mm circle is the widest in Y).
        let rects = by_command(&s, "sketch.rectangle.rounded");
        assert_eq!(rects.len(), 2);
        assert_eq!(rects[0].params["p0"], json!([10.0, 7.6]));
        assert_eq!(rects[0].params["p1"], json!([114.8, 42.4]));
        assert_eq!(rects[0].params["radius"], json!(5.4));
        assert_eq!(rects[1].params["p0"], json!([12.4, 10.0]));
        assert_eq!(rects[1].params["radius"], json!(3.0));
        let circles = by_command(&s, "sketch.circle.center");
        assert_eq!(circles[0].params["center"], json!([62.4, 25.0]));
        assert_eq!(circles[0].params["diameter"], json!(50.0));
        assert_eq!(circles[1].params["diameter"], json!(45.2));

        // Hose sleeve on top of the transition, then its bore through the top.
        let cylinders = by_command(&s, "solid.cylinder");
        assert_eq!(cylinders.len(), 2);
        assert_eq!(cylinders[0].params["operation"], json!("join"));
        assert_eq!(cylinders[0].params["base"], json!([62.4, 25.0, 59.0]));
        assert_eq!(cylinders[0].params["height"], json!(35.0));
        assert_eq!(cylinders[1].params["operation"], json!("cut"));
        assert_eq!(cylinders[1].params["diameter"], json!(45.2));
        assert_eq!(cylinders[1].params["height"], json!(36.0));

        // The port bore is cut down from the inner outline, through the bottom.
        let extrudes = by_command(&s, "solid.extrude");
        assert_eq!(extrudes.len(), 2);
        assert_eq!(extrudes[1].params["operation"], json!("cut"));
        assert_eq!(extrudes[1].params["sketch"], sketch_ref(2));
        assert_eq!(extrudes[1].params["distance"], json!(31.0));

        // Every reference names a sketch made by an earlier step, after it was finished.
        let mut made = 0usize;
        let mut open = false;
        for x in &s {
            match x.command {
                SKETCH_CREATE => {
                    assert!(!open);
                    open = true;
                    made += 1;
                }
                "sketch.finish" => open = false,
                _ => {}
            }
            let text = x.params.to_string();
            for i in 0..4 {
                if text.contains(&sketch_ref(i).to_string()) {
                    assert!(i < made && !open, "{} uses sketch {i} too early", x.command);
                }
            }
        }
        assert!(!open);
    }

    #[test]
    fn sharp_corners_use_plain_rectangles() {
        // A 2 mm outer radius leaves no room for an inner one inside a 2.4 mm wall.
        let r = request(&json!({"port_fit": "outer", "corner_radius": 2.0})).unwrap();
        assert_eq!(r.inner.radius, 0.0);
        let s = steps(&r, 0.0);
        assert_eq!(by_command(&s, "sketch.rectangle.rounded").len(), 1);
        let plain = by_command(&s, "sketch.rectangle.two_point");
        assert_eq!(plain.len(), 1);
        assert!(plain[0].params.get("radius").is_none());

        let r = request(&json!({"corner_radius": 0.0})).unwrap();
        let s = steps(&r, 0.0);
        assert_eq!(by_command(&s, "sketch.rectangle.rounded").len(), 0);
        assert_eq!(by_command(&s, "sketch.rectangle.two_point").len(), 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        let cases = [
            Value::Null,
            json!("rect"),
            json!(42),
            json!([]),
            json!({"port_width": 1e308}),
            json!({"port_width": -1.0}),
            json!({"port_height": f64::MIN_POSITIVE}),
            json!({"wall": "thick"}),
            json!({"corner_radius": true}),
            json!({"hose_preset": 5}),
            json!({"hose_preset": "custom", "hose_diameter": null}),
            json!({"transition_length": null}),
            json!({"transition_length": [29]}),
            json!({"port_fit": {"x": 1}}),
            json!({"port_width": 300.0, "port_height": 5.0, "port_fit": "outer"}),
            json!({"port_width": 5.0, "port_height": 5.0, "corner_radius": 2.0, "wall": 10.0}),
            json!({
                "port_width": 300.0, "port_height": 300.0, "corner_radius": 50.0,
                "hose_preset": "custom", "hose_diameter": 10.0, "transition_length": 5.0
            }),
            json!({
                "port_width": 5.0, "port_height": 5.0, "port_fit": "inner", "wall": 10.0,
                "hose_preset": "custom", "hose_diameter": 200.0, "hose_fit": "inner",
                "transition_length": 300.0, "port_sleeve_length": 120.0, "hose_sleeve_length": 120.0
            }),
        ];
        for params in cases {
            if let Ok(r) = request(&params) {
                let s = steps(&r, 1e6);
                assert!(!s.is_empty());
                assert!(s.iter().all(|x| all_finite(&x.params)), "{params}");
                assert!(all_finite(&reply(&r, BODY)), "{params}");
                assert!(r.wall_angle_deg().is_finite());
            }
        }
    }
}
