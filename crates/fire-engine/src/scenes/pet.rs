//! Pocket pet: an egg-shaped handheld toy (plastic shell, grey LCD, three buttons) whose screen pet
//! evolves with the day's level (egg -> baby -> teen -> winged adult). Live it bounces and munches
//! floating data bits; Idle it yawns over a sleeping bubble; Off it curls under a blanket. A surge
//! flashes the screen, morphs the silhouette through every stage, and ends in a wing-flap dance.
use crate::canvas::{pal, Canvas, Col};
use crate::engine::FlameState;
use crate::scene::{hash01, rand, Ctx, Particle, Particles, Scene};
use crate::Rng;

const LCD: (f32, f32, f32, f32) = (31.5, 32.5, 17.0, 14.0); // x, y, w, h
const FLOOR: f32 = 44.5; // screen floor (bottom of the pet's feet)
const BITS: [(f32, f32, Col); 3] = [(34.0, 36.5, pal::YELLOW), (40.0, 35.0, pal::ORANGE), (46.0, 36.5, pal::HOTPINK)];

/// Evolution stage from the day's fullness: 0 egg, 1 baby, 2 teen, 3 adult.
fn stage(level: f32) -> u8 {
    let l = level.clamp(0.0, 1.0);
    if l < 0.2 { 0 } else if l < 0.45 { 1 } else if l < 0.7 { 2 } else { 3 }
}

fn dims(s: u8) -> (f32, f32) {
    match s { 0 => (3.2, 3.8), 1 => (4.2, 4.8), 2 => (5.0, 5.8), _ => (5.6, 6.6) }
}

pub struct Pet { sparks: Particles<40> }

impl Pet { pub fn new() -> Self { Self { sparks: Particles::new() } } }
impl Default for Pet { fn default() -> Self { Self::new() } }

impl Scene for Pet {
    fn update(&mut self, dt: f32, _cx: &Ctx, _rng: &mut dyn Rng) { self.sparks.step(dt, 0.0, 0.6); }

    fn surge(&mut self, mag: f32, rng: &mut dyn Rng) {
        let n = (10.0 + 30.0 * mag).min(40.0) as usize;
        for _ in 0..n {
            let life = rand(rng, 0.35, 0.75);
            self.sparks.spawn(Particle {
                x: rand(rng, 28.0, 52.0), y: rand(rng, 27.0, 46.0),
                vx: rand(rng, -1.0, 1.0) * (4.0 + 14.0 * mag), vy: rand(rng, -1.0, 1.0) * (4.0 + 14.0 * mag),
                life, max: life, col: [pal::YELLOW, pal::WHITE, pal::CYAN][(rng.gen_f64() * 3.0) as usize % 3],
                size: rand(rng, 1.2, 2.0),
            });
        }
    }

    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let (off, live, d, m) = (cx.state == FlameState::Off, cx.state == FlameState::Live, cx.detail, cx.motion);
        let st = stage(cx.data.level);
        let (rx, ry) = dims(st);
        // --- egg shell ---
        c.ellipse(40.0, 57.5, 15.5, 1.6, pal::SHADOW);
        if !off && d >= 2 { c.ellipse(40.0, 41.0, 16.0, 18.5, pal::GLOW); }
        if d >= 1 { c.ellipse(40.8, 41.4, 13.5, 16.5, pal::DKBLUE); }
        c.ellipse(40.0, 41.0, 13.5, 16.5, if off { pal::GREY } else { pal::CYAN });
        if !off && d >= 1 {
            c.rect(31.0, 49.5, 18.0, 3.0, pal::DKBLUE); // base band
            c.ellipse(34.0, 30.0, 3.0, 1.4, pal::WHITE); // shine
        }
        // --- bezel + LCD ---
        c.rect(30.0, 30.5, 20.0, 18.5, pal::DKGREY);
        c.rect(LCD.0, LCD.1, LCD.2, LCD.3, if off { pal::DKGREY } else { pal::LTGREY });
        if !off && d >= 2 { c.dot(32.0, 33.0, pal::WHITE); }

