//! Vibe clip: bent-wire paperclip in sunglasses waving a wand beside a terminal. Live it bobs and scrolls vibes; Idle it lounges in a deck chair; Off it lies flat; a surge flips it: YOLO PUSH!

use crate::canvas::{pal::*, Canvas, Col};
use crate::engine::FlameState;
use crate::scene::{hash01, rand, Ctx, Particle, Particles, Scene};
use crate::Rng;
use std::f32::consts::PI;

const WORDS: [&str; 8] = ["VIBES", "SHIP!", "MAGIC", "YOLO!", "PUSH!", "CODE!", "WIRE!", "CLIP!"];
const AIR: f32 = 0.5;

fn surging(cx: &Ctx) -> bool { cx.state != FlameState::Off && cx.boost > 0.0 && cx.surge_age < cx.surge_len && cx.surge_age < 10.0 }
/// Clip centre, vertical squash and lean for the current state.
fn pose(cx: &Ctx) -> (f32, f32, f32, f32) {
    let live = cx.state == FlameState::Live;
    if surging(cx) && cx.surge_age < AIR {
        let u = cx.surge_age / AIR;
        let sy = 0.75 + 0.25 * (u * PI).cos().abs();
        let hop = (3.0 + 5.0 * cx.surge_mag) * (u * PI).sin();
        let flip = (u * 2.0 * PI).sin() * 5.0;
        let (bx, by) = if live { (30.0, 42.0) } else { (29.0, 45.0) };
        (bx, by - hop, sy, flip + if live { 0.0 } else { 8.0 })
    } else if live {
        let m = cx.motion;
        let bob = (cx.t * 4.5 * m).sin() * 1.8 * m;
        let sway = (cx.t * 4.5 * m + 1.0).sin() * 0.8 * m;
        let lean = (cx.t * 2.2 * m).sin() * 1.0 * m;
        (30.0 + sway, 42.0 + bob, 1.0, lean)
    } else {
        (29.0, 45.0, 0.85, 8.0)
    }
}
fn tip(cx: &Ctx, ox: f32, oy: f32) -> (f32, f32) { let a = cx.t * 5.0 * cx.motion; (ox + 9.5 + a.cos() * 3.2, oy + 3.0 + a.sin() * 3.2) }
fn bubble_box(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, fill: Col, edge: Col) {
    for (g, k) in [(1.0, edge), (0.0, fill)] {
        c.rect(x - g + 1.0, y - g, w + 2.0 * g - 2.0, h + 2.0 * g, k);
        c.rect(x - g, y - g + 1.0, w + 2.0 * g, h + 2.0 * g - 2.0, k);
    }
}
fn chair(c: &mut Canvas, detail: u8) {
    c.line(24.0, 57.0, 18.0, 36.0, 1.4, DKBROWN);
    c.line(46.0, 57.0, 44.0, 50.0, 1.4, DKBROWN);
    c.line(18.0, 36.0, 44.0, 50.0, 3.6, ORANGE);
    c.line(34.0, 52.0, 46.0, 54.0, 1.2, BROWN);
    if detail >= 1 {
        c.line(19.5, 38.0, 43.0, 51.0, 0.8, YELLOW);
        c.line(26.0, 57.0, 46.0, 55.0, 0.8, DKORANGE);
    }
}
fn drink(c: &mut Canvas, hx: f32, hy: f32, detail: u8) {
    c.rect(hx, hy, 5.0, 6.0, LTBLUE);
    c.rect(hx, hy, 5.0, 1.2, WHITE);
    c.line(hx + 3.5, hy, hx + 5.5, hy - 5.0, 1.0, GREEN);
    c.line(hx, hy + 1.0, hx + 5.0, hy + 1.0, 0.7, BLUE);
    if detail >= 1 {
        c.dot(hx + 1.0, hy + 3.0, WHITE);
        c.dot(hx + 2.5, hy + 4.0, WHITE);
    }
}
fn terminal(c: &mut Canvas, cx: &Ctx) {
    c.rect(47.0, 33.0, 24.0, 24.0, DKGREY);
    c.rect(48.0, 34.0, 22.0, 22.0, BLACK);
    c.rect(48.0, 34.0, 22.0, 3.0, DKGREY);
    if cx.detail >= 1 {
        c.dot(50.0, 35.0, YELLOW);
        c.dot(52.5, 35.0, GREEN);
        c.dot(55.0, 35.0, RED);
    }
    let base = (cx.t * 1.6 * cx.motion).floor() as u32;
    for r in 0..3u32 {
        let line_no = base + r;
        let idx = (hash01(line_no.wrapping_mul(7).wrapping_add(3)) * 8.0) as usize % 8;
        let word = WORDS[idx];
        let y = 39.0 + r as f32 * 6.0;
        if r < 2 {
            c.text(50.0, y, word, LTGREEN, 1.0);
        } else {
            // the 3x5 font has no '>', so draw the prompt arrow by hand
            c.line(50.5, y, 52.5, y + 2.0, 1.0, GREEN);
            c.line(52.5, y + 2.0, 50.5, y + 4.0, 1.0, GREEN);
            if (cx.t * 2.0 * cx.motion).fract() < 0.6 {
                c.rect(55.0, y, 2.0, 4.0, GREEN);
            }
        }
    }
}
fn clip(c: &mut Canvas, cx: &Ctx, ox: f32, oy: f32, sy: f32, lean: f32) {
    let live = cx.state == FlameState::Live;
    let hw = 7.5f32;
    let hh = 13.0 * sy;
    let (top, bot) = (oy - hh, oy + hh);
    c.ellipse(ox, 57.0, 13.0, 1.8, SHADOW);
    // solid silver capsule body so the face reads on dark and light desktops (slanted when it leans)
    let (lt, rt, lb, rb) = (ox - hw + lean, ox + hw + lean, ox - hw, ox + hw);
    c.tri((lt, top + 1.5), (rt, top + 1.5), (lb, bot - 1.5), GREY);
    c.tri((rt, top + 1.5), (rb, bot - 1.5), (lb, bot - 1.5), GREY);
    c.ellipse(ox + lean, top + 1.5, hw, 2.0, GREY);
    c.ellipse(ox, bot - 1.5, hw, 2.0, GREY);
    // bent-wire groove: the inner loop, inset like a real clip
    let hw2 = 3.4f32;
    c.line(ox - hw2 + lean * 0.6, top + 3.0, ox - hw2, bot - 4.0, 1.4, LTGREY);
    c.line(ox + hw2 + lean * 0.6, top + 3.0, ox + hw2, bot - 4.0, 1.4, LTGREY);
    c.line(ox - hw2, bot - 4.0, ox + hw2, bot - 4.0, 1.4, LTGREY);
    c.line(ox - hw2 + lean * 0.6, top + 3.0, ox + hw2 + lean * 0.6, top + 3.0, 1.4, LTGREY);
    if cx.detail >= 1 {
        c.line(ox - hw + 1.0 + lean, top + 4.0, ox - hw + 1.0, bot - 4.0, 0.7, WHITE);
        c.line(ox + hw - 1.0 + lean, top + 4.0, ox + hw - 1.0, bot - 4.0, 0.7, DKGREY);
    }
    // googly eyes
    let ey = oy - 3.5;
    let blink = live && cx.t % 3.7 < 0.12 && cx.boost <= 0.0;
    let look = if live { ((cx.t * 2.3 * cx.motion).sin() * 0.8, (cx.t * 3.1 * cx.motion).cos() * 0.6) } else { (0.5, 0.3) };
    for s in [-1.0f32, 1.0] {
        let ex = ox + s * 3.4 + lean * 0.6;
        c.ellipse(ex, ey, 2.9, 3.2, WHITE);
        if blink {
            c.rect(ex - 2.5, ey - 0.5, 5.0, 1.0, BLACK);
        } else {
            c.ellipse(ex + look.0, ey + 0.6 + look.1, 1.3, 1.6, BLACK);
            if cx.detail >= 1 {
                c.dot(ex + look.0 - 0.2, ey + 0.2 + look.1, WHITE);
            }
        }
    }
    // dark sunglasses over the tops of the googly eyes
    c.rect(ox - 7.5 + lean * 0.6, ey - 3.4, 15.0, 3.2, BLACK);
    c.line(ox - 7.5 + lean * 0.6, ey - 2.0, ox - hw - 0.5 + lean, ey - 1.0, 1.0, DKGREY);
    c.line(ox + 7.5 + lean * 0.6, ey - 2.0, ox + hw + 0.5 + lean, ey - 1.0, 1.0, DKGREY);
    if cx.detail >= 1 {
        c.line(ox - 6.0 + lean * 0.6, ey - 2.9, ox - 3.5 + lean * 0.6, ey - 2.2, 0.7, WHITE);
    }
    // smile
    c.line(ox - 2.0 + lean * 0.4, ey + 6.5, ox + lean * 0.4, ey + 7.5, 0.8, BLACK);
    c.line(ox + lean * 0.4, ey + 7.5, ox + 2.0 + lean * 0.4, ey + 6.5, 0.8, BLACK);
    if live {
        let hx = ox + 9.5;
        let hy = oy + 3.0;
        c.line(ox + hw, oy + 2.0, hx, hy, 1.2, GREY);
        c.ellipse(hx, hy, 1.6, 1.4, GREY);
        let (tx, ty) = tip(cx, ox, oy);
        if cx.detail >= 2 {
            c.ellipse(tx, ty, 2.5, 2.5, GLOW);
        }
        c.line(hx, hy, tx, ty, 1.0, BROWN);
        c.rect(tx - 1.1, ty - 1.1, 2.2, 2.2, YELLOW);
        c.line(tx - 2.5, ty, tx + 2.5, ty, 0.7, WHITE);
        c.line(tx, ty - 2.5, tx, ty + 2.5, 0.7, WHITE);
        if cx.detail >= 1 {
            c.dot(tx + 1.0, ty - 1.0, WHITE);
        }
    }
}
fn flat(c: &mut Canvas) {
    c.ellipse(40.0, 55.0, 17.0, 2.0, SHADOW);
    c.line(24.0, 47.0, 56.0, 47.0, 2.2, LTGREY);
    c.line(24.0, 55.0, 56.0, 55.0, 2.2, LTGREY);
    c.ellipse(24.0, 51.0, 2.2, 4.0, LTGREY);
    c.ellipse(56.0, 51.0, 2.2, 4.0, LTGREY);
    c.line(29.0, 49.5, 51.0, 49.5, 1.6, GREY);
    c.line(29.0, 52.5, 51.0, 52.5, 1.6, GREY);
    c.line(29.0, 49.5, 29.0, 52.5, 1.6, GREY);
    for (x, y, sc) in [(50.0, 42.0, 1.0), (55.0, 36.0, 1.3), (60.0, 29.0, 1.6)] {
        c.text(x + 1.0, y + 1.0, "Z", DKGREY, sc);
        c.text(x, y, "Z", LTBLUE, sc);
    }
}
fn bubble(c: &mut Canvas, cx: &Ctx, ox: f32, oy: f32) {
    let pop = (cx.surge_age / 0.07).min(1.0);
    let k = (cx.surge_age * 30.0) as u32;
    let (bx, by) = (44.0 + (hash01(k) - 0.5) * 1.2 * cx.surge_mag, 23.0 + (hash01(k + 9) - 0.5) * 1.0 * cx.surge_mag);
    let (w, h) = (20.0 * pop + 2.0, 11.0 * pop + 1.0);
    if cx.detail >= 1 {
        for i in 0..8 {
            let a = i as f32 * 0.785 + cx.surge_age * 0.7;
            let r0 = w * 0.5 + 2.0;
            c.line(bx + a.cos() * r0, by + a.sin() * (h * 0.5 + 1.0), bx + a.cos() * (r0 + 2.0 + 2.0 * cx.boost), by + a.sin() * (h * 0.5 + 3.0 + 2.0 * cx.boost), 1.0, ORANGE);
        }
    }
    c.tri((bx - 2.0, by + h * 0.5), (bx + 3.0, by + h * 0.5), (ox, oy - 8.0), DKGREY);
    c.tri((bx - 1.0, by + h * 0.5 - 1.0), (bx + 2.0, by + h * 0.5 - 1.0), (ox, oy - 8.5), WHITE);
    bubble_box(c, bx - w * 0.5, by - h * 0.5, w, h, WHITE, DKGREY);
    if pop > 0.4 {
        c.text(bx - Canvas::text_width("YOLO", 1.0) * 0.5, by - 3.5, "YOLO", BLACK, 1.0);
        c.text(bx - Canvas::text_width("PUSH!", 1.0) * 0.5, by + 2.5, "PUSH!", RED, 1.0);
    }
}
pub struct Paperclip { sparks: Particles<28>, pending: u8, acc: f32, cac: f32 }
impl Paperclip { pub fn new() -> Self { Self { sparks: Particles::new(), pending: 0, acc: 0.0, cac: 0.0 } } }
impl Default for Paperclip { fn default() -> Self { Self::new() } }
impl Scene for Paperclip {
    fn reset(&mut self, _rng: &mut dyn Rng) { self.sparks.clear(); self.pending = 0; self.acc = 0.0; self.cac = 0.0; }
    fn surge(&mut self, mag: f32, _rng: &mut dyn Rng) { self.pending = (self.pending as f32 + 4.0 + 20.0 * mag).min(28.0) as u8; }
    fn update(&mut self, dt: f32, cx: &Ctx, rng: &mut dyn Rng) {
        self.sparks.step(dt, 35.0, 0.90);
        if cx.state == FlameState::Off { return; }
        let cap = [10, 20, 28][cx.detail.min(2) as usize] as usize;
        let (ox, oy, _, _) = pose(cx);
        if self.pending > 0 {
            self.cac += dt * 30.0;
            while self.pending > 0 && self.cac >= 1.0 {
                self.cac -= 1.0;
                self.pending -= 1;
                if self.sparks.len() >= cap { continue; }
                let mut life = rand(rng, 0.9, 1.4);
                if cx.state != FlameState::Live { life = life.min((cx.surge_len - cx.surge_age).max(0.1)); }
                let cols = [YELLOW, ORANGE, GREEN, CYAN, HOTPINK, PURPLE];
                let col = cols[(rand(rng, 0.0, 6.0) as usize) % 6];
                let vx = rand(rng, -18.0, 18.0) * (0.7 + 0.6 * cx.surge_mag);
                let vy = rand(rng, -55.0, -30.0) * (0.8 + 0.4 * cx.surge_mag);
                self.sparks.spawn(Particle { x: ox + rand(rng, -6.0, 6.0), y: oy - 8.0, vx, vy, life, max: life, col, size: rand(rng, 1.0, 1.6) });
            }
        } else { self.cac = 0.0; }
        if cx.state == FlameState::Live {
            self.acc += dt * 18.0 * cx.motion;
            while self.acc >= 1.0 {
                self.acc -= 1.0;
                if self.sparks.len() < 28 {
                    let (tx, ty) = tip(cx, ox, oy);
                    let life = rand(rng, 0.35, 0.6);
                    let col = if hash01((tx * 10.0) as u32) > 0.5 { YELLOW } else { WHITE };
                    self.sparks.spawn(Particle { x: tx, y: ty, vx: rand(rng, -4.0, 4.0), vy: rand(rng, -4.0, 2.0), life, max: life, col, size: 1.0 });
                }
            }
        } else { self.acc = 0.0; }
    }
    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let live = cx.state == FlameState::Live;
        if cx.state == FlameState::Off { flat(c); return; }
        let (ox, oy, sy, lean) = pose(cx);
        if !live { chair(c, cx.detail); }
        if live { terminal(c, cx); }
        clip(c, cx, ox, oy, sy, lean);
        if !live { drink(c, ox + 9.0, oy + 1.0, cx.detail); }
        self.sparks.draw(c);
        if surging(cx) { bubble(c, cx, ox, oy); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_is_still_for_any_clock() {
        let (mut a, mut b) = (Canvas::new(2), Canvas::new(2));
        let s = Paperclip::new();
        let mk = |t: f32| Ctx { state: FlameState::Idle, t, motion: 1.0, detail: 1, boost: 0.0, surge_age: 1.0e6, surge_len: 1.0, surge_mag: 0.0, ..Ctx::default() };
        s.draw(&mut a, &mk(0.0));
        s.draw(&mut b, &mk(9.0));
        assert_eq!(a.pixels(), b.pixels());
    }
}
