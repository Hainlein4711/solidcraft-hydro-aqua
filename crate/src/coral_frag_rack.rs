use crate::common::{self, Block, PlanError, Step, block_step, cylinder_step};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub columns: u32,
    pub rows: u32,
    pub plug_standard: String,
    pub plug_diameter: f64,
    pub plug_pitch: f64,
    pub mount_type: String,
    pub magnet_diameter: f64,
    pub magnet_thickness: f64,
    pub glass_thickness: f64,
    pub preview: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let plug_standard = common::choice(
        params,
        "plug_standard",
        "standard-3-8",
        &["standard-3-8", "large-1-2", "custom"],
    )?;
    let plug_diameter = match plug_standard.as_str() {
        "large-1-2" => 13.5,
        "standard-3-8" => 10.5,
        _ => common::number(params, "plug_diameter", 10.5, (8.0, 18.0))?,
    };
    Ok(Request {
        columns: common::integer(params, "columns", 4, (2, 6))?,
        rows: common::integer(params, "rows", 2, (1, 4))?,
        plug_standard,
        plug_diameter,
        plug_pitch: common::number(params, "plug_pitch", 28.0, (20.0, 45.0))?,
        mount_type: common::choice(params, "mount_type", "magnetic", &["magnetic", "rim-hung"])?,
        magnet_diameter: common::number(params, "magnet_diameter", 25.4, (15.0, 36.0))?,
        magnet_thickness: common::number(params, "magnet_thickness", 4.5, (2.0, 8.0))?,
        glass_thickness: common::number(params, "glass_thickness", 10.0, (4.0, 20.0))?,
        preview: common::boolean(params, "preview", false)?,
    })
}

pub fn steps(r: &Request, ox: f64) -> Vec<Step> {
    let tray_w = f64::from(r.columns) * r.plug_pitch + 12.0;
    let tray_d = f64::from(r.rows) * r.plug_pitch + 12.0;
    let tray_t = 5.0;
    let back_t = if r.mount_type == "magnetic" {
        r.magnet_thickness + 3.5
    } else {
        5.0
    };
    let cx = ox + tray_w * 0.5;

    let tray = Block::new([ox, 0.0, 0.0], [ox + tray_w, tray_d, tray_t]);
    let mut s = vec![block_step(0, true, "Coral Frag Rack", &tray, "union")];

    if r.mount_type == "magnetic" {
        let bar_h = (r.magnet_diameter + 12.0).max(28.0);
        let back_bar = Block::new(
            [ox, -back_t, 0.0],
            [ox + tray_w, 1.5, bar_h],
        );
        s.push(block_step(0, false, "", &back_bar, "union"));

        // Two magnet pockets on the back face (-Y), leaving front wall sealed
        let mx_off = (tray_w * 0.28).max(r.magnet_diameter * 0.65);
        for mx in [cx - mx_off, cx + mx_off] {
            s.push(cylinder_step(
                0,
                false,
                "",
                [mx, -back_t - common::OVERRUN, bar_h * 0.52],
                r.magnet_diameter + 0.5,
                r.magnet_thickness + common::OVERRUN,
                Some([0.0, 1.0, 0.0]),
                "cut",
            ));
        }
    } else {
        let glass_gap = r.glass_thickness + 0.6;
        let arm_h = 38.0;
        let arm_w = (tray_w * 0.45).max(32.0);
        let riser = Block::centred(cx, -2.5, arm_w, 5.0, 0.0, arm_h);
        let bridge = Block::centred(
            cx,
            -glass_gap * 0.5 - 2.5,
            arm_w,
            glass_gap + 10.0,
            arm_h - 5.0,
            arm_h,
        );
        let outer_leg = Block::centred(
            cx,
            -glass_gap - 7.5,
            arm_w,
            5.0,
            arm_h - 24.0,
            arm_h,
        );
        s.push(block_step(0, false, "", &riser, "union"));
        s.push(block_step(0, false, "", &bridge, "union"));
        s.push(block_step(0, false, "", &outer_leg, "union"));
    }

    // Frag plug holes (simplified in preview to stay crisp & fast)
    let (cols, rows) = if r.preview {
        (r.columns.min(2), r.rows.min(2))
    } else {
        (r.columns, r.rows)
    };
    let x0 = cx - f64::from(cols - 1) * r.plug_pitch * 0.5;
    let y0 = tray_d * 0.5 - f64::from(rows - 1) * r.plug_pitch * 0.5;
    for c in 0..cols {
        for row in 0..rows {
            s.push(cylinder_step(
                0,
                false,
                "",
                [
                    x0 + f64::from(c) * r.plug_pitch,
                    y0 + f64::from(row) * r.plug_pitch,
                    -common::OVERRUN,
                ],
                r.plug_diameter,
                tray_t + 2.0 * common::OVERRUN,
                None,
                "cut",
            ));
        }
    }

    s
}

pub fn reply(r: &Request, name: &str) -> Value {
    json!({
        "body": name,
        "columns": r.columns,
        "rows": r.rows,
        "plug_standard": r.plug_standard,
        "mount_type": r.mount_type,
    })
}
