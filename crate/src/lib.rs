#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod blast_gate;
mod common;
mod coupler;
mod dust_cap;
mod elbow;
mod flange;
mod flow;
mod defaults;
mod host;
mod pipe_adapter;
mod presets;
mod rect_to_round;
mod y_splitter;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

    use craft::plugin::{forms, storage, user_storage};
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::dialog_provider;
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::blast_gate;
    use crate::common::{self, PlanError, Step};
    use crate::coupler;
    use crate::dust_cap;
    use crate::elbow;
    use crate::flange;
    use crate::flow;
    use crate::defaults;
    use crate::host::commands;
    use crate::pipe_adapter;
    use crate::rect_to_round;
    use crate::y_splitter;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    impl dialog_provider::Guest for Plugin {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            let saved = match user_storage::get(defaults::KEY)? {
                Some(text) => parse(&text)?,
                None => Value::Null,
            };
            let mut patches = defaults::patches(&entry, &saved);
            if let Some(patches) = patches.as_object_mut() {
                flow::add(&entry, &parse(&values)?, &saved, patches);
            }
            Ok(patches.to_string())
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        let result = match entry {
            "coupler" => run_coupler(&params),
            "flange" => run_flange(&params),
            "blast-gate" => run_blast_gate(&params),
            "dust-cap" => run_dust_cap(&params),
            "elbow" => run_elbow(&params),
            "y-splitter" => run_y_splitter(&params),
            "rect-to-round" => run_rect_to_round(&params),
            "pipe-adapter" => run_pipe_adapter(&params),
            "edit-last" => run_edit_last(),
            "save-defaults" => run_save_defaults(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if let Ok(ref reply_str) = result
            && !matches!(entry, "save-defaults" | "edit-last")
        {
            let _ = commands::run("view.fit", "{}");
            let saved = json!({ "entry": entry, "params": params });
            let _ = storage::put_blob("last_run.json", saved.to_string().as_bytes(), false, false);
            if let Ok(mut v) = serde_json::from_str::<Value>(reply_str)
                && let Some(obj) = v.as_object_mut()
            {
                obj.entry("print_orientation").or_insert_with(|| {
                    json!("Print upright on the flat flange/collar face; 45-degree transitions are support-free.")
                });
                obj.entry("next_step").or_insert_with(|| {
                    json!("Export as 3MF/STL with Project Bundle Exporter or run FDM Toolkit preflight.")
                });
                return Ok(v.to_string());
            }
        }
        result
    }

    fn run_save_defaults(params: &Value) -> Result<String, PluginError> {
        let saved = defaults::to_store(params).map_err(from_plan)?;
        user_storage::set(defaults::KEY, &saved.to_string())?;
        Ok(json!({"saved": true, "defaults": saved}).to_string())
    }

    fn run_edit_last() -> Result<String, PluginError> {
        let Ok(bytes) = storage::get_blob(None, "last_run.json", 0, 1_048_576) else {
            return Err(invalid(
                "edit-last",
                "no previous part found in this design yet: create a part first",
            ));
        };
        if bytes.is_empty() {
            return Err(invalid(
                "edit-last",
                "no previous part found in this design yet: create a part first",
            ));
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| invalid("edit-last", format!("invalid stored UTF-8: {e}")))?;
        let saved: Value = serde_json::from_str(&text)
            .map_err(|e| invalid("edit-last", format!("invalid stored JSON: {e}")))?;
        let entry = saved
            .get("entry")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("edit-last", "stored run has no entry name"))?;
        let params = saved.get("params").cloned().unwrap_or_else(|| json!({}));
        match forms::open(entry, &params.to_string()) {
            Ok(()) => Ok(json!({"opened": true, "entry": entry, "params": params}).to_string()),
            Err(_) => Ok(json!({
                "opened": false,
                "entry": entry,
                "params": params,
                "note": "Run Edit Last Part interactively in SolidCraft to reopen the pre-filled dialog."
            })
            .to_string()),
        }
    }

    fn run_steps(steps: &[Step], fallbacks: &[&str]) -> Result<Vec<String>, PluginError> {
        let mut names: Vec<String> = fallbacks.iter().map(|s| (*s).to_string()).collect();
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                if step.command == pipe_adapter::THREAD {
                    // solid.thread takes no `targets`: the face names its body.
                    call["faces"][0]["body"] = json!(target);
                } else {
                    call["targets"] = json!([target]);
                }
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn run_coupler(params: &Value) -> Result<String, PluginError> {
        let r = coupler::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&coupler::steps(&r, origin), &[coupler::BODY])?;
        Ok(coupler::reply(&r, &names[0]).to_string())
    }

    fn run_flange(params: &Value) -> Result<String, PluginError> {
        let r = flange::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&flange::steps(&r, origin), &[flange::BODY])?;
        Ok(flange::reply(&r, &names[0]).to_string())
    }

    fn run_blast_gate(params: &Value) -> Result<String, PluginError> {
        let r = blast_gate::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(
            &blast_gate::steps(&r, origin),
            &[blast_gate::HOUSING, blast_gate::PADDLE],
        )?;
        Ok(blast_gate::reply(&r, &names[0], &names[1]).to_string())
    }

    fn run_dust_cap(params: &Value) -> Result<String, PluginError> {
        let r = dust_cap::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&dust_cap::steps(&r, origin), &[dust_cap::BODY])?;
        Ok(dust_cap::reply(&r, &names[0]).to_string())
    }

    fn run_elbow(params: &Value) -> Result<String, PluginError> {
        let r = elbow::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&elbow::steps(&r, origin), &[elbow::BODY])?;
        Ok(elbow::reply(&r, &names[0]).to_string())
    }

    fn run_y_splitter(params: &Value) -> Result<String, PluginError> {
        let r = y_splitter::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&y_splitter::steps(&r, origin), &[y_splitter::BODY])?;
        Ok(y_splitter::reply(&r, &names[0]).to_string())
    }

    fn run_rect_to_round(params: &Value) -> Result<String, PluginError> {
        let r = rect_to_round::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&rect_to_round::steps(&r, origin), &[rect_to_round::BODY])?;
        Ok(rect_to_round::reply(&r, &names[0]).to_string())
    }

    fn run_pipe_adapter(params: &Value) -> Result<String, PluginError> {
        let r = pipe_adapter::request(params).map_err(from_plan)?;
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        let origin = common::origin_x(&measure);
        let names = run_steps(&pipe_adapter::steps(&r, origin), &[pipe_adapter::BODY])?;
        Ok(pipe_adapter::reply(&r, &names[0]).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
