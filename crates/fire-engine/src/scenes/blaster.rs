//! Bot Blaster: a rail cannon pops cute robot bots (one per agent) into gold coins.
use crate::canvas::{pal, Canvas, Col};
use crate::engine::FlameState;
use crate::scene::{rand, Ctx, Particle, Particles, Scene};
use crate::Rng;
const DEFAULTS: [Col; 5] = [pal::ORANGE, pal::GREEN, pal::BLUE, pal::PURPLE, pal::HOTPINK];
#[derive(Clone, Copy)]
struct Bullet { x: f32, y: f32, vx: f32, on: bool }
impl Bullet { const NONE: Bullet = Bullet { x: 0.0, y: 0.0, vx: 0.0, on: false }; }
fn surge_on(cx: &Ctx) -> bool { cx.state != FlameState::Off && cx.surge_age < cx.surge_len && cx.surge_age < 10.0 }
fn bot_count(cx: &Ctx) -> usize { if cx.data.n_agents == 0 { 5 } else { (cx.data.n_agents as usize).min(6) } }
fn bot_cols(cx: &Ctx) -> [Col; 6] {
    let mut o = [pal::ORANGE; 6];
    for i in 0..6 { o[i] = if cx.data.n_agents != 0 && i < cx.data.n_agents as usize && cx.data.agents[i].col.0 != 0 { cx.data.agents[i].col } else { DEFAULTS[i % 5] }; }
    o
}
fn turret_x(cx: &Ctx) -> f32 {
    if cx.state == FlameState::Live { 40.0 + 18.0 * (cx.t * (1.3 + 0.9 * cx.activity.clamp(0.0, 1.0)) * cx.motion.max(0.1)).sin() }
    else if surge_on(cx) { 40.0 + 19.0 * (cx.surge_age * 9.0).sin() } else { 40.0 }
}
fn coin_p(x: f32, y: f32, vx: f32, vy: f32, life: f32, col: Col, size: f32) -> Particle { Particle { x, y, vx, vy, life, max: life, col, size } }
pub struct Blaster { coins: Particles<20>, bullets: [Bullet; 10], bot_y: [f32; 6], bot_dead: [f32; 6], shot_acc: f32, flash: f32, pending: u8, coin_acc: f32 }
impl Blaster {
    pub fn new() -> Self { Self { coins: Particles::new(), bullets: [Bullet::NONE; 10], bot_y: [30.0, 32.0, 30.0, 32.0, 30.0, 32.0], bot_dead: [0.0; 6], shot_acc: 0.0, flash: 0.0, pending: 0, coin_acc: 0.0 } }
    fn bot_pos(&self, cx: &Ctx, i: usize, n: usize) -> (f32, f32) {
        let x = if n <= 1 { 40.0 } else { 15.0 + i as f32 * 50.0 / (n - 1) as f32 };
        let mv = cx.state == FlameState::Live || surge_on(cx);
        let m = cx.motion.max(0.1);
        let w = if mv { (cx.t * 2.3 * m + i as f32 * 1.7).sin() * 0.9 } else { 0.0 };
        let b = if mv { (cx.t * 3.1 * m + i as f32 * 0.9).sin() * 0.7 } else { 0.0 };
        (x + w, self.bot_y[i] + b)
    }
    fn pop(&mut self, cx: &Ctx, x: f32, y: f32, rng: &mut dyn Rng) {
        let live = cx.state == FlameState::Live;
        let left = (cx.surge_len - cx.surge_age).max(0.05);
        let cap = [10usize, 16, 20][cx.detail.min(2) as usize];
        for k in 0..(4 + 2 * cx.detail as usize + if surge_on(cx) { 3 } else { 0 }) {
            if self.coins.len() >= cap { break; }
            let mut life = rand(rng, 0.5, 0.9); if !live { life = life.min(left); }
            self.coins.spawn(coin_p(x + rand(rng, -2.0, 2.0), y + rand(rng, -2.0, 2.0), rand(rng, -12.0, 12.0), rand(rng, -25.0, -5.0), life, if k % 3 == 0 { pal::GOLD } else { pal::YELLOW }, rand(rng, 1.3, 2.0)));
        }
        for k in 0..(2 + cx.detail as usize) {
            if self.coins.len() >= cap { break; }
            let mut life = rand(rng, 0.3, 0.6); if !live { life = life.min(left); }
            self.coins.spawn(coin_p(x + rand(rng, -3.0, 3.0), y + rand(rng, -3.0, 3.0), rand(rng, -18.0, 18.0), rand(rng, -18.0, 18.0), life, if k % 2 == 0 { pal::WHITE } else { pal::LTORANGE }, rand(rng, 1.0, 1.4)));
        }
    }
}
impl Default for Blaster { fn default() -> Self { Self::new() } }
impl Scene for Blaster {
    fn reset(&mut self, _rng: &mut dyn Rng) { self.coins.clear(); self.bullets = [Bullet::NONE; 10]; self.bot_y = [30.0, 32.0, 30.0, 32.0, 30.0, 32.0]; self.bot_dead = [0.0; 6]; self.shot_acc = 0.0; self.flash = 0.0; self.pending = 0; self.coin_acc = 0.0; }
    fn surge(&mut self, mag: f32, _rng: &mut dyn Rng) { self.pending = (self.pending as f32 + 5.0 + 16.0 * mag).min(28.0) as u8; }
    fn update(&mut self, dt: f32, cx: &Ctx, rng: &mut dyn Rng) {
        if dt <= 0.0 { return; }
        self.coins.step(dt, 90.0, 0.9); self.flash = (self.flash - dt).max(0.0);
        let live = cx.state == FlameState::Live;
        let active = live || surge_on(cx);
        let left = (cx.surge_len - cx.surge_age).max(0.05);
        let n = bot_count(cx);
        if active {
            for i in 0..6 {
                if self.bot_dead[i] > 0.0 { self.bot_dead[i] -= dt; if self.bot_dead[i] <= 0.0 { self.bot_dead[i] = 0.0; self.bot_y[i] = 26.0; } }
                else if i < n { self.bot_y[i] += dt * 1.5 * cx.motion.max(0.1); if self.bot_y[i] > 36.0 { self.bot_y[i] = 26.0; } }
            }
        }
        for bi in 0..10 {
            if !self.bullets[bi].on { continue; }
            let mut b = self.bullets[bi];
            b.y -= 36.0 * dt; b.x += b.vx * dt;
            let mut hit = None;
            for i in 0..n {
                if self.bot_dead[i] == 0.0 {
                    let (bx, by) = self.bot_pos(cx, i, n);
                    if b.y > by - 3.0 && b.y < by + 5.0 && (bx - b.x).abs() < 4.5 { hit = Some((i, bx, by)); break; }
                }
            }
            if let Some((i, bx, by)) = hit { b.on = false; self.bot_dead[i] = if live { 1.1 } else { 1.1_f32.min(left) }; self.pop(cx, bx, by, rng); }
            else if b.y < 18.0 { b.on = false; }
            self.bullets[bi] = b;
        }
        if active && (live || left > 0.3) {
            let rate = (2.0 + 5.0 * cx.activity.clamp(0.0, 1.0) + cx.boost * 10.0) * cx.motion.max(0.1);
            self.shot_acc += dt * rate;
            while self.shot_acc >= 1.0 {
                self.shot_acc -= 1.0;
                let tx = turret_x(cx);
                for bi in 0..10 {
                    if !self.bullets[bi].on {
                        let vx = if surge_on(cx) { rand(rng, -6.0, 6.0) } else { 0.0 };
                        self.bullets[bi] = Bullet { x: tx + rand(rng, -0.4, 0.4), y: 41.0, vx, on: true };
                        self.flash = 0.09;
                        break;
                    }
                }
            }
        }
        if self.pending > 0 && cx.state != FlameState::Off {
            self.coin_acc += dt * 30.0;
            while self.pending > 0 && self.coin_acc >= 1.0 {
                self.coin_acc -= 1.0; self.pending -= 1;
                let cap = [10usize, 16, 20][cx.detail.min(2) as usize];
                if self.coins.len() < cap {
                    let mut life = rand(rng, 0.6, 1.0); if !live { life = life.min(left); }
                    self.coins.spawn(coin_p(rand(rng, 18.0, 62.0), 26.0, rand(rng, -10.0, 10.0), rand(rng, -20.0, -4.0), life, pal::YELLOW, rand(rng, 1.4, 2.0)));
                }
            }
        }
    }
    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let off = cx.state == FlameState::Off;
        let live = cx.state == FlameState::Live;
        let surge = surge_on(cx);
        let d = cx.detail;
        let surge_str = if surge { cx.boost.clamp(0.0, 1.0) * (0.45 + 0.55 * cx.surge_mag.clamp(0.0, 1.0)) } else { 0.0 };
        let n = bot_count(cx);
        let cols = bot_cols(cx);
        let tx = turret_x(cx);
        c.ellipse(40.0, 57.6, 24.0, 1.4, pal::SHADOW);
        c.rect(10.0, 55.5, 60.0, 2.0, pal::DKGREY); c.rect(10.0, 55.5, 60.0, 0.8, pal::LTGREY); c.rect(14.0, 57.0, 4.0, 1.4, pal::DKGREY); c.rect(62.0, 57.0, 4.0, 1.4, pal::DKGREY);
        for i in 0..n {
            if self.bot_dead[i] > 0.0 { continue; }
            let (bx, by) = self.bot_pos(cx, i, n);
            let look = if live || surge { (tx - bx).clamp(-0.5, 0.5) * 0.6 } else { 0.0 };
            let blink = (live || surge) && (cx.t * 0.55 * cx.motion.max(0.1) + i as f32 * 0.43).rem_euclid(3.0) < 0.13;
            bot(c, bx, by, cols[i], off, live || surge, blink, look, d, cx.t, i);
        }
        if surge_str > 0.05 {
            let w = 1.0 + 5.0 * surge_str;
            if d >= 2 { c.ellipse(tx, 32.0, w + 2.0 * surge_str, 9.0, pal::GLOW); }
            c.rect(tx - w * 0.5, 22.0, w, 19.0, pal::YELLOW); c.rect(tx - 0.5, 22.0, 1.0, 19.0, pal::WHITE);
        }
        turret(c, tx, off, if live || surge { self.flash } else { 0.0 }, d);
        for b in self.bullets.iter() {
            if b.on && (live || surge) {
                c.rect(b.x - 0.6, b.y - 2.0, 1.2, 4.0, pal::YELLOW);
                if d >= 1 { c.rect(b.x - 0.6, b.y - 2.0, 1.2, 1.2, pal::WHITE); }
            }
        }
        for p in self.coins.iter() {
            let f = (p.life / 0.15).min(1.0);
            let s = p.size * f;
            if p.col == pal::GOLD || p.col == pal::YELLOW {
                let rx = (s * (0.4 + 0.6 * (p.life * 14.0 + p.x).sin().abs())).max(0.5);
                c.ellipse(p.x, p.y, rx + 0.5 * f, s + 0.5 * f, pal::DKYELLOW); c.ellipse(p.x, p.y, rx, s, pal::YELLOW);
            } else { c.rect(p.x - s * 0.5, p.y - s * 0.5, s, s, p.col); }
        }
        if surge_str > 0.05 {
            let sc = 1.0 + 0.3 * surge_str;
            let w = Canvas::text_width("BOOM!", sc);
            let pop = (cx.surge_age / 0.05).min(1.0);
            c.ellipse(40.0, 24.5, (w * 0.55 + 2.0) * pop, (2.6 * sc + 1.5) * pop, pal::YELLOW);
            for s in [-1.0f32, 1.0] { c.tri((40.0 + s * (w * 0.55 + 4.0) * pop, 26.5), (40.0 + s * w * 0.3, 22.0), (40.0 + s * w * 0.3, 27.0), pal::RED); }
            c.text(40.0 - w * 0.5 + 0.7, 22.2, "BOOM!", pal::RED, sc); c.text(40.0 - w * 0.5, 21.5, "BOOM!", pal::BLACK, sc);
        }
    }
}
fn bot(c: &mut Canvas, x: f32, y: f32, col: Col, off: bool, moving: bool, blink: bool, look: f32, d: u8, t: f32, i: usize) {
    let wave = if moving && !off { (t * 5.0 + i as f32 * 1.3).sin() * 0.9 } else { 0.0 };
    let tilt = if moving && !off { (t * 2.0 + i as f32).sin() * 0.8 } else { 0.0 };
    c.rect(x - 4.7, y - 1.0 + wave, 1.0, 3.0, col); c.rect(x + 3.7, y - 1.0 - wave, 1.0, 3.0, col);
    if off { c.line(x, y - 3.0, x + 2.5, y - 2.0, 1.0, col); c.dot(x + 2.0, y - 2.5, pal::DKGREY); }
    else { c.line(x, y - 3.0, x + tilt, y - 5.0, 1.0, col); c.dot(x + tilt - 0.5, y - 5.5, pal::YELLOW); }
    c.rect(x - 4.0, y - 3.0, 8.0, 6.0, col);
    if d >= 1 { c.rect(x - 3.0, y - 2.0, 2.0, 1.0, pal::WHITE); }
    c.rect(x - 3.0, y + 3.0, 2.0, 1.5, pal::DKGREY); c.rect(x + 1.0, y + 3.0, 2.0, 1.5, pal::DKGREY);
    if off || blink { c.rect(x - 3.0, y - 1.0, 2.0, 1.0, pal::BLACK); c.rect(x + 1.0, y - 1.0, 2.0, 1.0, pal::BLACK); }
    else {
        for s in [-1.0f32, 1.0] {
            let ex = x + s * 2.0;
            c.ellipse(ex, y - 1.0, 1.3, 1.6, pal::WHITE); c.rect(ex - 0.5 + look, y - 1.7, 1.0, 1.4, pal::BLACK);
            if d >= 1 { c.dot(ex - 0.8 + look, y - 1.8, pal::WHITE); }
        }
    }
    if off { c.rect(x - 0.5, y + 1.5, 1.0, 1.0, pal::BLACK); } else { c.line(x - 1.0, y + 1.5, x + 1.0, y + 1.5, 0.8, pal::BLACK); }
    c.rect(x - 1.0, y + 2.2, 2.0, 1.5, if off { pal::DKGREY } else { pal::YELLOW });
    if off { c.text(x - 4.0, y - 7.0, "Z", pal::LTGREY, 1.0); }
}
fn turret(c: &mut Canvas, tx: f32, off: bool, flash: f32, d: u8) {
    c.ellipse(tx, 56.8, 8.0, 1.0, pal::SHADOW);
    c.rect(tx - 6.0, 53.0, 12.0, 3.0, pal::DKGREY); c.rect(tx - 6.0, 53.0, 12.0, 1.0, pal::LTGREY);
    c.rect(tx - 5.0, 49.0, 10.0, 4.5, pal::DKGREY); c.rect(tx - 5.0, 49.0, 10.0, 1.5, pal::CYAN);
    if d >= 1 { c.rect(tx - 4.0, 49.4, 2.0, 0.8, pal::WHITE); }
    let top = if flash > 0.0 { 41.5 } else { 40.5 };
    if off { c.rect(tx - 1.7, 42.0, 3.4, 7.0, pal::DKGREY); }
    else { c.rect(tx - 1.7, top, 3.4, 49.0 - top, pal::YELLOW); if d >= 1 { c.rect(tx + 0.5, top, 1.0, 49.0 - top, pal::DKYELLOW); } }
    if flash > 0.0 && !off {
        if d >= 2 { c.ellipse(tx, top - 0.5, 4.0, 3.0, pal::GLOW); }
        c.ellipse(tx, top - 0.5, 2.2, 2.2, pal::YELLOW); c.line(tx - 2.5, top - 0.5, tx + 2.5, top - 0.5, 0.8, pal::WHITE);
    }
    if off { c.rect(tx + 1.0, 50.8, 2.0, 1.0, pal::BLACK); }
    else { c.ellipse(tx + 2.0, 51.0, 1.4, 1.5, pal::WHITE); c.rect(tx + 1.7, 50.4, 1.0, 1.2, pal::BLACK); }
    c.rect(tx - 3.5, 50.2, 1.5, 1.5, if off { pal::DKGREY } else { pal::GREEN });
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;
    use crate::scene::{AgentBar, Data};
    fn data(n: u8, first: Col) -> Data {
        let cols = [first, pal::GREEN, pal::BLUE, pal::PURPLE, pal::HOTPINK, pal::YELLOW, pal::CYAN, pal::RED];
        let mut d = Data { level: 0.5, n_agents: n, ..Data::default() };
        for i in 0..n as usize { d.agents[i] = AgentBar { live: true, share: 1.0, col: cols[i] }; }
        d
    }
    fn pixels(cx: &Ctx) -> Vec<u8> { let mut c = Canvas::new(2); Blaster::new().draw(&mut c, cx); c.pixels().to_vec() }
    fn live(data: Data, activity: f32) -> Ctx { Ctx { state: FlameState::Live, t: 2.0, motion: 1.0, detail: 1, activity, data, ..Ctx::default() } }
    #[test]
    fn the_picture_changes_with_the_number_of_agents() { assert_ne!(pixels(&live(data(2, pal::ORANGE), 0.0)), pixels(&live(data(6, pal::ORANGE), 0.0))); }
    #[test]
    fn the_picture_changes_with_the_agent_colours() { assert_ne!(pixels(&live(data(4, pal::ORANGE), 0.0)), pixels(&live(data(4, pal::RED), 0.0))); }
    #[test]
    fn the_picture_changes_with_the_token_rate() {
        let run = |activity: f32| {
            let mut b = Blaster::new();
            let mut rng = crate::XorShift64::new(7);
            let mut cx = live(data(4, pal::ORANGE), activity);
            for i in 0..20 { cx.t = i as f32 * 0.05; b.update(0.05, &cx, &mut rng); }
            cx.t = 1.0;
            let mut c = Canvas::new(2); b.draw(&mut c, &cx); c.pixels().to_vec()
        };
        assert_ne!(run(0.0), run(1.0));
    }
    #[test]
    fn idle_is_a_still_pose_for_any_clock() {
        let a = Ctx { state: FlameState::Idle, t: 0.0, detail: 1, data: data(4, pal::ORANGE), ..Ctx::default() };
        let b = Ctx { state: FlameState::Idle, t: 9.0, detail: 1, data: data(4, pal::ORANGE), ..Ctx::default() };
        assert_eq!(pixels(&a), pixels(&b));
    }
}
