use crate::common::{self, Block, PlanError, Step, block_step, cone_step, cylinder_step, extruded_profile, polygon};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub preset: String,
    pub top_diameter: f64,
    pub bottom_diameter: f64,
    pub height: f64,
    pub rim_width: f64,
    pub wall_thickness: f64,
    pub slit_count: u32,
    pub preview: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let preset = common::choice(params, "preset", "2-inch", &["2-inch", "3-inch", "custom"])?;
    let (top_diameter, bottom_diameter, height) = match preset.as_str() {
        "3-inch" => (72.0, 52.0, 68.0),
        "2-inch" => (48.0, 34.0, 50.0),
        _ => (
            common::number(params, "top_diameter", 48.0, (30.0, 120.0))?,
            common::number(params, "bottom_diameter", 34.0, (18.0, 100.0))?,
            common::number(params, "height", 50.0, (25.0, 110.0))?,
        ),
    };
    if bottom_diameter >= top_diameter {
        return Err(common::field(
            "bottom_diameter",
            "must be smaller than top body OD for tapered net cup",
        ));
    }
    Ok(Request {
        preset,
        top_diameter,
        bottom_diameter,
        height,
        rim_width: common::number(params, "rim_width", 4.5, (2.0, 10.0))?,
        wall_thickness: common::number(params, "wall_thickness", 2.4, (1.6, 4.5))?,
        slit_count: common::integer(params, "slit_count", 8, (4, 12))?,
        preview: common::boolean(params, "preview", false)?,
    })
}

fn rotated_rect(cx: f64, cy: f64, len: f64, width: f64, angle_rad: f64) -> [[f64; 2]; 4] {
    let hl = len * 0.5;
    let hw = width * 0.5;
    let (s, c) = angle_rad.sin_cos();
    let rot = |lx: f64, ly: f64| [cx + lx * c - ly * s, cy + lx * s + ly * c];
    [rot(-hl, -hw), rot(hl, -hw), rot(hl, hw), rot(-hl, hw)]
}

pub fn steps(r: &Request, ox: f64) -> Vec<Step> {
    let rim_d = r.top_diameter + 2.0 * r.rim_width;
    let cx = ox + rim_d * 0.5;
    let rim_h = 3.0;

    let mut s = vec![
        cone_step(
            0,
            true,
            "Hydro Net Cup",
            [cx, 0.0, 0.0],
            r.bottom_diameter * 0.5,
            r.top_diameter * 0.5,
            r.height,
            None,
            "union",
        ),
        cylinder_step(
            0,
            false,
            "",
            [cx, 0.0, r.height - rim_h],
            rim_d,
            rim_h,
            None,
            "union",
        ),
        cone_step(
            0,
            false,
            "",
            [cx, 0.0, r.wall_thickness],
            (r.bottom_diameter - 2.0 * r.wall_thickness).max(8.0) * 0.5,
            (r.top_diameter - 2.0 * r.wall_thickness).max(12.0) * 0.5,
            r.height - r.wall_thickness + common::OVERRUN,
            None,
            "cut",
        ),
    ];

    // Diametral vertical root slits
    let pairs = if r.preview { 2_u32 } else { (r.slit_count / 2).max(2) };
    let slit_z0 = r.wall_thickness + 4.0;
    let slit_h = (r.height - rim_h - slit_z0 - 4.0).max(10.0);
    let slit_len = r.top_diameter + 4.0;
    let slit_w = (r.bottom_diameter * 0.14).clamp(3.2, 6.0);

    for i in 0..pairs {
        let ang = (f64::from(i) / f64::from(pairs)) * std::f64::consts::PI;
        let pts = rotated_rect(cx, 0.0, slit_len, slit_w, ang);
        s.extend(extruded_profile(
            i as usize,
            "XY",
            slit_z0,
            polygon(&pts),
            slit_h,
            0,
            false,
            "",
            "cut",
        ));
    }

    // Bottom cross drainage slots
    let drain_len = (r.bottom_diameter * 0.58).max(10.0);
    let slot_x = Block::centred(cx, 0.0, drain_len, 4.0, -common::OVERRUN, r.wall_thickness + 1.0);
    let slot_y = Block::centred(cx, 0.0, 4.0, drain_len, -common::OVERRUN, r.wall_thickness + 1.0);
    s.push(block_step(0, false, "", &slot_x, "cut"));
    s.push(block_step(0, false, "", &slot_y, "cut"));

    s
}

pub fn reply(r: &Request, name: &str) -> Value {
    json!({
        "body": name,
        "preset": r.preset,
        "top_diameter_mm": r.top_diameter,
        "bottom_diameter_mm": r.bottom_diameter,
    })
}
