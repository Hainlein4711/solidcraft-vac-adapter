//! The flow section a dialog shows: the bore each tool cuts, from the same numbers its steps use.
//!
//! These are areas, not a pressure drop: that would need the air flow and a loss model.

use std::f64::consts::PI;

use serde_json::{Map, Value, json};

use crate::{blast_gate, coupler, defaults, elbow, flange, pipe_adapter, rect_to_round, y_splitter};

fn circle(diameter: f64) -> f64 {
    PI / 4.0 * diameter * diameter
}

/// "44.8 mm (1576 mm²)"
fn bore(diameter: f64) -> String {
    format!("{} mm ({:.0} mm²)", (diameter * 100.0).round() / 100.0, circle(diameter))
}

fn narrowest(a: f64, b: f64, ends: [&str; 2]) -> String {
    if (a - b).abs() < 1e-6 {
        format!("Narrowest bore: {}", bore(a))
    } else {
        format!("Narrowest bore: {}, at {}", bore(a.min(b)), ends[usize::from(b < a)])
    }
}

/// The field of `entry` that carries the text, and the text. None while the values make no part.
fn section(entry: &str, values: &Value) -> Option<(&'static str, String)> {
    Some(match entry {
        "coupler" => {
            let r = coupler::request(values).ok()?;
            let (a, b) = if r.swapped { (&r.upper, &r.lower) } else { (&r.lower, &r.upper) };
            let [a, b] = [a, b].map(|end| end.id_tip.min(end.id_base));
            ("wall", narrowest(a, b, ["end A", "end B"]))
        }
        "elbow" => {
            let [a, b] = elbow::request(values).ok()?.bores();
            ("wall", narrowest(a, b, ["the lower port", "the upper port"]))
        }
        "flange" => {
            let r = flange::request(values).ok()?;
            ("wall", format!("Narrowest bore: {}", bore(r.id_base.min(r.id_tip))))
        }
        "blast-gate" => {
            let r = blast_gate::request(values).ok()?;
            ("wall", format!("Bore with the paddle pulled out: {}", bore(r.bore)))
        }
        "y-splitter" => {
            let [main, branch] = y_splitter::request(values).ok()?.bores();
            let share = 200.0 * circle(branch) / circle(main);
            let text = format!(
                "Main bore: {}. Each branch: {}, both together {share:.0} % of the main bore",
                bore(main),
                bore(branch)
            );
            ("wall", text)
        }
        "rect-to-round" => {
            let r = rect_to_round::request(values).ok()?;
            let text = format!("Port bore: {:.0} mm². Hose bore: {}", r.inner.area(), bore(r.hose_id));
            ("wall", text)
        }
        "pipe-adapter" => {
            let r = pipe_adapter::request(values).ok()?;
            ("bore", format!("Bore through the part: {}", bore(r.bore)))
        }
        _ => return None,
    })
}

/// Adds the flow section to the dialog's `patches`. `values` are the fields as the host sends them:
/// a field the user left alone has its own default there, even where the saved one is shown.
pub fn add(entry: &str, values: &Value, saved: &Value, patches: &mut Map<String, Value>) {
    let Some((field, text)) = section(entry, &defaults::with_saved(entry, values, saved)) else {
        return;
    };
    let typed = section(entry, values).is_some_and(|(_, own)| own == text);
    let end = if typed { "." } else { ", with your saved defaults." };
    let patch = patches.entry(field).or_insert_with(|| json!({}));
    let before = patch["hint"].as_str().map(|h| format!("{h} ")).unwrap_or_default();
    patch["hint"] = json!(format!("{before}{text}{end}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hint(entry: &str, values: Value, saved: Value) -> Option<(String, String)> {
        let mut patches = Map::new();
        add(entry, &values, &saved, &mut patches);
        let (key, patch) = patches.into_iter().next()?;
        Some((key, patch["hint"].as_str()?.to_string()))
    }

    fn text(entry: &str, values: Value) -> String {
        hint(entry, values, Value::Null).unwrap().1
    }

    #[test]
    fn the_default_tools_show_their_bore() {
        // 35 mm outside less half the 0.5 mm taper and two 2.4 mm walls.
        assert_eq!(text("coupler", json!({})), "Narrowest bore: 29.95 mm (705 mm²), at end A.");
        assert_eq!(text("elbow", json!({})), "Narrowest bore: 29.95 mm (705 mm²).");
        assert_eq!(text("flange", json!({})), "Narrowest bore: 30 mm (707 mm²).");
        assert_eq!(text("blast-gate", json!({})), "Bore with the paddle pulled out: 44.8 mm (1576 mm²).");
        assert_eq!(
            text("y-splitter", json!({})),
            "Main bore: 45.2 mm (1605 mm²). Each branch: 30.2 mm (716 mm²), both together 89 % of the main bore."
        );
        // 100 x 30 mm less the four 3 mm corners.
        assert_eq!(
            text("rect-to-round", json!({})),
            "Port bore: 2992 mm². Hose bore: 45.2 mm (1605 mm²)."
        );
        assert_eq!(hint("pipe-adapter", json!({}), Value::Null).unwrap().0, "bore");
        assert_eq!(text("pipe-adapter", json!({})), "Bore through the part: 9 mm (64 mm²).");
    }

    #[test]
    fn the_narrow_end_is_named_as_the_dialog_names_it() {
        // The larger end goes down, whichever letter it has.
        for (a, b, end) in [("vac-35", "shopvac-50", "end A"), ("shopvac-50", "vac-35", "end B")] {
            let shown = text("coupler", json!({"preset_a": a, "preset_b": b}));
            assert!(shown.ends_with(&format!("at {end}.")), "{shown}");
        }
        let shown = text("elbow", json!({"preset_a": "shopvac-50"}));
        assert!(shown.ends_with("at the upper port."), "{shown}");
    }

    #[test]
    fn saved_defaults_count_where_the_field_was_left_alone() {
        let saved = json!({"wall": 3.0});
        let shown = hint("flange", json!({"wall": 2.4}), saved.clone()).unwrap().1;
        assert_eq!(shown, "Narrowest bore: 28.8 mm (651 mm²), with your saved defaults.");
        let shown = hint("flange", json!({"wall": 4.0}), saved).unwrap().1;
        assert_eq!(shown, "Narrowest bore: 26.8 mm (564 mm²).");
        // A saved hose size that a preset keeps out of use changes nothing.
        let shown = hint("flange", json!({"preset": "vac-35", "diameter": 35}), json!({"custom_hose_mm": 80}));
        assert_eq!(shown.unwrap().1, "Narrowest bore: 30 mm (707 mm²).");
    }

    #[test]
    fn it_follows_the_hint_of_the_saved_default() {
        let saved = json!({"wall": 3.0});
        let mut patches = defaults::patches("flange", &saved).as_object().unwrap().clone();
        add("flange", &json!({}), &saved, &mut patches);
        assert_eq!(patches["wall"]["default"], 3.0);
        assert_eq!(
            patches["wall"]["hint"],
            "Your saved default: 3 mm. Narrowest bore: 28.8 mm (651 mm²), with your saved defaults."
        );
    }

    #[test]
    fn values_that_make_no_part_and_a_closed_cap_show_nothing() {
        assert!(hint("coupler", json!({"preset_a": "custom", "diameter_a": 10, "wall": 5}), Value::Null).is_none());
        assert!(hint("dust-cap", json!({}), Value::Null).is_none());
        assert!(hint("save-defaults", json!({}), Value::Null).is_none());
    }
}
