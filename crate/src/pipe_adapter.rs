//! Threaded pipe adapter: two ends in one part, each a modelled G (BSPP), NPT or US garden hose
//! thread (male or female) or a hose barb, with a hex grip and a bore through the whole part.
//!
//! The part stands on Z = 0 along +Z, as it prints. [`request`] puts the ends in printing order: a
//! female end goes up, so the flat washer seat at its bottom faces up; with two female ends the
//! larger one goes down and its seat needs support. The hex's underside is chamfered at 45° down
//! to a hexagon inside the lower end's shaft, so it needs no support either.
//!
//! The host cuts the threads (`solid.thread`, modelled) and sets each face to the thread's own
//! size. The faces made here are free at both ends: a female thread ends in a relief groove above
//! its seat, a lower male thread at an undercut neck below the hex.

use serde_json::{Value, json};

use crate::common::{
    NO_BODY, PlanError, SKETCH_CREATE, Step, choice, cone_step, cylinder_step, field, number,
    round, sketch_ref,
};

const INCH: f64 = 25.4;
const HOSE_RANGE: (f64, f64) = (4.0, 50.0);
const BARBS_RANGE: (f64, f64) = (1.0, 6.0);
const WALL_RANGE: (f64, f64) = (1.2, 10.0);
const CLEARANCE_RANGE: (f64, f64) = (0.0, 0.4);
const LENGTH_RANGE: (f64, f64) = (6.0, 60.0);
const BORE_RANGE: (f64, f64) = (1.5, 60.0);
const HEX_RANGE: (f64, f64) = (8.0, 120.0);
/// The hex's height above its chamfer, for a wrench.
const GRIP_HEIGHT: f64 = 8.0;
/// Material between two female ends, or under a female end's seat.
const FLOOR: f64 = 3.0;
/// Width of the washer seat's ring, at least.
const SEAT: f64 = 1.5;
/// Height kept free for a flat washer below a G or garden hose thread.
const WASHER: f64 = 2.5;
/// Plain shaft between a barb and the hex.
const COLLAR: f64 = 3.0;
/// How far the corners of the chamfer's lower hexagon stay inside the shaft below.
const INSIDE: f64 = 0.3;
const OVERRUN: f64 = 1.0;
const MIN_BORE: f64 = 1.5;

pub const BODY: &str = "Pipe adapter";

