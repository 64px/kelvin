use rune::Curve;

use crate::theme::motion;

const MISSED_FRAME: f64 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reveal {
    pub started: Option<f64>,
    pub last: Option<f64>,
    pub middle: f32,
}

impl Reveal {
    pub fn new(middle: f32) -> Reveal {
        Reveal { started: None, last: None, middle }
    }

    pub fn progress(&self, now: f64) -> f32 {
        let Some(started) = self.started else { return 0.0 };
        match motion::TOUR_REVEAL {
            Curve::Tween { duration, easing } => easing.eval((((now - started) as f32) / duration).clamp(0.0, 1.0)),
            _ => 1.0,
        }
    }

    pub fn stalled(&mut self, now: f64) -> bool {
        self.last.replace(now).is_some_and(|last| now - last > MISSED_FRAME)
    }

    pub fn finished(&self, now: f64) -> bool {
        self.started.is_some_and(|started| (now - started) as f32 >= motion::TOUR_REVEAL_SECS)
    }

    pub fn edge(&self, now: f64, width: f32) -> f32 {
        let u = self.progress(now);
        let bend = 4.0 * u * (1.0 - u) * (self.middle - width / 2.0);
        (width * u + bend).clamp(0.0, width)
    }
}

pub fn middle_is_safe(middle: f32, width: f32) -> bool {
    (width / 4.0..=width * 3.0 / 4.0).contains(&middle)
}
