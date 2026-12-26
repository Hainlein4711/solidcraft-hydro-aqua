use crate::common::{self, Block, PlanError, Step, block_step, cylinder_step};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub glass_thickness: f64,
    pub rim_depth: f64,
    pub holder_mode: String,
    pub slot_count: u32,
    pub thumbscrew_size: String,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        glass_thickness: common::number(params, "glass_thickness", 10.0, (4.0, 22.0))?,
        rim_depth: common::number(params, "rim_depth", 28.0, (16.0, 50.0))?,
        holder_mode: common::choice(
            params,
            "holder_mode",
            "combo",
            &["dosing-tubes", "probes", "combo"],
        )?,
        slot_count: common::integer(params, "slot_count", 4, (2, 6))?,
        thumbscrew_size: common::choice(params, "thumbscrew_size", "m6", &["m5", "m6"])?,
        wall_thickness: common::number(params, "wall_thickness", 4.5, (3.0, 8.0))?,
    })
}

pub fn steps(r: &Request, ox: f64) -> Vec<Step> {
    let pitch = match r.holder_mode.as_str() {
        "dosing-tubes" => 16.0,
        _ => 22.0,
    };
    let width = (f64::from(r.slot_count) * pitch + 14.0).max(48.0);
    let glass_gap = r.glass_thickness + 0.6;
    let w = r.wall_thickness;
    let shelf_depth = if r.holder_mode == "dosing-tubes" { 20.0 } else { 26.0 };

    let outer_y0 = -w;
    let inner_y0 = glass_gap;
    let inner_y1 = inner_y0 + w;
    let shelf_y1 = inner_y1 + shelf_depth;
    let top_z = r.rim_depth + w;

    // Saddle U-body + inner cantilever shelf
    let saddle = Block::new(
        [ox, outer_y0, 0.0],
        [ox + width, inner_y1, top_z],
    );
    let shelf = Block::new(
        [ox, inner_y1 - 1.0, r.rim_depth - w * 1.4],
        [ox + width, shelf_y1, top_z],
    );
    let mut s = vec![
        block_step(0, true, "Rim Probe Holder", &saddle, "union"),
        block_step(0, false, "", &shelf, "union"),
    ];

    // Glass slot cutout
    let glass_cut = Block::new(
        [ox - common::OVERRUN, 0.0, -common::OVERRUN],
        [ox + width + common::OVERRUN, glass_gap, r.rim_depth],
    );
    s.push(block_step(0, false, "", &glass_cut, "cut"));

    // Outer nylon thumbscrew bore
    let screw_d = if r.thumbscrew_size == "m5" { 4.8 } else { 5.8 };
    let screw_z = (r.rim_depth * 0.5).max(8.0);
    s.push(cylinder_step(
        0,
        false,
        "",
        [ox + width * 0.5, outer_y0 - common::OVERRUN, screw_z],
        screw_d,
        w + 2.0 * common::OVERRUN,
        Some([0.0, 1.0, 0.0]),
        "cut",
    ));

    // Port bores + front snap slits
    let cx0 = ox + (width - f64::from(r.slot_count - 1) * pitch) * 0.5;
    let port_y = inner_y1 + shelf_depth * 0.52;
    let shelf_z0 = r.rim_depth - w * 1.4 - common::OVERRUN;
    let shelf_h = top_z - shelf_z0 + common::OVERRUN;

    for i in 0..r.slot_count {
        let px = cx0 + f64::from(i) * pitch;
        let is_probe = match r.holder_mode.as_str() {
            "probes" => true,
            "dosing-tubes" => false,
            _ => i % 2 == 0,
        };
        let (bore_d, slit_w) = if is_probe { (12.5, 4.0) } else { (6.5, 3.2) };
        s.push(cylinder_step(
            0,
            false,
            "",
            [px, port_y, shelf_z0],
            bore_d,
            shelf_h,
            None,
            "cut",
        ));
        if !is_probe {
            let slit = Block::new(
                [px - slit_w * 0.5, port_y, shelf_z0],
                [px + slit_w * 0.5, shelf_y1 + common::OVERRUN, top_z + common::OVERRUN],
            );
            s.push(block_step(0, false, "", &slit, "cut"));
        }
    }

    // Planned as it hangs on the glass; built the other way up, so that the closed top and the
    // shelf lie on the bed and print without supports.
    common::turn_over(&mut s, outer_y0 + shelf_y1, top_z);
    s
}

pub fn reply(r: &Request, name: &str) -> Value {
    json!({
        "body": name,
        "glass_thickness_mm": r.glass_thickness,
        "holder_mode": r.holder_mode,
        "slot_count": r.slot_count,
    })
}
