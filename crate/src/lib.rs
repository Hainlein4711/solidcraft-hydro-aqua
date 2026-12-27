#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[allow(dead_code)]
mod common;
mod coral_frag_rack;
mod hose_rim_clip;
mod host;
mod hydro_net_cup;
mod nft_pipe_collar;
mod rim_probe_holder;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{
        coral_frag_rack, hose_rim_clip, hydro_net_cup, nft_pipe_collar, rim_probe_holder,
    };

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        common::object(&params).map_err(from_plan)?;
        let preview = params
            .get("preview")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let result = match entry {
            "rim-probe-holder" => run_rim_probe(&params),
            "coral-frag-rack" => run_frag_rack(&params),
            "hydro-net-cup" => run_net_cup(&params),
            "nft-pipe-collar" => run_pipe_collar(&params),
            "hose-rim-clip" => run_hose_clip(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() && !preview {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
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

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_rim_probe(params: &Value) -> Result<String, PluginError> {
        let r = rim_probe_holder::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&rim_probe_holder::steps(&r, x), vec!["Rim Probe Holder".into()])?;
        Ok(rim_probe_holder::reply(&r, first(&names)).to_string())
    }

    fn run_frag_rack(params: &Value) -> Result<String, PluginError> {
        let r = coral_frag_rack::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&coral_frag_rack::steps(&r, x), vec!["Coral Frag Rack".into()])?;
        Ok(coral_frag_rack::reply(&r, first(&names)).to_string())
    }

    fn run_net_cup(params: &Value) -> Result<String, PluginError> {
        let r = hydro_net_cup::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&hydro_net_cup::steps(&r, x), vec!["Hydro Net Cup".into()])?;
        Ok(hydro_net_cup::reply(&r, first(&names)).to_string())
    }

    fn run_pipe_collar(params: &Value) -> Result<String, PluginError> {
        let r = nft_pipe_collar::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&nft_pipe_collar::steps(&r, x), vec!["NFT Pipe Collar".into()])?;
        Ok(nft_pipe_collar::reply(&r, first(&names)).to_string())
    }

    fn run_hose_clip(params: &Value) -> Result<String, PluginError> {
        let r = hose_rim_clip::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&hose_rim_clip::steps(&r, x), vec!["Hose Rim Clip".into()])?;
        Ok(hose_rim_clip::reply(&r, first(&names)).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| v.get("created_bodies")?.get(0)?.as_str().map(str::to_owned))
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(raw: &str) -> Result<Value, PluginError> {
        serde_json::from_str(raw).map_err(|e| invalid("reply", e.to_string()))
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn all_entries_plan_with_defaults() {
        let p = json!({});
        assert!(!rim_probe_holder::steps(&rim_probe_holder::request(&p).unwrap(), 0.0).is_empty());
        assert!(!coral_frag_rack::steps(&coral_frag_rack::request(&p).unwrap(), 0.0).is_empty());
        assert!(!hydro_net_cup::steps(&hydro_net_cup::request(&p).unwrap(), 0.0).is_empty());
        assert!(!nft_pipe_collar::steps(&nft_pipe_collar::request(&p).unwrap(), 0.0).is_empty());
        assert!(!hose_rim_clip::steps(&hose_rim_clip::request(&p).unwrap(), 0.0).is_empty());
    }

    #[test]
    fn net_cup_rejects_inverted_taper() {
        let p = json!({"preset": "custom", "top_diameter": 40.0, "bottom_diameter": 45.0});
        assert!(hydro_net_cup::request(&p).is_err());
    }

    #[test]
    fn turning_over_keeps_size_and_order_along_x() {
        use common::{Block, block_step, cylinder_step};
        let mut steps = vec![
            block_step(0, true, "A", &Block::new([1.0, 2.0, 3.0], [11.0, 6.0, 8.0]), "new"),
            cylinder_step(0, false, "", [4.0, 5.0, 1.0], 6.0, 7.0, None, "cut"),
        ];
        common::turn_over(&mut steps, 10.0, 20.0);
        assert_eq!(steps[0].params["corner"], json!([1.0, 4.0, 12.0]));
        assert_eq!(steps[0].params["width"], json!(4.0));
        assert_eq!(steps[1].params["base"], json!([4.0, 5.0, 19.0]));
        assert_eq!(steps[1].params["axis"], json!([0.0, 0.0, -1.0]));
    }

    #[test]
    fn rim_parts_lie_on_their_closed_top() {
        let p = json!({});
        let holder = rim_probe_holder::steps(&rim_probe_holder::request(&p).unwrap(), 0.0);
        let clip = hose_rim_clip::steps(&hose_rim_clip::request(&p).unwrap(), 0.0);
        // The glass slot is open at the top: it starts above the closed wall and leaves the part.
        for (steps, slot, wall) in [(&holder, 2, 4.5), (&clip, 1, 3.5)] {
            assert_eq!(steps[0].params["corner"][2], json!(0.0));
            assert_eq!(steps[slot].params["corner"][2], json!(wall));
        }
    }
}