        if off {
            // curled under the blanket, dark LCD, ZZZ
            let (brx, bry) = (rx + 2.0, 3.0);
            c.ellipse(40.0, FLOOR - 1.5, brx, bry, pal::LTGREY);
            c.rect(31.8, FLOOR - 2.5, 16.4, 5.0, pal::BLUE);
            c.ellipse(40.0, FLOOR - 2.5, brx * 0.7, 2.2, pal::BLUE);
            for i in 0..4 { c.dot(33.5 + 4.0 * i as f32, FLOOR - 3.0, pal::DKBLUE); }
            c.text(33.0, 33.5, "Z", pal::LTGREY, 1.0);
            c.text(36.5, 36.5, "Z", pal::GREY, 1.0);
        } else {
            let boost = cx.boost;
            let age = cx.surge_age;
            let surge = boost > 0.02 && age < cx.surge_len;
            let (px, py, wing, mouth, blink) = if !live {
                (40.0, FLOOR - ry, 0.0, 2, true) // Idle: centred, yawning, eyes shut
            } else if surge && age >= 0.6 * cx.surge_len {
                // evolution finale: adult, airborne, wings wide open
                let jump = (age * 16.0).sin().abs() * (2.0 + 3.0 * cx.surge_mag);
                (40.0, FLOOR - ry - jump, (age * 34.0).sin() * 2.6 * (0.5 + cx.surge_mag), 1, false)
            } else {
                let range = (8.0 - rx).max(2.5);
                let px = 40.0 + (cx.t * 2.1 * m).sin() * range;
                let hop = (cx.t * 5.0 * m).sin().abs() * 1.2;
                let blink = (cx.t * 0.5).fract() < 0.07;
                (px, FLOOR - ry - hop, if st == 3 { (cx.t * 10.0 * m).sin() * 1.2 } else { 0.0 }, 0, blink)
            };
            if live && !surge {
                // floating data bits the pet munches: shrinks as it gets close
                for (i, (bx, by, col)) in BITS.iter().enumerate() {
                    let x = bx + (cx.t * 0.7 * m + i as f32).sin() * 0.8;
                    let y = by + (cx.t * 1.8 * m + i as f32 * 2.1).sin() * 1.2;
                    let eat = ((x - px).abs() / 3.0).clamp(0.25, 1.0);
                    if d >= 1 && hash01((cx.t * 2.0) as u32 * 7 + i as u32) > 0.6 { c.dot(x + 1.5, y - 1.5, pal::WHITE); }
                    c.rect(x - 1.2 * eat, y - 1.2 * eat, 2.4 * eat, 2.4 * eat, *col);
                }
            }
            creature(c, px, py, st, wing, mouth, blink, d >= 2);
            if !live && !surge {
                // sleeping bubble fresh from the yawn (still pose)
                c.ring(46.5, 34.5, 2.0, 2.0, 0.8, pal::BLUE);
                c.dot(45.7, 33.7, pal::WHITE);
            }
            if surge { self.surge_draw(c, cx, st); }
            for p in self.sparks.iter() { c.rect(p.x - p.size * 0.5, p.y - p.size * 0.5, p.size, p.size, p.col); }
        }

        // --- three buttons ---
        for (i, col) in [pal::RED, pal::YELLOW, pal::GREEN].iter().enumerate() {
            c.rect(31.0 + 7.0 * i as f32, 50.5, 4.0, 2.5, if off { pal::DKGREY } else { *col });
        }
        if !off && d >= 1 { for i in 0..3 { c.dot(29.0, 52.0 + 1.5 * i as f32, pal::DKBLUE); } }
        if !off && d >= 2 { c.dot(40.0, 25.8, pal::ORANGE); } // power nub, stays in the safe area
    }
}

