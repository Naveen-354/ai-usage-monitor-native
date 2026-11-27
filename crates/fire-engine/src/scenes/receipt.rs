//! Receipt printer: beige POS printer spitting a paper tape with scrolling print.
//! Speed follows the token rate, length follows the day's level. A surge shoots
//! out accordion folds and a TOTAL flash. Off is a grey, blank unit.
use crate::canvas::{pal, Canvas};
use crate::engine::FlameState;
use crate::scene::{hash01, Ctx, Scene};
use crate::Rng;
const SLOT_Y: f32 = 43.0;
const PAPER_X: f32 = 27.0;
const PAPER_W: f32 = 26.0;
const LINE_STEP: f32 = 3.0;
const TEXT_PERIOD: f32 = 18.0;
const TEXTS: [&str; 3] = ["TOKENS", "TOTAL", "THANKS"];
pub struct Receipt { feed: f32 }
impl Receipt { pub fn new() -> Self { Self { feed: 0.0 } } }
impl Default for Receipt { fn default() -> Self { Self::new() } }
fn surge_active(cx: &Ctx) -> bool {
    cx.state != FlameState::Off && cx.boost > 0.02 && cx.surge_age >= 0.0 && cx.surge_age < cx.surge_len
}
impl Scene for Receipt {
    fn reset(&mut self, _rng: &mut dyn Rng) { self.feed = 0.0; }
    fn surge(&mut self, _mag: f32, _rng: &mut dyn Rng) {}
    fn update(&mut self, dt: f32, cx: &Ctx, _rng: &mut dyn Rng) {
        if cx.state == FlameState::Off { return; }
        let live = cx.state == FlameState::Live;
        let surging = surge_active(cx);
        if !live && !surging { return; }
        let base = if live { 5.0 } else { 0.0 };
        let extra = if surging { cx.boost.clamp(0.0, 1.0) * (18.0 + 22.0 * cx.surge_mag.clamp(0.0, 1.0)) } else { 0.0 };
        let speed = (base + 12.0 * cx.activity.clamp(0.0, 1.0) + extra) * cx.motion.max(0.0);
        self.feed += dt.max(0.0) * speed;
    }
    fn draw(&self, c: &mut Canvas, cx: &Ctx) {
        let off = cx.state == FlameState::Off;
        let live = cx.state == FlameState::Live;
        let d = cx.detail;
        let surging = surge_active(cx);
        let mag = cx.surge_mag.clamp(0.0, 1.0);
        let surge = if surging { cx.boost.clamp(0.0, 1.0) * (0.45 + 0.55 * mag) } else { 0.0 };
        let act = if live || surging { cx.activity.clamp(0.0, 1.0) } else { 0.0 };
        let level = cx.data.level.clamp(0.0, 1.0);
        let jx = if surge > 0.01 { (hash01((cx.surge_age * 30.0) as u32) - 0.5) * 1.6 * surge } else { 0.0 };
        let moving = live || surging;
        let sway = if moving { (cx.t * 3.1).sin() * 0.5 * (0.4 + 0.6 * act) + surge * 0.6 } else { 0.0 };
        // Paper length from the day's level, plus the surge shoot-out (tip stays in the safe area).
        let base_len = 5.0 + 15.0 * level;
        let extra_len = surge * (7.0 + 11.0 * mag);
        let len = (base_len + extra_len).min(SLOT_Y - 23.0).max(4.0);
        let top = SLOT_Y - len;
        let px = PAPER_X + sway;
        // Shadow, plinth, body, deck.
        c.ellipse(40.0, 57.6, 24.0, 1.2, pal::SHADOW);
        c.rect(18.0 + jx, 54.5, 44.0, 2.5, pal::BROWN); c.rect(18.0 + jx, 56.5, 44.0, 0.5, pal::DKBROWN);
        c.rect(20.0 + jx, 46.0, 40.0, 9.0, pal::TAN); c.rect(20.0 + jx, 44.0, 40.0, 2.0, pal::CREAM);
        if d >= 1 { c.rect(58.0 + jx, 46.0, 2.0, 9.0, pal::DKBROWN); c.rect(20.0 + jx, 46.0, 1.5, 9.0, pal::CREAM); }
        // Paper tape with a zig-zag torn tip.
        c.rect(px, top + 1.0, PAPER_W, len - 1.0, pal::WHITE);
        let mut i = 0.0;
        while i < PAPER_W { if (i as u32) % 2 == 0 { c.rect(px + i, top, 1.0, 1.0, pal::WHITE); } i += 2.0; }
        if d >= 1 { c.rect(px + PAPER_W - 1.5, top + 1.0, 1.5, len - 1.0, pal::LTGREY); }
        if d >= 2 && !off { c.ellipse(px + 5.0, top + 1.5, 5.0, 0.8, pal::SHADOW); }
        // Print (never in Off): scrolling lines and an occasional word.
        let mut text_ys = [f32::NAN; 3];
        if !off {
            let m_max = (self.feed / TEXT_PERIOD).floor() as i32;
            for j in 0..3 {
                let m = m_max - j;
                let y = SLOT_Y - (self.feed - m as f32 * TEXT_PERIOD) - 6.0;
                if y < top { break; }
                text_ys[j as usize] = y;
                let s = TEXTS[m.rem_euclid(3) as usize];
                let w = Canvas::text_width(s, 1.0);
                c.text(px + (PAPER_W - w) * 0.5, y, s, pal::DKGREY, 1.0);
            }
            let k_max = (self.feed / LINE_STEP).floor() as i32;
            for j in 0..12 {
                let k = k_max - j;
                let y = SLOT_Y - (self.feed - k as f32 * LINE_STEP);
                if y < top { break; }
                if y > SLOT_Y - 1.0 { continue; }
                if text_ys.iter().any(|&ty| ty.is_finite() && y + 1.0 > ty - 1.0 && y < ty + 6.0) { continue; }
                c.rect(px + 3.0, y, 9.0 + hash01(k as u32) * 11.0, 1.0, pal::DKGREY);
            }
            // Accordion creases during a surge.
            if surge > 0.03 {
                let mut y = top + 4.0;
                while y < SLOT_Y - 2.0 { c.line(px, y, px + PAPER_W, y, 1.0, pal::DKGREY); y += 4.0; }
            }
        }
        // Paper guides and the slot lip over the paper base.
        c.rect(25.0 + jx, 42.5, 2.0, 4.0, pal::DKBROWN); c.rect(53.0 + jx, 42.5, 2.0, 4.0, pal::DKBROWN);
        c.rect(PAPER_X + jx, SLOT_Y, PAPER_W, 2.0, pal::BLACK);
        if d >= 1 {
            c.rect(22.0 + jx, 49.0, 4.0, 1.0, pal::DKBROWN); c.rect(22.0 + jx, 51.0, 4.0, 1.0, pal::DKBROWN);
            c.rect(55.0 + jx, 51.5, 3.0, 1.5, pal::DKBROWN);
        }
        // LED: green while working, dark when off, red flash on a surge.
        let led = if off { pal::DKGREY } else if surging {
            if ((cx.surge_age * 10.0) as u32) % 2 == 0 { pal::RED } else { pal::GREEN }
        } else if live {
            if (cx.t * 2.0).fract() < 0.75 { pal::GREEN } else { pal::LTGREEN }
        } else { pal::GREEN };
        if d >= 2 && !off { c.ellipse(56.5 + jx, 49.5, 4.0, 3.0, pal::GLOW); }
        c.rect(55.0 + jx, 48.5, 3.0, 2.0, led);
        if d >= 2 && !off { c.dot(55.8 + jx, 48.9, pal::WHITE); c.ellipse(58.0 + jx, 44.5, 1.8, 1.2, pal::YELLOW); }
        // Growing pile of zig-zag folds spilling onto the counter.
        if surge > 0.03 {
            let grow = (0.6 + 0.4 * (cx.surge_age * 2.5).min(1.0)) * (0.5 + mag);
            let n = (surge * grow * 7.0).ceil().clamp(1.0, 7.0) as usize;
            for f in 0..n {
                let y = 56.0 - f as f32 * 1.6;
                let x = 25.0 + (f % 2) as f32 * 3.0 + jx;
                let w = 30.0 - f as f32 * 0.6;
                c.rect(x, y, w, 1.6, pal::WHITE); c.rect(x, y + 1.2, w, 0.4, pal::LTGREY);
                let mut xx = 0.0;
                while xx < w { if ((xx as u32) % 4) == 0 { c.rect(x + xx, y + 1.6, 1.0, 0.8, pal::DKGREY); } xx += 2.0; }
            }
        }
        // TOTAL flash in a yellow burst.
        if surge > 0.05 {
            let jx2 = (hash01((cx.surge_age * 20.0) as u32) - 0.5) * 2.0 * surge;
            let pop = (surge * 1.3).clamp(0.2, 1.0);
            if d >= 2 { c.ellipse(40.0 + jx2, 27.5, 22.0 * pop, 8.0 * pop, pal::GLOW); }
            c.ellipse(40.0 + jx2, 27.5, 19.0 * pop, 6.5 * pop, pal::YELLOW);
            let w = Canvas::text_width("TOTAL", 2.0);
            c.text(40.0 + jx2 - w * 0.5, 22.5, "TOTAL", pal::RED, 2.0);
        }
        // Surge sparkles (throw-away decoration).
        if surging && d >= 1 {
            for j in 0..6u32 {
                let seed = j * 29 + 7;
                if hash01(seed + ((cx.surge_age * 12.0) as u32)) < surge * 0.9 {
                    c.dot(24.0 + hash01(seed + 1) * 32.0, 18.0 + hash01(seed + 2) * 16.0, if j % 2 == 0 { pal::YELLOW } else { pal::WHITE });
                }
            }
        }
        if off { c.text(60.0, 32.0, "Z", pal::DKGREY, 1.0); c.text(63.0, 26.0, "Z", pal::DKGREY, 1.0); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Data;
    fn ctx(state: FlameState, level: f32, t: f32) -> Ctx {
        Ctx { state, t, motion: 1.0, detail: 0, data: Data { level, ..Default::default() }, ..Ctx::default() }
    }
    fn white_count(level: f32, scale: usize, state: FlameState) -> usize {
        let mut c = Canvas::new(scale);
        Receipt::new().draw(&mut c, &ctx(state, level, 2.0));
        c.pixels().iter().filter(|&&p| p == pal::WHITE.0).count()
    }
    #[test]
    fn a_fuller_day_hangs_much_more_paper_at_every_scale() {
        for scale in 1..=3 {
            for state in [FlameState::Live, FlameState::Idle] {
                let low = white_count(0.05, scale, state);
                let high = white_count(0.95, scale, state);
                assert!(high > low * 2 + 20, "scale {scale} {state:?}: low {low}, high {high}");
            }
        }
    }
    #[test]
    fn the_token_rate_speeds_the_feed() {
        let run = |activity: f32| {
            let mut rng = crate::XorShift64::new(1);
            let mut r = Receipt::new();
            let c = Ctx { state: FlameState::Live, t: 2.0, activity, ..ctx(FlameState::Live, 0.62, 2.0) };
            for _ in 0..7 { r.update(0.2, &c, &mut rng); }
            let mut cv = Canvas::new(2);
            r.draw(&mut cv, &c);
            cv.pixels().to_vec()
        };
        assert_ne!(run(0.0), run(1.0), "a busier token rate must feed paper faster");
    }
    #[test]
    fn idle_is_a_still_pose_for_any_clock() {
        let r = Receipt::new();
        let mut a = Canvas::new(2);
        let mut b = Canvas::new(2);
        r.draw(&mut a, &ctx(FlameState::Idle, 0.62, 0.0));
        r.draw(&mut b, &ctx(FlameState::Idle, 0.62, 9.0));
        assert_eq!(a.pixels(), b.pixels());
    }
}
