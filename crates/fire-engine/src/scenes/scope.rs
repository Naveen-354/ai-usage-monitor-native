//! Scope shot: round scope over a skyline; a boxy robot strolls across, the crosshair
//! tracks it, then PEW! it pops into gold coins. Idle: steady on a standing bot. Off:
//! lens cap on, ZZZ. Surge: zoomed bullseye, BOOM! and a big coin shower.
use crate::canvas::{pal, Canvas, Col};
use crate::engine::FlameState;
use crate::scene::{hash01, rand, Ctx, Particle, Particles, Scene};
use crate::Rng;
const CX: f32 = 40.0; const CY: f32 = 41.0; const R: f32 = 18.0; const RIN: f32 = 15.5;
const FEET: f32 = 50.0; const CYCLE: f32 = 1.5; const SHOT_T: f32 = 0.95;
pub struct Scope { parts: Particles<32>, last_cycle: u32, pending: u8, acc: f32, pmag: f32 }
impl Scope { pub fn new() -> Self { Self { parts: Particles::new(), last_cycle: 0, pending: 0, acc: 0.0, pmag: 0.0 } } }
impl Default for Scope { fn default() -> Self { Self::new() } }
fn coin(c: &mut Canvas, x: f32, y: f32, s: f32) { c.ellipse(x, y, s + 0.6, s + 0.6, pal::DKYELLOW); c.ellipse(x, y, s, s, pal::YELLOW); }
fn bubble(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, fill: Col, edge: Col) {
    for (g, k) in [(1.0, edge), (0.0, fill)] {
        c.rect(x - g + 1.0, y - g, w + 2.0 * g - 2.0, h + 2.0 * g, k);
        c.rect(x - g, y - g + 1.0, w + 2.0 * g, h + 2.0 * g - 2.0, k);
    }
}
fn burst_coins(c: &mut Canvas, e: f32, seed: u32, tx: f32, ty: f32, n: u32, spread: f32, up: f32) {
    for i in 0..n {
        let (h0, h1) = (hash01(seed.wrapping_add(i * 13)), hash01(seed.wrapping_add(i * 13 + 1)));
        let (vx, vy) = ((h0 - 0.5) * 2.0 * spread, -(up * (0.5 + h1)));
        let (px, py) = (tx + vx * e, ty + vy * e + 80.0 * e * e);
        if py < 56.0 { coin(c, px, py, 1.1 + h0 * 0.6); }
        if i % 3 == 0 { c.dot(tx + vx * e * 0.6, ty + vy * e * 0.6 + 40.0 * e * e, pal::CYAN); }
    }
}
fn bot(c: &mut Canvas, x: f32, feet: f32, dir: f32, step: f32, idle: bool, hi: bool) {
    let (s1, s2) = if idle { (0.0, 0.0) } else { (step.sin(), step.sin() + 3.14159) };
    let (l1, l2) = (s1.max(0.0) * 1.2, s2.max(0.0) * 1.2);
    for (lx, l) in [(-3.4f32, l1), (1.2, l2)] {
        c.rect(x + lx, feet - 3.0 + l, 2.2, 3.0 - l, pal::DKGREY);
        c.rect(x + lx - 0.6, feet - 1.0 + l, 3.2, 1.0, pal::BLACK);
    }
    c.rect(x - 6.0, feet - 10.0, 12.0, 7.0, pal::ORANGE);
    for ax in [-8.2f32, 6.2] { c.rect(x + ax, feet - 9.0, 2.0, 5.0, pal::ORANGE); }
    c.rect(x - 2.5, feet - 8.2, 5.0, 4.0, pal::CYAN);
    c.dot(x - 0.5, feet - 6.2, if idle { pal::GREEN } else { pal::YELLOW });
    if hi { c.rect(x + 3.5, feet - 10.0, 2.5, 7.0, pal::DKORANGE); }
    c.rect(x - 5.5, feet - 17.0, 11.0, 7.0, pal::WHITE);
    c.rect(x - 4.0, feet - 15.8, 8.0, 5.0, pal::BLACK);
    c.line(x, feet - 17.0, x + dir * 0.5, feet - 20.0, 0.8, pal::DKGREY);
    coin(c, x + dir * 0.5, feet - 20.5, 1.0);
    for s in [-1.0f32, 1.0] {
        let (ex, ey) = (x + s * 2.0, feet - 13.3);
        c.ellipse(ex, ey, 1.6, 2.0, pal::WHITE);
        c.ellipse(ex + dir * 0.5, ey, 0.8, 1.1, pal::CYAN);
    }
    c.rect(x - 1.2, feet - 11.4, 2.4, 0.8, pal::CYAN);
}
fn skyline(c: &mut Canvas, dx: f32, dy: f32, hi: bool) {
    for (bx, by, bw) in [(29.0f32, 45.0f32, 6.0f32), (36.5, 42.5, 7.0), (45.0, 47.0, 6.0)] {
        c.rect(bx + dx, by + dy, bw, 55.0 - by, pal::BLACK);
        if hi { c.rect(bx + dx + bw - 1.2, by + dy, 1.2, 55.0 - by, pal::DKBLUE); }
    }
    for (wx, wy) in [(30.5f32, 47.0f32), (32.5, 49.5), (38.5, 45.0), (40.5, 47.5), (46.5, 49.0), (48.5, 51.0)] {
        c.dot(wx + dx, wy + dy, pal::YELLOW);
    }
    c.rect(30.0 + dx, FEET + dy, 20.0, 5.0, pal::DKBLUE);
    c.rect(30.0 + dx, FEET + dy, 20.0, 1.0, pal::GREY);
}
impl Scene for Scope {
    fn reset(&mut self, _rng: &mut dyn Rng) { self.parts.clear(); self.last_cycle = 0; self.pending = 0; self.acc = 0.0; }
    fn update(&mut self, dt: f32, cx: &Ctx, rng: &mut dyn Rng) {
        self.parts.step(dt, 160.0, 0.9);
        self.acc += dt * 30.0; // surge shower, emitted over time
        while self.pending > 0 && self.acc >= 1.0 {
            self.acc -= 1.0; self.pending -= 1;
            if self.parts.len() < [12, 20, 32][cx.detail.min(2) as usize] {
                let mut life = rand(rng, 0.8, 1.3);
                if cx.state != FlameState::Live { life = life.min((cx.surge_len - cx.surge_age).max(0.1)); }
                self.parts.spawn(Particle { x: CX + rand(rng, -3.0, 3.0), y: CY + 1.0,
                    vx: rand(rng, -1.0, 1.0) * (16.0 + 16.0 * self.pmag), vy: -rand(rng, 30.0, 55.0) * (0.8 + 0.4 * self.pmag),
                    life, max: life, col: if self.pending % 3 == 0 { pal::CYAN } else { pal::YELLOW }, size: rand(rng, 1.2, 1.9) });
            }
        }
        if self.pending == 0 { self.acc = 0.0; }
        if cx.state == FlameState::Live { // spawn the coin pop when a shot cycle rolls over
            let cur = ((cx.t * cx.motion) / CYCLE).floor().max(0.0) as u32;
            if cur > self.last_cycle {
                let tx = CX + (if (cur - 1) % 2 == 0 { 1.0f32 } else { -1.0 }) * 3.0;
                for i in 0..[8, 13, 18][cx.detail.min(2) as usize] {
                    let life = rand(rng, 0.35, 0.6);
                    self.parts.spawn(Particle { x: tx + rand(rng, -2.0, 2.0), y: 42.0 + rand(rng, -2.0, 2.0),
                        vx: rand(rng, -1.0, 1.0) * 28.0, vy: -rand(rng, 18.0, 42.0), life, max: life,
                        col: if i % 4 == 0 { pal::CYAN } else { pal::YELLOW }, size: rand(rng, 1.0, 1.7) });
                }
                self.last_cycle = cur;
            }
        }
    }
    fn surge(&mut self, mag: f32, _rng: &mut dyn Rng) {
        self.pmag = mag; self.pending = (self.pending as f32 + 6.0 + 24.0 * mag).min(34.0) as u8;
    }
    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let off = cx.state == FlameState::Off;
        let live = cx.state == FlameState::Live;
        let (hi, hi2, m) = (cx.detail >= 1, cx.detail >= 2, cx.motion);
        let boost = cx.boost.clamp(0.0, 1.0);
        let surge = !off && cx.surge_age < cx.surge_len && cx.surge_age < 10.0 && boost > 0.01;
        let mag = cx.surge_mag;
        if off {
            c.ellipse(CX, CY, 17.0, 17.0, pal::BLACK); c.ellipse(CX, CY, 15.0, 15.0, pal::DKGREY);
            c.ellipse(CX - 3.0, CY - 5.0, 7.0, 4.5, pal::LTGREY); c.ring(CX, CY, 16.0, 16.0, 1.0, pal::GREY);
            c.text(51.0, 30.0, "Z", pal::LTBLUE, 1.0); c.text(56.0, 25.0, "Z", pal::LTBLUE, 1.3); c.text(61.0, 20.0, "Z", pal::LTBLUE, 1.6);
            return;
        }
        let tm = cx.t * m;
        let cycle = (tm / CYCLE).floor().max(0.0);
        let ph = tm - cycle * CYCLE;
        let shot_age = ph - SHOT_T;
        let dir = if (cycle as u32) % 2 == 0 { 1.0 } else { -1.0 };
        let e01 = (ph / SHOT_T).clamp(0.0, 1.0);
        let bot_x = if live { (CX - dir * 9.0) + dir * 12.0 * (e01 * e01 * (3.0 - 2.0 * e01)) } else { CX };
        let end_x = CX + dir * 3.0;
        let burst = surge && cx.surge_age < 0.65;
        let visible = !(live && shot_age >= 0.0 && !burst) && !burst;
        let feet = FEET + if live && visible { (tm * 16.0).sin() * 0.3 * m } else { 0.0 };
        let recoil = if live && (0.0..0.6).contains(&shot_age) { 1.6 * (-shot_age * 6.0).exp() } else { 0.0 };
        let k = (cx.surge_age * 35.0) as u32;
        let (shk_x, shk_y) = if surge { ((hash01(k) - 0.5) * 3.0 * boost, (hash01(k + 9) - 0.5) * 2.2 * boost) } else { (0.0, 0.0) };
        let (sx, sy) = (CX + shk_x, CY + shk_y - recoil);
        let (dx, dy) = (sx - CX, sy - CY);
        c.ellipse(sx, sy, R, R, pal::BLACK); c.ellipse(sx, sy, RIN, RIN, pal::DKGREEN);
        if hi { for i in 0..7 { let a = hash01(i * 7 + 3) * 6.2832; let r = 4.0 + hash01(i * 7 + 4) * 10.0; c.dot(sx + r * a.cos(), sy + r * a.sin(), pal::LTGREEN); } }
        skyline(c, dx, dy, hi);
        let aim = if visible && live { (bot_x + dx + (tm * 1.7).sin() * 1.2 * m, 39.5 + dy + (tm * 1.3).cos() * 0.8 * m) } else { (sx, sy) };
        if visible { bot(c, bot_x + dx, feet + dy, dir, tm * 16.0, !live, hi); }
        if hi2 && surge && cx.surge_age < 0.22 { c.ellipse(aim.0, aim.1, 3.0 + 5.0 * boost, 3.0 + 5.0 * boost, pal::GLOW); }
        if live && (0.0..0.45).contains(&shot_age) {
            burst_coins(c, shot_age, (cycle as u32).wrapping_mul(97), end_x + dx, 42.0 + dy, if hi { 8 } else { 6 }, 34.0, 34.0);
        }
        if burst { burst_coins(c, cx.surge_age, 777, CX + dx, 42.0 + dy, (10.0 + 10.0 * mag) as u32, 22.0 + 16.0 * mag, 36.0 + 28.0 * mag); }
        for p in self.parts.iter() {
            if p.col == pal::YELLOW { coin(c, p.x, p.y, p.size * 0.7); } else { c.rect(p.x - p.size * 0.5, p.y - p.size * 0.5, p.size, p.size, p.col); }
        }
        if live && (0.0..0.14).contains(&shot_age) { // muzzle flash + bullet streak from the entry edge
            let (ex, ey) = (sx - dir * (RIN - 1.0), 39.5 + dy);
            c.line(ex, ey, end_x + dx, ey, 1.4, pal::YELLOW);
            if shot_age < 0.08 { c.line(ex, ey, end_x + dx, ey, 0.7, pal::WHITE); }
            for s in [-1.0f32, 1.0] { c.tri((ex, ey), (ex - dir * 4.5, ey + s * 2.5), (ex - dir * 2.0, ey + s * 0.5), pal::ORANGE); }
            c.ellipse(ex, ey, 2.6, 2.6, pal::YELLOW);
        }
        if surge && cx.surge_age < 0.22 {
            for s in [-1.0f32, 1.0] { c.tri((aim.0, aim.1), (aim.0 + s * (10.0 + 10.0 * boost), aim.1 - 3.0), (aim.0 + s * 4.0, aim.1 + 2.0), pal::YELLOW); }
            c.ellipse(aim.0, aim.1, 3.5 + 3.0 * boost, 3.5 + 3.0 * boost, pal::WHITE);
        }
        let (ax, ay) = aim; // crosshair: gaps at the centre, ends stopped at the glass
        let hx = ((RIN - 2.0).powi(2) - (ay - sy).powi(2)).max(0.0).sqrt() - (ax - sx).abs();
        let vy = ((RIN - 2.0).powi(2) - (ax - sx).powi(2)).max(0.0).sqrt() - (ay - sy).abs();
        let (hl, vt) = (hx.max(0.0), vy.max(0.0));
        c.line(ax - hl, ay, ax - 2.5, ay, 1.0, pal::WHITE); c.line(ax + 2.5, ay, ax + hl, ay, 1.0, pal::WHITE);
        c.line(ax, ay - vt, ax, ay - 2.5, 1.0, pal::WHITE); c.line(ax, ay + 2.5, ax, ay + vt, 1.0, pal::WHITE);
        c.ring(ax, ay, 2.4, 2.4, 1.0, pal::WHITE); c.dot(ax - 0.5, ay - 0.5, pal::RED);
        c.ring(sx, sy, R - 1.2, R - 1.2, 2.2, pal::BLACK); c.ring(sx, sy, RIN + 0.5, RIN + 0.5, 0.8, pal::GREY);
        for i in 0..8 { let a = i as f32 * 0.7854 + 0.3927; c.dot(sx + 13.0 * a.cos() - 0.5, sy + 13.0 * a.sin() - 0.5, pal::WHITE); }
        if surge { // bullseye: rings contract as the scope zooms
            c.ring(sx, sy, 13.0 - 5.0 * boost, 13.0 - 5.0 * boost, 1.4, pal::RED);
            c.ring(sx, sy, 8.0 - 3.0 * boost, 8.0 - 3.0 * boost, 1.0, pal::WHITE);
            c.ellipse(sx, sy, 1.5, 1.5, pal::RED);
        }
        if live && (0.02..0.5).contains(&shot_age) {
            c.tri((aim.0 - 2.0, 32.5 + dy), (aim.0 + 2.0, 32.5 + dy), (end_x + dx, 39.0 + dy), pal::DKGREY);
            bubble(c, aim.0 - 8.0, 25.5 + dy, 17.0, 7.0, pal::WHITE, pal::DKGREY);
            c.text(aim.0 - 5.0, 27.5 + dy, "PEW", pal::BLACK, 1.0);
        }
        if surge && cx.surge_age < 0.85 {
            let sc = 1.0 + 0.4 * mag;
            bubble(c, sx - 13.0 * sc, 23.5, 26.0 * sc, 8.0 * sc, pal::WHITE, pal::DKRED);
            c.text(sx - 10.0 * sc, 25.5, "BOOM!", pal::RED, sc);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cx(state: FlameState, t: f32, detail: u8) -> Ctx { Ctx { state, t, motion: 1.0, detail, boost: 0.0, surge_age: 1.0e6, surge_len: 1.0, surge_mag: 0.0, ..Ctx::default() } }
    fn px(state: FlameState, t: f32) -> Vec<u8> { let mut c = Canvas::new(2); Scope::new().draw(&mut c, &cx(state, t, 1)); c.pixels().to_vec() }
    #[test]
    fn idle_scope_is_still_for_any_clock() { assert_eq!(px(FlameState::Idle, 0.0), px(FlameState::Idle, 3.7)); }
    #[test]
    fn the_bot_pops_after_a_shot() { assert_ne!(px(FlameState::Live, 0.6), px(FlameState::Live, 1.3)); }
    #[test]
    fn a_surge_changes_the_idle_picture() {
        let mut s = Ctx { boost: 0.9, surge_age: 0.1, surge_len: 2.0, surge_mag: 0.9, ..cx(FlameState::Idle, 0.0, 2) };
        let mut a = Canvas::new(2); Scope::new().draw(&mut a, &s);
        s.surge_age = 1.0e6; s.boost = 0.0;
        let mut b = Canvas::new(2); Scope::new().draw(&mut b, &s);
        assert_ne!(a.pixels(), b.pixels());
    }
}