impl Pet {
    fn surge_draw(&self, c: &mut Canvas, cx: &Ctx, _st: u8) {
        let (age, len, mag, boost) = (cx.surge_age, cx.surge_len, cx.surge_mag, cx.boost);
        let k = (age * 30.0) as u32;
        let sh = (hash01(k) - 0.5) * 2.0 * boost;
        let f = age / len.max(0.05);
        if f < 0.6 {
            // white flash + black silhouette morphing through every stage
            c.rect(LCD.0, LCD.1, LCD.2, LCD.3, pal::WHITE);
            let s = if f < 0.3 { 3 } else { ((age - 0.3 * len) / (0.1 * len.max(1.0)) * 1.0) as u8 % 4 };
            let (rx, ry) = dims(s);
            let grow = (1.0 + 0.35 * mag) * (1.0 + 0.2 * boost);
            let (x, y) = (40.0 + sh, FLOOR - ry * grow);
            c.ellipse(x, y, rx * grow, ry * grow, pal::BLACK);
            if s > 0 { c.rect(x - rx * grow - 1.2, y - 1.5, 2.0, 3.5, pal::BLACK); c.rect(x + rx * grow - 0.8, y - 1.5, 2.0, 3.5, pal::BLACK); }
            if s == 3 { c.tri((x - rx, y - 2.0), (x - rx - 4.0, y - 5.0), (x - rx - 1.0, y + 1.0), pal::BLACK); c.tri((x + rx, y - 2.0), (x + rx + 4.0, y - 5.0), (x + rx + 1.0, y + 1.0), pal::BLACK); }
            if f >= 0.3 && cx.detail >= 2 { c.ellipse(40.0, 39.0, 16.0 * boost + 4.0, 14.0 * boost + 4.0, pal::GLOW); }
        } else {
            // celebration: sparkle crosses + UP! gag, sized by mag
            if cx.detail >= 1 {
                for i in 0..(4 + (6.0 * mag) as u32) {
                    let x = 32.0 + hash01(k * 3 + i * 11) * 16.0;
                    let y = 33.0 + hash01(k * 5 + i * 7) * 12.0;
                    let s = 0.8 + 0.7 * mag;
                    c.line(x - s, y, x + s, y, 1.0, pal::YELLOW);
                    c.line(x, y - s, x, y + s, 1.0, pal::YELLOW);
                }
            }
            c.text(56.0, 24.0, "UP!", pal::YELLOW, 1.0);
        }
    }
}

