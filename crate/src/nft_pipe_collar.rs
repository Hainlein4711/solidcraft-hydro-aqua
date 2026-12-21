use crate::common::{self, Block, PlanError, Step, block_step, cylinder_step};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub pipe_standard: String,
    pub pipe_diameter: f64,
    pub cup_diameter: f64,
    pub pod_angle: f64,
    pub collar_width: f64,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let pipe_standard =
        common::choice(params, "pipe_standard", "dn110", &["dn50", "dn75", "dn110", "custom"])?;
    let pipe_diameter = match pipe_standard.as_str() {
        "dn50" => 50.0,
        "dn75" => 75.0,
        "dn110" => 110.0,
        _ => common::number(params, "pipe_diameter", 110.0, (40.0, 160.0))?,
    };
    Ok(Request {
        pipe_standard,
        pipe_diameter,
        cup_diameter: common::number(params, "cup_diameter", 50.0, (28.0, 85.0))?,
        pod_angle: common::number(params, "pod_angle", 45.0, (30.0, 65.0))?,
        collar_width: common::number(params, "collar_width", 72.0, (45.0, 120.0))?,
        wall_thickness: common::number(params, "wall_thickness", 3.5, (2.4, 7.0))?,
    })
}

pub fn steps(r: &Request, ox: f64) -> Vec<Step> {
    let pipe_r = r.pipe_diameter * 0.5;
    let out_pipe_d = r.pipe_diameter + 2.0 * r.wall_thickness;
    let out_pipe_r = out_pipe_d * 0.5;
    let cx = ox + out_pipe_r;
    let pod_out_d = r.cup_diameter + 2.0 * r.wall_thickness;
    let rad = r.pod_angle.to_radians();
    let ax = [rad.sin(), 0.0, rad.cos()];

    // Pipe saddle arc centered at z = 0, trimmed below z = 0
    let mut s = vec![cylinder_step(
        0,
        true,
        "NFT Pipe Collar",
        [cx, -r.collar_width * 0.5, 0.0],
        out_pipe_d,
        r.collar_width,
        Some([0.0, 1.0, 0.0]),
        "union",
    )];

    // Trim bottom half so only upper curved saddle remains
    let bottom_trim = Block::new(
        [cx - out_pipe_r - 2.0, -r.collar_width * 0.5 - 2.0, -out_pipe_r - 2.0],
        [cx + out_pipe_r + 2.0, r.collar_width * 0.5 + 2.0, 0.0],
    );
    s.push(block_step(0, false, "", &bottom_trim, "cut"));

    // Angled planting pod sleeve projecting from inside pipe radius outward
    let pod_start = [
        cx + ax[0] * (pipe_r - 8.0),
        0.0,
        ax[2] * (pipe_r - 8.0),
    ];
    let pod_len = 46.0;
    s.push(cylinder_step(
        0,
        false,
        "",
        pod_start,
        pod_out_d,
        pod_len,
        Some(ax),
        "union",
    ));

    // Inner pipe bore cut
    s.push(cylinder_step(
        0,
        false,
        "",
        [cx, -r.collar_width * 0.5 - common::OVERRUN, 0.0],
        r.pipe_diameter,
        r.collar_width + 2.0 * common::OVERRUN,
        Some([0.0, 1.0, 0.0]),
        "cut",
    ));

    // Net-cup through-bore along tilted pod axis
    let bore_start = [
        cx + ax[0] * (pipe_r - 12.0),
        0.0,
        ax[2] * (pipe_r - 12.0),
    ];
    s.push(cylinder_step(
        0,
        false,
        "",
        bore_start,
        r.cup_diameter,
        pod_len + 10.0,
        Some(ax),
        "cut",
    ));

    s
}

pub fn reply(r: &Request, name: &str) -> Value {
    json!({
        "body": name,
        "pipe_standard": r.pipe_standard,
        "pipe_diameter_mm": r.pipe_diameter,
        "pod_angle_deg": r.pod_angle,
    })
}
