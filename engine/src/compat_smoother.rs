use crate::common::Pitchbend;

const DURATION_MS: f32 = 0.1;

pub struct CompatSmoother {
    current: f32,
    target: f32,
    step_size: f32,
    steps_left: u32,
}

impl CompatSmoother {
    pub fn new() -> CompatSmoother {
        CompatSmoother {
            current: 0.0,
            target: 0.0,
            step_size: 0.0,
            steps_left: 0,
        }
    }

    pub fn set_target(&mut self, sample_rate: f32, target: Pitchbend) {
        self.target = target.get();
        self.steps_left = (sample_rate * DURATION_MS / 1000.0).round() as u32;
        self.step_size = if self.steps_left > 0 {
            (self.target - self.current) / (self.steps_left as f32)
        } else {
            0.0
        };
    }

    pub fn next(&mut self) -> Pitchbend {
        if self.steps_left > 0 {
            let new = if self.steps_left == 1 {
                self.target
            } else {
                self.current + self.step_size
            };
            self.steps_left -= 1;
            self.current = new;
            Pitchbend::new(new)
        } else {
            Pitchbend::new(self.target)
        }
    }
}
