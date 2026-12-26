use crate::common::{self, Block, PlanError, Step, block_step, cylinder_step};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub glass_thickness: f64,
    pub hose_standard: String,
    pub hose_diameter: f64,
    pub hose_count: u32,
    pub clip_width: f64,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let hose_standard = common::choice(
        params,
        "hose_standard",
        "hose-12-16",
        &["airline-6mm", "hose-12-16", "hose-16-22", "custom"],
    )?;
    let hose_diameter = match hose_standard.as_str() {
        "airline-6mm" => 6.2,
        "hose-16-22" => 22.0,
        "hose-12-16" => 16.0,
        _ => common::number(params, "hose_diameter", 16.0, (5.5, 30.0))?,
    };
    Ok(Request {
        glass_thickness: common::number(params, "glass_thickness", 8.0, (4.0, 19.0))?,
        hose_standard,
        hose_diameter,
        hose_count: common::integer(params, "hose_count", 2, (1, 3))?,
        clip_width: common::number(params, "clip_width", 18.0, (10.0, 35.0))?,
        wall_thickness: common::number(params, "wall_thickness", 3.5, (2.4, 6.0))?,
    })
}

pub fn steps(r: &Request, ox: f64) -> Vec<Step> {
    let glass_gap = r.glass_thickness + 0.4;
    let w = r.wall_thickness;
    let hose_out_d = r.hose_diameter + 2.0 * w;
    let pitch = hose_out_d + 4.0;
    let bar_len = (f64::from(r.hose_count) * pitch + 6.0).max(r.clip_width + 12.0);
    let clip_h = 26.0;
    let top_z = clip_h + w;

    // Inverted U glass clip along X
    let u_block = Block::new(
        [ox, -w, 0.0],
        [ox + bar_len, glass_gap + w, top_z],
    );
    let mut s = vec![block_step(0, true, "Hose Rim Clip", &u_block, "union")];

    let glass_cut = Block::new(
        [ox - common::OVERRUN, 0.0, -common::OVERRUN],
        [ox + bar_len + common::OVERRUN, glass_gap, clip_h],
    );
    s.push(block_step(0, false, "", &glass_cut, "cut"));

    // Hose C-clips on +Y side
    let cx0 = ox + (bar_len - f64::from(r.hose_count - 1) * pitch) * 0.5;
    let ring_y = glass_gap + w + hose_out_d * 0.5 - 1.5;
    let ring_z0 = top_z - r.clip_width;
    for i in 0..r.hose_count {
        let hx = cx0 + f64::from(i) * pitch;
        s.push(cylinder_step(
            0,
            false,
            "",
            [hx, ring_y, ring_z0],
            hose_out_d,
            r.clip_width,
            None,
            "union",
        ));
        s.push(cylinder_step(
            0,
            false,
            "",
            [hx, ring_y, ring_z0 - common::OVERRUN],
            r.hose_diameter,
            r.clip_width + 2.0 * common::OVERRUN,
            None,
            "cut",
        ));
        let snap = Block::new(
            [hx - r.hose_diameter * 0.34, ring_y, ring_z0 - common::OVERRUN],
            [hx + r.hose_diameter * 0.34, ring_y + hose_out_d, top_z + common::OVERRUN],
        );
        s.push(block_step(0, false, "", &snap, "cut"));
    }

    // Planned as it hangs on the glass; built the other way up, so that the closed top lies on the
    // bed and prints without supports.
    common::turn_over(&mut s, glass_gap, top_z);
    s
}

pub fn reply(r: &Request, name: &str) -> Value {
    json!({
        "body": name,
        "glass_thickness_mm": r.glass_thickness,
        "hose_standard": r.hose_standard,
        "hose_count": r.hose_count,
    })
}
