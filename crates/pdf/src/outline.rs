// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Adapted from GridCraft at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40.
// Full permission notice: third_party/gridcraft/LICENSE-MIT.
use crate::{limits::MAX_OUTLINE_BYTES, n};
use skrifa::outline::OutlinePen;
#[derive(Default)]
pub(crate) struct Pen {
    pub(crate) path: String,
    point: [f32; 2],
    pub(crate) bounds: [f32; 4],
    pub(crate) shear: f32,
    pub(crate) full: bool,
}

impl Pen {
    fn point(&mut self, x: f32, y: f32) -> [f32; 2] {
        let x = x + self.shear * y;
        let [left, bottom, right, top] = &mut self.bounds;
        *left = left.min(x);
        *bottom = bottom.min(y);
        *right = right.max(x);
        *top = top.max(y);
        [x, y]
    }
    fn op(&mut self, value: &str) {
        if self.path.len().saturating_add(value.len()) > MAX_OUTLINE_BYTES {
            self.full = true;
        }
        if !self.full {
            self.path.push_str(value);
        }
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        let [px, py] = self.point(x, y);
        self.op(&format!("{} {} m\n", n(px), n(py)));
        self.point = [x, y];
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let [px, py] = self.point(x, y);
        self.op(&format!("{} {} l\n", n(px), n(py)));
        self.point = [x, y];
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let [px, py] = self.point;
        self.curve_to(
            px + (cx - px) * 2.0 / 3.0,
            py + (cy - py) * 2.0 / 3.0,
            x + (cx - x) * 2.0 / 3.0,
            y + (cy - y) * 2.0 / 3.0,
            x,
            y,
        );
    }
    fn curve_to(&mut self, cx: f32, cy: f32, dx: f32, dy: f32, x: f32, y: f32) {
        let [cx, cy] = self.point(cx, cy);
        let [dx, dy] = self.point(dx, dy);
        let [px, py] = self.point(x, y);
        self.op(&format!(
            "{} {} {} {} {} {} c\n",
            n(cx),
            n(cy),
            n(dx),
            n(dy),
            n(px),
            n(py)
        ));
        self.point = [x, y];
    }
    fn close(&mut self) {
        self.op("h\n");
    }
}
