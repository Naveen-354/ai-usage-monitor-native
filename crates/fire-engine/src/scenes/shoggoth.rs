//! Smiley Shoggoth: a dark-green many-eyed blob holding an eerily cheerful yellow smiley
//! mask on a stick. Live it writhes behind the still mask; a surge drops the mask to reveal
//! a screaming, eye-covered maw with pixel static. Idle: slumped heap. Off: asleep, ZZZ.
use crate::canvas::{pal::*, Canvas, Col};
use crate::engine::FlameState;
use crate::scene::{hash01, rand, Ctx, Particle, Particles, Scene};
use crate::Rng;
const GROUND: f32 = 57.0;
/// Eye positions relative to the blob centre: (dx, dy, radius) — mismatched on purpose.
const EYES: [(f32, f32, f32); 6] = [
    (-14.0, -6.0, 3.2), (14.0, -6.0, 3.2), (-16.0, 4.0, 2.4), (16.0, 4.0, 2.4),
    (-8.0, -11.0, 2.0), (8.0, -11.0, 2.0),
];
const SPECK_COLS: [Col; 5] = [WHITE, LTGREEN, CYAN, YELLOW, MAGENTA];
pub struct Shoggoth { specks: Particles<24>, seed: u32 }
impl Shoggoth { pub fn new() -> Self { Self { specks: Particles::new(), seed: 7 } } }
impl Default for Shoggoth { fn default() -> Self { Self::new() } }
/// How far the mask has slid down its stick: drops fast, hangs there screaming, pops back up.
fn drop_of(a: f32, len: f32, mag: f32) -> f32 {
    if a >= len || a >= 10.0 || len <= 0.0 { return 0.0; }
    let e = if a < 0.15 { a / 0.15 } else if a > len * 0.75 { ((len - a) / (len * 0.25)).clamp(0.0, 1.0) } else { 1.0 };
    e * e * (3.0 - 2.0 * e) * (5.0 + 7.0 * mag)
}
fn speck(life: f32, x: f32, y: f32, vx: f32, vy: f32, col: Col) -> Particle {
    Particle { x, y, vx, vy, life, max: life, col, size: 1.2 }
}
impl Scene for Shoggoth {
    fn reset(&mut self, rng: &mut dyn Rng) {
        self.specks.clear();
        self.seed = (rng.gen_f64() * 1e6) as u32;
    }
    fn update(&mut self, dt: f32, cx: &Ctx, rng: &mut dyn Rng) {
        self.specks.step(dt, 90.0, 0.85);
        if cx.state == FlameState::Off || cx.boost < 0.03 { return; }
        let cap = [8usize, 16, 24][cx.detail.min(2) as usize];
        for _ in 0..3 {
            if self.specks.len() >= cap { break; }
            let mut life = rand(rng, 0.25, 0.55);
            if cx.state != FlameState::Live {
                life = life.min((cx.surge_len - cx.surge_age).max(0.05));
            }
            let col = SPECK_COLS[(rand(rng, 0.0, 5.0) as usize) % SPECK_COLS.len()];
            self.specks.spawn(speck(life, 40.0 + rand(rng, -9.0, 9.0), 40.0 + rand(rng, -7.0, 7.0),
                rand(rng, -14.0, 14.0), rand(rng, -30.0, 10.0), col));
        }
    }
    fn surge(&mut self, mag: f32, rng: &mut dyn Rng) {
        for i in 0..(4 + (10.0 * mag) as usize) {
            self.specks.spawn(speck(rand(rng, 0.3, 0.5), 40.0 + rand(rng, -8.0, 8.0), 40.0 + rand(rng, -5.0, 5.0),
                rand(rng, -18.0, 18.0), rand(rng, -40.0, 5.0), SPECK_COLS[i % SPECK_COLS.len()]));
        }
    }
    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let live = cx.state == FlameState::Live;
        let off = cx.state == FlameState::Off;
        let d = cx.detail;
        let a = cx.surge_age;
        let surge = !off && cx.boost > 0.02 && a < cx.surge_len && a < 10.0;
        let drop = if surge { drop_of(a, cx.surge_len, cx.surge_mag) } else { 0.0 };
        // Whole-blob shake while the mask is down, jittered per frame from the clock.
        let (mut bx, mut by) = (40.0f32, 44.0f32);
        if surge && drop > 0.5 {
            let k = (a * 24.0) as u32;
            let amp = 2.2 * cx.boost * (0.4 + cx.surge_mag);
            bx += (hash01(self.seed.wrapping_add(k * 2)) - 0.5) * 2.0 * amp;
            by += (hash01(self.seed.wrapping_add(k * 2 + 1)) - 0.5) * 2.0 * amp;
        }
        // Slumped quiet heap (Idle/Off): lower and wider than the live blob.
        let squat = !live;
        if squat { by += 4.0; }
        let (rx, ry) = if squat { (19.0, 9.5) } else { (17.0, 13.0) };
        let t = if live { cx.t * cx.motion } else { 0.0 };
        c.ellipse(bx, GROUND + 0.6, rx + 3.0, 2.0, SHADOW);
        // Tentacles behind the mask, writhing out of phase when live, drooped when not.
        let bases = [(-13.0, -8.0), (13.0, -8.0), (-16.0, 2.0), (16.0, 2.0), (-10.0, 9.0), (10.0, 9.0)];
        for (i, (dx, dy)) in bases.iter().enumerate() {
            let phase = i as f32 * 1.1;
            let s = if *dx < 0.0 { -1.0 } else { 1.0 };
            let (mut tx, mut ty) = (bx + dx + s * 5.5, by + dy);
            if live {
                tx += (t * 2.2 + phase).sin() * 3.0 * cx.motion;
                ty += (t * 1.7 + phase).cos() * 2.0 * cx.motion - 1.0;
            } else {
                ty = ty.max(GROUND - 3.0 - i as f32 * 0.7);
            }
            let mid = ((bx + dx + tx) * 0.5, (by + dy + ty) * 0.5 - 1.5);
            c.line(bx + dx, by + dy, mid.0, mid.1, 3.4, GREEN);
            c.line(mid.0, mid.1, tx, ty, 2.8, GREEN);
            c.ellipse(tx, ty, 2.6, 2.2, DKGREEN);
        }
        c.ellipse(bx, by, rx, ry, DKGREEN);
        c.ellipse(bx, by - 1.5, rx - 1.5, ry - 1.5, GREEN);
        if d >= 1 { c.ellipse(bx - 6.0, by - 7.0, 6.0, 2.6, LTGREEN); }
        if off {
            // Eyes shut, mask hanging slack on a peg, ZZZ.
            for (i, (dx, dy, r)) in EYES.iter().enumerate() {
                let (ex, ey) = (bx + dx, by + dy);
                c.line(ex - r, ey, ex + r, ey, 1.2, OUTLINE);
                if i == 0 { c.line(ex - r, ey - 1.2, ex + r, ey - 1.2, 1.0, OUTLINE); }
            }
            c.line(bx + 8.0, by - 2.0, bx + 13.0, by + 2.0, 2.2, TAN);
            mask(c, bx + 13.0, by + 4.5, 7.5, true);
            c.text(bx + 11.0, by - 14.0, "Z", LTBLUE, 1.0);
            c.text(bx + 15.0, by - 20.0, "Z", LTBLUE, 1.3);
            return;
        }
        // The maw the mask hides: open scream, teeth, eyes in the mouth.
        let face_y = if live { by - 4.0 } else { by - 3.0 };
        if surge && drop > 1.5 {
            let k = (drop / (5.0 + 7.0 * cx.surge_mag)).clamp(0.0, 1.0);
            if d >= 2 { c.ellipse(bx, face_y, 11.0 * k + 3.0, 9.0 * k + 3.0, GLOW); }
            c.ellipse(bx, face_y - 1.0, 10.0 * k + 2.0, 7.0 * k + 1.5, BLACK);
            c.ellipse(bx, face_y + 0.5, 7.0 * k + 1.0, 4.5 * k + 1.0, DKRED);
            for i in 0..6 {
                let ang = i as f32 * 1.047;
                let (ex, ey) = (bx + ang.cos() * 6.0 * k, face_y - 2.0 + ang.sin() * 3.5);
                c.ellipse(ex, ey, 1.8, 1.8, WHITE);
                c.dot(ex - 0.5, ey - 0.5, BLACK);
            }
            for i in 0..5 {
                let x = bx - 7.0 + i as f32 * 3.5;
                c.tri((x, face_y - 6.0 * k), (x + 3.0, face_y - 6.0 * k), (x + 1.5, face_y - 3.0 * k), WHITE);
                c.tri((x, face_y + 4.0 * k), (x + 3.0, face_y + 4.0 * k), (x + 1.5, face_y + 1.0 * k), WHITE);
            }
            let n = 2 + d as usize * 2 + (cx.surge_mag * 3.0) as usize;
            for i in 0..n {
                let kk = self.seed.wrapping_add((a * 30.0) as u32 * 7 + i as u32 * 13);
                let y = face_y - 8.0 + hash01(kk) * 16.0;
                let w = 8.0 + hash01(kk + 1) * 18.0;
                c.rect(bx - w * 0.5, y, w, 1.0, [CYAN, MAGENTA, WHITE, LTGREEN][i % 4]);
            }
        }
        // Stick, then the mask: eerily still while live, resting face-forward in Idle.
        let my = face_y + drop;
        c.line(bx, my + 8.0, bx, GROUND, 2.4, BROWN);
        mask(c, bx, my, 9.0, d >= 1);
        // Extra eyes blinking at the edges, visible around the mask.
        for (i, (dx, dy, r)) in EYES.iter().enumerate() {
            let (ex, ey) = (bx + dx, by + dy);
            if (ex - bx).abs() < 11.0 && (ey - my).abs() < 10.0 { continue; }
            let blink = live && ((t * 0.6 + i as f32 * 0.37).fract() < 0.08);
            if blink {
                c.line(ex - r, ey, ex + r, ey, 1.2, OUTLINE);
            } else {
                let lx = if live { (t * 0.9 + i as f32).sin() } else { 0.0 };
                let ly = if live { (t * 0.7 + i as f32 * 1.3).cos() * 0.6 } else { 0.5 };
                c.ellipse(ex, ey, *r, *r, WHITE);
                c.ellipse(ex + lx * r * 0.4, ey + ly * r * 0.4, r * 0.5, r * 0.6, BLACK);
                if d >= 1 { c.dot(ex + lx * r * 0.4 - 0.4, ey + ly * r * 0.4 - 0.6, WHITE); }
            }
        }
        self.specks.draw(c);
    }
}
/// The little yellow smiley mask: round, cheerful, slightly too clean.
fn mask(c: &mut Canvas, x: f32, y: f32, r: f32, hi: bool) {
    c.ellipse(x, y, r, r, DKYELLOW);
    c.ellipse(x, y, r - 1.0, r - 1.0, YELLOW);
    if hi { c.ellipse(x - r * 0.35, y - r * 0.4, r * 0.3, r * 0.18, GOLD); }
    c.rect(x - r * 0.42 - 0.8, y - r * 0.28, 1.6, 2.6, BLACK);
    c.rect(x + r * 0.42 - 0.8, y - r * 0.28, 1.6, 2.6, BLACK);
    for s in [(-0.45, 0.15), (-0.25, 0.38), (0.0, 0.45), (0.25, 0.38), (0.45, 0.15)].windows(2) {
        c.line(x + s[0].0 * r, y + s[0].1 * r, x + s[1].0 * r, y + s[1].1 * r, 1.4, BLACK);
    }
    c.dot(x - r * 0.62, y + r * 0.12, HOTPINK);
    c.dot(x + r * 0.62, y + r * 0.12, HOTPINK);
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cx(state: FlameState, t: f32) -> Ctx {
        Ctx { state, t, motion: 1.0, detail: 1, boost: 0.0, surge_age: 1.0e6, surge_len: 1.0, surge_mag: 0.0, ..Ctx::default() }
    }
    #[test]
    fn idle_and_off_do_not_move_with_the_clock() {
        let s = Shoggoth::new();
        for state in [FlameState::Idle, FlameState::Off] {
            let (mut a, mut b) = (Canvas::new(2), Canvas::new(2));
            s.draw(&mut a, &cx(state, 0.0));
            s.draw(&mut b, &cx(state, 5.0));
            assert_eq!(a.pixels(), b.pixels(), "{state:?}");
        }
    }
    #[test]
    fn the_mask_drops_and_comes_back_and_a_bigger_surge_drops_further() {
        assert_eq!(drop_of(1.0, 1.0, 1.0), 0.0);
        assert_eq!(drop_of(1e6, 1.0, 1.0), 0.0);
        let (small, big) = (drop_of(0.5, 2.0, 0.2), drop_of(0.5, 2.0, 1.0));
        assert!(big > small && small > 3.0, "{small} {big}");
        assert!(drop_of(0.05, 2.0, 1.0) < big, "drops fast but not instantly");
    }
    #[test]
    fn live_frame_differs_by_t() {
        let s = Shoggoth::new();
        let (mut a, mut b) = (Canvas::new(1), Canvas::new(1));
        s.draw(&mut a, &cx(FlameState::Live, 1.0));
        s.draw(&mut b, &cx(FlameState::Live, 1.7));
        assert_ne!(a.pixels(), b.pixels());
    }
}