pub const CONNECTIONS: &[&str] = &["thread", "barb"];
pub const GENDERS: &[&str] = &["male", "female"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standard {
    G,
    Npt,
    GardenHose,
}

#[derive(Debug, PartialEq)]
pub struct Thread {
    pub key: &'static str,
    pub label: &'static str,
    /// What `solid.thread` reads.
    pub designation: &'static str,
    pub standard: Standard,
    /// The male thread's major diameter; for NPT the pipe's outside diameter.
    pub major: f64,
    pub tpi: f64,
    /// The hole a female thread starts from: the basic minor diameter, or NPT's tap drill.
    pub hole: f64,
    /// Default length of a male thread.
    pub male: f64,
    /// Default depth of a female end, from its rim to its seat.
    pub female: f64,
}

const fn g(
    key: &'static str,
    label: &'static str,
    designation: &'static str,
    dims: [f64; 5],
) -> Thread {
    let [major, tpi, hole, male, female] = dims;
    Thread { key, label, designation, standard: Standard::G, major, tpi, hole, male, female }
}

const fn npt(
    key: &'static str,
    label: &'static str,
    designation: &'static str,
    dims: [f64; 5],
) -> Thread {
    let [major, tpi, hole, male, female] = dims;
    Thread { key, label, designation, standard: Standard::Npt, major, tpi, hole, male, female }
}

/// G: ISO 228-1 major and minor diameters. NPT: ASME B1.20.1 pipe diameters and the usual tap
/// drills. Garden hose: 3/4-11.5 NH, 1.0625 in; the app lists no such series, so it is written as
/// a custom 60° thread.
pub const THREADS: &[Thread] = &[
    g("g-1/8", "G 1/8", "G 1/8", [9.728, 28.0, 8.566, 8.0, 8.0]),
    g("g-1/4", "G 1/4", "G 1/4", [13.157, 19.0, 11.445, 12.0, 10.0]),
    g("g-3/8", "G 3/8", "G 3/8", [16.662, 19.0, 14.95, 12.0, 10.0]),
    g("g-1/2", "G 1/2", "G 1/2", [20.955, 14.0, 18.631, 14.0, 12.0]),
    g("g-3/4", "G 3/4", "G 3/4", [26.441, 14.0, 24.117, 16.0, 12.0]),
    g("g-1", "G 1", "G 1", [33.249, 11.0, 30.291, 18.0, 14.0]),
    npt("npt-1/8", "1/8 NPT", "1/8-27 NPT", [10.287, 27.0, 8.433, 10.0, 9.0]),
    npt("npt-1/4", "1/4 NPT", "1/4-18 NPT", [13.716, 18.0, 11.113, 14.0, 13.0]),
    npt("npt-3/8", "3/8 NPT", "3/8-18 NPT", [17.145, 18.0, 14.288, 14.0, 13.0]),
    npt("npt-1/2", "1/2 NPT", "1/2-14 NPT", [21.336, 14.0, 17.859, 18.0, 17.0]),
    npt("npt-3/4", "3/4 NPT", "3/4-14 NPT", [26.67, 14.0, 23.416, 19.0, 17.0]),
    npt("npt-1", "1 NPT", "1-11 1/2 NPT", [33.401, 11.5, 29.369, 23.0, 21.0]),
    Thread {
        key: "garden-hose",
        label: "3/4-11.5 garden hose",
        designation: "Custom 26.9875x2.208696x60",
        standard: Standard::GardenHose,
        major: 26.9875,
        tpi: 11.5,
        hole: 24.596,
        male: 14.0,
        female: 12.0,
    },
];

impl Thread {
    pub fn pitch(&self) -> f64 {
        INCH / self.tpi
    }

    /// The clearance the host may cut the thread with: none on a taper thread.
    pub fn clearance(&self, wanted: f64) -> f64 {
        if self.standard == Standard::Npt { 0.0 } else { wanted }
    }

    /// A diameter just inside the male thread's root, all along a taper thread.
    pub fn root(&self, length: f64, clearance: f64) -> f64 {
        let p = self.pitch();
        let depth = match self.standard {
            Standard::G => 0.640327 * p,
            Standard::Npt => 0.8 * p,
            Standard::GardenHose => 0.541266 * p,
        };
        let taper = if self.standard == Standard::Npt { length / 16.0 } else { 0.0 };
        self.major - 2.0 * (depth + self.clearance(clearance)) - taper - 0.1
    }

    /// The relief groove's diameter: just outside the female thread's root.
    pub fn relief(&self, clearance: f64) -> f64 {
        self.major + 2.0 * self.clearance(clearance) + 0.4
    }

    /// The relief groove's height above the seat, up to where its 45° roof starts.
    pub fn relief_height(&self) -> f64 {
        match self.standard {
            Standard::Npt => self.pitch(),
            _ => WASHER,
        }
    }

    /// Height of the relief groove's 45° roof, down to the thread's hole.
    fn roof(&self, clearance: f64) -> f64 {
        (self.relief(clearance) - self.hole) / 2.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum End {
    Male { thread: &'static Thread, length: f64 },
    Female { thread: &'static Thread, depth: f64 },
    Barb { hose: f64, grip: f64 },
}

impl End {
    fn is_female(&self) -> bool {
        matches!(self, End::Female { .. })
    }

    /// The diameter the hex must cover, without a female end's wall.
    fn outside(&self, clearance: f64) -> f64 {
        match self {
            End::Male { thread, .. } => thread.major,
            End::Female { thread, .. } => thread.relief(clearance),
            End::Barb { hose, grip } => hose + 2.0 * grip,
        }
    }

    /// The largest bore this end leaves room for.
    fn bore(&self, wall: f64, clearance: f64) -> f64 {
        match self {
            End::Male { thread, length } => thread.root(*length, clearance) - 2.0 * wall,
            End::Female { thread, .. } => thread.hole - 2.0 * SEAT,
            End::Barb { hose, .. } => hose - 2.0 * wall,
        }
    }

    pub fn label(&self) -> String {
        match self {
            End::Male { thread, .. } => format!("{} male", thread.label),
            End::Female { thread, .. } => format!("{} female", thread.label),
            End::Barb { hose, .. } => format!("{hose} mm hose barb"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub lower: End,
    pub upper: End,
    /// End B stands at the bottom.
    pub swapped: bool,
    pub barbs: usize,
    pub wall: f64,
    pub clearance: f64,
    pub bore: f64,
    pub hex: f64,
}

/// A tenth of the hose's inside diameter, at least 0.5 mm, to 0.05 mm.
fn barb_grip(hose: f64) -> f64 {
    round(((hose * 0.1).max(0.5) * 20.0).round() / 20.0)
}

/// Length of one barb's ramp: at most 45° from the axis.
fn ramp(hose: f64, grip: f64) -> f64 {
    round((3.0 * grip).max(0.5 * hose))
}

struct Keys {
    connection: &'static str,
    thread: &'static str,
    gender: &'static str,
    length: &'static str,
    hose: &'static str,
}

const A: Keys = Keys {
    connection: "connection_a",
    thread: "thread_a",
    gender: "gender_a",
    length: "thread_length_a",
    hose: "hose_a",
};
const B: Keys = Keys {
    connection: "connection_b",
    thread: "thread_b",
    gender: "gender_b",
    length: "thread_length_b",
    hose: "hose_b",
};

/// A number that is 0 for automatic, or within `range`.
fn optional(
    params: &Value,
    key: &'static str,
    range: (f64, f64),
) -> Result<Option<f64>, PlanError> {
    let v = number(params, key, 0.0, (0.0, range.1))?;
    if v == 0.0 {
        Ok(None)
    } else if v < range.0 {
        Err(field(key, format!("must be 0 (automatic) or at least {}", range.0)))
    } else {
        Ok(Some(v))
    }
}

fn end(
    params: &Value,
    keys: &Keys,
    default: (&str, &str, &str),
    clearance: f64,
) -> Result<End, PlanError> {
    if choice(params, keys.connection, default.0, CONNECTIONS)? == "barb" {
        let hose = number(params, keys.hose, 13.0, HOSE_RANGE)?;
        return Ok(End::Barb { hose, grip: barb_grip(hose) });
    }
    let names: Vec<&str> = THREADS.iter().map(|t| t.key).collect();
    let key = choice(params, keys.thread, default.1, &names)?;
    let thread = THREADS
        .iter()
        .find(|t| t.key == key)
        .ok_or_else(|| field(keys.thread, "unknown thread"))?;
    let length = optional(params, keys.length, LENGTH_RANGE)?;
    if choice(params, keys.gender, default.2, GENDERS)? == "male" {
        return Ok(End::Male { thread, length: length.unwrap_or(thread.male) });
    }
    let depth = length.unwrap_or(thread.female);
    let least = thread.relief_height() + thread.roof(clearance) + 2.0 * thread.pitch();
    if depth < least {
        return Err(field(
            keys.length,
            format!("too short for a female {}: at least {:.1} mm", thread.label, (least * 10.0).ceil() / 10.0),
        ));
    }
    Ok(End::Female { thread, depth })
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let wall = number(params, "wall", 2.0, WALL_RANGE)?;
    let clearance = number(params, "clearance", 0.2, CLEARANCE_RANGE)?;
    let barbs = number(params, "barbs", 3.0, BARBS_RANGE)?;
    if barbs.fract() != 0.0 {
        return Err(field("barbs", "must be a whole number"));
    }
    let a = end(params, &A, ("thread", "g-3/4", "female"), clearance)?;
    let b = end(params, &B, ("barb", "g-1/2", "male"), clearance)?;
    if let (End::Barb { .. }, End::Barb { .. }) = (&a, &b) {
        return Err(field(
            "connection_b",
            "one end must be a thread; for a barb on both ends use Hose Barb in FDM Toolkit",
        ));
    }
    // A female end goes up; otherwise the wider end goes down.
    let swapped = if a.is_female() != b.is_female() {
        a.is_female()
    } else {
        b.outside(clearance) > a.outside(clearance)
    };
    let (lower, upper) = if swapped { (b, a) } else { (a, b) };

    let widest = round(lower.bore(wall, clearance).min(upper.bore(wall, clearance)));
    if widest < MIN_BORE {
        return Err(field("wall", "leaves too narrow a bore"));
    }
    let bore = match optional(params, "bore", BORE_RANGE)? {
        Some(d) if d > widest => {
            return Err(field(
                "bore",
                format!("must be at most {:.1} mm for these ends and this wall", (widest * 10.0).floor() / 10.0),
            ));
        }
        Some(d) => d,
        None => (widest * 10.0).floor() / 10.0,
    };
    let cover = |e: &End| {
        let extra = if e.is_female() { 2.0 * wall } else { 4.0 };
        e.outside(clearance) + extra
    };
    let least = cover(&lower).max(cover(&upper)).ceil();
    let hex = match optional(params, "hex_size", HEX_RANGE)? {
        Some(s) if s < least => {
            return Err(field(
                "hex_size",
                format!("must be at least {least} mm for these ends and this wall"),
            ));
        }
        Some(s) => s,
        None => least,
    };
    let barbs = barbs as usize;
    Ok(Request { lower, upper, swapped, barbs, wall, clearance, bore, hex })
}

impl Request {
    /// The plain shaft right below the hex, on a lower male or barb end.
    fn neck(&self) -> f64 {
        match &self.lower {
            End::Male { thread, length } => thread.root(*length, self.clearance),
            End::Barb { hose, .. } => *hose,
            End::Female { .. } => self.hex,
        }
    }

    /// Width and height of the 45° chamfer under the hex; none over a female end, whose hex
    /// stands on the bed.
    pub fn chamfer(&self) -> f64 {
        if self.lower.is_female() {
            return 0.0;
        }
        let corner = self.neck() / 2.0 - INSIDE;
        round(self.hex / 2.0 - corner * 3f64.sqrt() / 2.0)
    }

    /// Where the hex starts: the lower end's length below it.
    pub fn lower_length(&self) -> f64 {
        round(match &self.lower {
            End::Male { thread, length } => length + thread.pitch(),
            End::Barb { hose, grip } => self.barbs as f64 * ramp(*hose, *grip) + COLLAR,
            End::Female { .. } => 0.0,
        })
    }

    pub fn hex_height(&self) -> f64 {
        let below = match &self.lower {
            End::Female { depth, .. } => *depth,
            _ => 0.0,
        };
        round(match &self.upper {
            // The seat stays above the chamfer, where the hex has its full width.
            End::Female { depth, .. } => below + self.chamfer().max(FLOOR) + depth,
            _ if self.lower.is_female() => below + FLOOR.max(GRIP_HEIGHT - below),
            _ => self.chamfer() + GRIP_HEIGHT,
        })
    }

    pub fn upper_length(&self) -> f64 {
        round(match &self.upper {
            End::Male { length, .. } => *length,
            End::Barb { hose, grip } => {
                COLLAR + self.barbs as f64 * (grip + ramp(*hose, *grip))
            }
            End::Female { .. } => 0.0,
        })
    }

    pub fn height(&self) -> f64 {
        round(self.lower_length() + self.hex_height() + self.upper_length())
    }
}

/// The host command that cuts a modelled thread. Its face carries the body, see `run_steps`.
pub const THREAD: &str = "solid.thread";

fn thread_step(
    c: [f64; 2],
    diameter: f64,
    z: (f64, f64),
    from: f64,
    thread: &Thread,
    clearance: f64,
) -> Step {
    let x = round(c[0] + diameter / 2.0);
    let mut params = json!({
        "faces": [{ "point": [x, round(c[1]), round((z.0 + z.1) / 2.0)] }],
        "designation": thread.designation,
        "modeled": true,
        "tip": "start",
        "from": [x, round(c[1]), round(from)],
    });
    let clearance = thread.clearance(clearance);
    if clearance > 0.0 {
        params["clearance"] = json!(round(clearance));
    }
    Step { command: THREAD, params, part: 0, creates: false }
}

fn cut_cylinder(c: [f64; 2], z: f64, d: f64, h: f64) -> Step {
    cylinder_step(0, false, None, [c[0], c[1], z], d, h, Some("cut"))
}

fn join_cylinder(c: [f64; 2], z: f64, d: f64, h: f64) -> Step {
    cylinder_step(0, false, None, [c[0], c[1], z], d, h, Some("join"))
}

/// Cuts a female end whose rim is at `rim`; `up` when it opens upwards.
fn female(out: &mut Vec<Step>, c: [f64; 2], rim: f64, up: bool, t: &Thread, depth: f64, cl: f64) {
    let (relief, roof) = (t.relief(cl), t.roof(cl));
    let plain = t.relief_height();
    if up {
        let seat = rim - depth;
        out.push(cut_cylinder(c, seat, t.hole, depth + OVERRUN));
        out.push(cut_cylinder(c, seat, relief, plain));
        out.push(cone_step(0, [c[0], c[1], seat + plain], relief, t.hole, roof, "cut"));
        out.push(thread_step(c, t.hole, (seat + plain + roof, rim), rim, t, cl));
    } else {
        let seat = rim + depth;
        out.push(cut_cylinder(c, rim - OVERRUN, t.hole, depth + OVERRUN));
        out.push(cut_cylinder(c, seat - plain, relief, plain));
        out.push(cone_step(0, [c[0], c[1], seat - plain - roof], t.hole, relief, roof, "cut"));
        out.push(thread_step(c, t.hole, (rim, seat - plain - roof), rim, t, cl));
    }
}

/// Angles of the hexagon's edge midpoints, degrees.
const FLATS: [f64; 6] = [30.0, 90.0, 150.0, 210.0, 270.0, 330.0];

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach = r.hex / 3f64.sqrt();
    let c = [round(origin_x + reach), round(reach)];
    let base = r.lower_length();
    let hex_height = r.hex_height();
    let top = round(base + hex_height);
    let mut out = vec![
        Step {
            command: SKETCH_CREATE,
            params: json!({
                "plane": { "origin": [c[0], c[1], base], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0] },
            }),
            part: NO_BODY,
            creates: false,
        },
        Step {
            command: "sketch.polygon.circumscribed",
            params: json!({ "center": [0.0, 0.0], "diameter": round(r.hex), "sides": 6, "angle": 90 }),
            part: NO_BODY,
            creates: false,
        },
        Step { command: "sketch.finish", params: json!({}), part: NO_BODY, creates: false },
        Step {
            command: "solid.extrude",
            params: json!({
                "sketch": sketch_ref(0),
                "distance": hex_height,
                "operation": "new",
                "body_name": BODY,
            }),
            part: 0,
            creates: true,
        },
    ];
    if r.chamfer() > 0.0 {
        let edges: Vec<Value> = FLATS
            .iter()
            .map(|a| {
                let (s, k) = a.to_radians().sin_cos();
                json!([round(c[0] + r.hex / 2.0 * k), round(c[1] + r.hex / 2.0 * s), base])
            })
            .collect();
        out.push(Step {
            command: "solid.chamfer",
            params: json!({ "edges": edges, "distance": r.chamfer(), "tangent_chain": false }),
            part: NO_BODY,
            creates: false,
        });
    }
    let cl = r.clearance;
    match &r.lower {
        End::Male { thread, length } => {
            // The neck runs on into the hex, so the chamfered hex sits on a full shaft.
            out.push(join_cylinder(c, 0.0, r.neck(), base + r.chamfer()));
            out.push(join_cylinder(c, 0.0, thread.major, *length));
        }
        End::Barb { hose, grip } => {
            out.push(join_cylinder(c, 0.0, *hose, base + r.chamfer()));
            let l = ramp(*hose, *grip);
            for k in 0..r.barbs {
                out.push(cone_step(0, [c[0], c[1], k as f64 * l], *hose, hose + 2.0 * grip, l, "join"));
            }
        }
        End::Female { .. } => {}
    }
    match &r.upper {
        End::Male { thread, length } => {
            out.push(join_cylinder(c, top, thread.major, *length));
        }
        End::Barb { hose, grip } => {
            out.push(join_cylinder(c, top, *hose, r.upper_length()));
            let l = ramp(*hose, *grip);
            for k in 0..r.barbs {
                let z = top + COLLAR + k as f64 * (grip + l);
                out.push(cone_step(0, [c[0], c[1], z], *hose, hose + 2.0 * grip, *grip, "join"));
                out.push(cone_step(0, [c[0], c[1], z + grip], hose + 2.0 * grip, *hose, l, "join"));
            }
        }
        End::Female { .. } => {}
    }
    out.push(cut_cylinder(c, -OVERRUN, r.bore, r.height() + 2.0 * OVERRUN));
    match &r.lower {
        End::Male { thread, length } => {
            out.push(thread_step(c, thread.major, (0.0, *length), 0.0, thread, cl));
        }
        End::Female { thread, depth } => female(&mut out, c, 0.0, false, thread, *depth, cl),
        End::Barb { .. } => {}
    }
    match &r.upper {
        End::Male { thread, length } => {
            out.push(thread_step(c, thread.major, (top, top + length), top + length, thread, cl));
        }
        End::Female { thread, depth } => female(&mut out, c, top, true, thread, *depth, cl),
        End::Barb { .. } => {}
    }
    out
}

pub fn notes(r: &Request) -> Vec<&'static str> {
    let ends = [&r.lower, &r.upper];
    let has = |s: Standard| {
        ends.iter().any(|e| match e {
            End::Male { thread, .. } | End::Female { thread, .. } => thread.standard == s,
            End::Barb { .. } => false,
        })
    };
    let mut notes = vec![
        "Print upright as built, with enough walls that threads and barbs are solid. Print a test piece and check it for leaks before use.",
        "Not for gas, drinking water or a line under constant pressure.",
    ];
    if has(Standard::G) || has(Standard::GardenHose) {
        notes.push("G and garden hose threads do not seal by themselves: put a flat washer on the seat.");
    }
    if has(Standard::Npt) {
        notes.push("Wrap male NPT threads in PTFE tape. The clearance does not apply to NPT, which is cut at its nominal size.");
    }
    if r.lower.is_female() {
        notes.push("The lower washer seat faces down: print it with support inside the lower thread.");
    }
    notes
}

pub fn reply(r: &Request, body: &str) -> Value {
    let (a, b) = if r.swapped { (&r.upper, &r.lower) } else { (&r.lower, &r.upper) };
    json!({
        "body": body,
        "end_a": a.label(),
        "end_b": b.label(),
        "bottom_end": if r.swapped { "B" } else { "A" },
        "bore": r.bore,
        "hex": r.hex,
        "height": r.height(),
        "support_free": !r.lower.is_female(),
        "print_orientation": "Print upright as built.",
        "notes": notes(r),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn threaded(a: &str, ga: &str, b: &str, gb: &str) -> Value {
        json!({
            "connection_a": "thread", "thread_a": a, "gender_a": ga,
            "connection_b": "thread", "thread_b": b, "gender_b": gb,
        })
    }

    #[test]
    fn default_is_a_tap_to_hose_adapter() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.lower.label(), "13 mm hose barb");
        assert_eq!(r.upper.label(), "G 3/4 female");
        assert!(r.swapped);
        assert_eq!(r.bore, 9.0);
        let v = reply(&r, BODY);
        assert_eq!((v["end_a"].as_str(), v["bottom_end"].as_str()), (Some("G 3/4 female"), Some("B")));
        assert_eq!(v["support_free"], true);
    }

    #[test]
    fn every_pair_of_threads_plans() {
        for a in THREADS {
            for b in THREADS {
                for (ga, gb) in [("male", "male"), ("male", "female"), ("female", "male"), ("female", "female")] {
                    let what = format!("{} {ga} / {} {gb}", a.key, b.key);
                    let r = request(&threaded(a.key, ga, b.key, gb)).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    assert_eq!(r.lower.is_female(), ga == "female" && gb == "female", "{what}");
                    let s = steps(&r, 0.0);
                    assert_eq!(s.iter().filter(|x| x.command == THREAD).count(), 2, "{what}");
                    assert_eq!(s.iter().filter(|x| x.creates).count(), 1, "{what}");
                    // the hex keeps its wall round every female thread
                    for e in [&r.lower, &r.upper] {
                        if let End::Female { thread, .. } = e {
                            assert!(r.hex - thread.relief(r.clearance) >= 2.0 * r.wall, "{what}");
                        }
                        assert!(e.bore(r.wall, r.clearance) >= r.bore, "{what}");
                    }
                }
            }
        }
    }

    #[test]
    fn thread_table_matches_the_standards() {
        for t in THREADS {
            let minor = match t.standard {
                Standard::G => t.major - 2.0 * 0.640327 * t.pitch(),
                Standard::GardenHose => t.major - 2.0 * 0.541266 * t.pitch(),
                Standard::Npt => continue,
            };
            assert!((t.hole - minor).abs() < 0.002, "{}: {} {minor}", t.key, t.hole);
        }
    }

    #[test]
    fn npt_gets_no_clearance() {
        let r = request(&threaded("npt-1/2", "male", "g-1/2", "female")).unwrap();
        let s = steps(&r, 0.0);
        let cuts: Vec<bool> =
            s.iter().filter(|x| x.command == THREAD).map(|x| x.params.get("clearance").is_some()).collect();
        assert_eq!(cuts, [false, true]);
    }

    #[test]
    fn the_sketch_takes_no_fixed_name() {
        // Feature names are unique in a design: a fixed one refuses the second adapter.
        let r = request(&json!({})).unwrap();
        assert!(steps(&r, 0.0).iter().all(|s| s.params.get("name").is_none()));
    }

    #[test]
    fn the_seat_stays_above_the_chamfer() {
        let r = request(&threaded("g-1", "female", "g-1/8", "male")).unwrap();
        assert!(r.chamfer() > 10.0);
        assert_eq!(r.hex_height(), round(r.chamfer() + 14.0));
    }

    #[test]
    fn refusals_name_the_field() {
        let refused = |v: Value| match request(&v) {
            Err(PlanError::Field { field, .. }) => field,
            Ok(r) => panic!("{r:?}"),
        };
        assert_eq!(refused(json!({"connection_a": "barb"})), "connection_b");
        assert_eq!(refused(json!({"thread_a": "g-2"})), "thread_a");
        assert_eq!(refused(json!({"thread_length_a": 6.0})), "thread_length_a");
        assert_eq!(refused(json!({"thread_length_a": 2.0})), "thread_length_a");
        assert_eq!(refused(json!({"bore": 12.0})), "bore");
        assert_eq!(refused(json!({"hex_size": 20.0})), "hex_size");
        assert_eq!(refused(json!({"hose_b": 5.0})), "wall");
        assert_eq!(refused(json!({"barbs": 2.5})), "barbs");
        assert_eq!(refused(json!([])), "params");
    }
}