/// Draws the creature at centre-x `px`, feet on `py + ry` (body centre `py`). mouth: 0 smile, 1 munch, 2 yawn.
fn creature(c: &mut Canvas, px: f32, py: f32, st: u8, wing: f32, mouth: u8, shut: bool, hi2: bool) {
    let (rx, ry) = dims(st);
    let body = if st == 0 { pal::WHITE } else { pal::GREEN };
    let dk = if st == 0 { pal::GREY } else { pal::DKGREEN };
    if st == 3 {
        // cyber wings (back, behind the body)
        c.tri((px - rx, py - 2.0), (px - rx - 3.5, py - 4.0 - wing), (px - rx - 1.0, py + 1.5), pal::BLUE);
        c.tri((px + rx, py - 2.0), (px + rx + 3.5, py - 4.0 - wing), (px + rx + 1.0, py + 1.5), pal::BLUE);
        c.tri((px - rx - 0.3, py - 1.0), (px - rx - 2.2, py - 3.0 - wing * 0.7), (px - rx - 0.8, py + 0.5), pal::LTBLUE);
        c.tri((px + rx + 0.3, py - 1.0), (px + rx + 2.2, py - 3.0 - wing * 0.7), (px + rx + 0.8, py + 0.5), pal::LTBLUE);
    }
    c.ellipse(px, py, rx, ry, body);
    if hi2 && st > 0 { c.ellipse(px - rx * 0.35, py - ry * 0.35, rx * 0.4, ry * 0.3, pal::LTGREEN); }
    if st >= 2 { c.rect(px - 3.0, py + ry - 1.5, 2.5, 1.5, pal::DKRED); c.rect(px + 0.5, py + ry - 1.5, 2.5, 1.5, pal::DKRED); }
    // eyes
    for s in [-1.0f32, 1.0] {
        let (ex, ey) = (px + s * rx * 0.4, py - ry * 0.15);
        if shut {
            c.line(ex - 1.0, ey, ex + 1.0, ey, 0.8, pal::BLACK);
        } else {
            c.ellipse(ex, ey, 1.3, 1.5, if st == 0 { pal::BLACK } else { pal::WHITE });
            if st > 0 { c.rect(ex - 0.4 + s * 0.4, ey - 0.5, 0.9, 1.1, pal::BLACK); c.dot(ex - 0.2 + s * 0.4, ey - 0.4, pal::WHITE); }
        }
    }
    // mouth: smile / munch / yawn
    match mouth {
        1 => { c.ellipse(px, py + ry * 0.4, 1.4, 1.7, pal::DKRED); c.dot(px - 0.4, py + ry * 0.4 + 0.3, pal::PINK); }
        2 => { c.ellipse(px, py + ry * 0.35, 1.9, 2.6, pal::DKRED); c.dot(px - 0.5, py + ry * 0.35 + 0.5, pal::PINK); }
        _ => c.line(px - 1.3, py + ry * 0.35, px + 1.3, py + ry * 0.35, 0.8, pal::DKRED),
    }
    // headphones: small (baby), big + mic (teen/adult); the egg wears none
    if st > 0 {
        let cup_w = if st == 1 { 2.0 } else { 2.4 };
        let cup_h = if st == 1 { 3.0 } else { 4.0 };
        c.line(px - rx, py - cup_h * 0.4, px + rx, py - cup_h * 0.4, if st == 1 { 1.0 } else { 1.4 }, pal::YELLOW);
        c.rect(px - rx - 0.4, py - cup_h * 0.4 - cup_h * 0.5, cup_w, cup_h, pal::RED);
        c.rect(px + rx - cup_w + 0.4, py - cup_h * 0.4 - cup_h * 0.5, cup_w, cup_h, pal::RED);
        c.dot(px - rx - 0.2, py - cup_h * 0.4, pal::WHITE);
        c.dot(px + rx + 0.2, py - cup_h * 0.4, pal::WHITE);
        if st >= 2 { c.line(px + rx + 0.5, py, px + 1.5, py + ry * 0.35, 0.8, pal::RED); c.dot(px + 1.5, py + ry * 0.35, pal::DKRED); }
    }
    let _ = dk;
}

#[cfg(test)]
fn lit(level: f32, scale: usize, detail: u8) -> usize {
    let pet = Pet::new();
    let mut cnv = Canvas::new(scale);
    let cx = Ctx { state: FlameState::Live, t: 2.0, detail, data: crate::scene::Data { level, ..Default::default() }, ..Ctx::default() };
    pet.draw(&mut cnv, &cx);
    // the green body (plus, for the adult, its blue wings) is the evolved part
    cnv.pixels().iter().filter(|&&p| p == pal::GREEN.0 || p == pal::BLUE.0 || p == pal::LTBLUE.0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_day_pet_is_visibly_bigger_than_an_empty_day_one_at_every_scale() {
        for s in 1..=3 {
            let (lo, hi) = (lit(0.05, s, 0), lit(0.95, s, 0));
            assert!(hi > lo + 20 * s * s, "scale {s}: empty {lo}, full {hi}");
        }
    }

    #[test]
    fn an_idle_pet_ignores_the_clock_and_both_levels_differ_when_idle() {
        let pet = Pet::new();
        let mk = |t: f32, level: f32| {
            let mut cnv = Canvas::new(2);
            let cx = Ctx { state: FlameState::Idle, t, detail: 0, data: crate::scene::Data { level, ..Default::default() }, ..Ctx::default() };
            pet.draw(&mut cnv, &cx);
            cnv.pixels().to_vec()
        };
        assert_eq!(mk(0.0, 0.62), mk(3.7, 0.62), "idle still pose must not depend on t");
        assert_ne!(mk(0.0, 0.05), mk(0.0, 0.95), "idle must show the day's level too");
    }
}
