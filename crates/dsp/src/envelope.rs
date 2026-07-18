#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub struct Envelope {
    stage: Stage,

    sample_rate: f32,

    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,

    level: f32,
    release_start: f32,
}

impl Envelope {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            stage: Stage::Idle,

            sample_rate,

            attack: 0.02,
            decay: 0.10,
            sustain: 0.7,
            release: 0.25,

            level: 0.0,
            release_start: 0.0,
        }
    }

    pub fn note_on(&mut self) {
        self.stage = Stage::Attack;
    }

pub fn note_off(&mut self) {
    if self.stage != Stage::Idle {
        self.release_start = self.level;
        self.stage = Stage::Release;
    }
}

    pub fn is_idle(&self) -> bool {
        self.stage == Stage::Idle
    }

    pub fn next_sample(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {
                self.level = 0.0;
            }

            Stage::Attack => {
                let step = 1.0 / (self.attack * self.sample_rate);

                self.level += step;

                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
            }

            Stage::Decay => {
                let step = (1.0 - self.sustain) / (self.decay * self.sample_rate);

                self.level -= step;

                if self.level <= self.sustain {
                    self.level = self.sustain;
                    self.stage = Stage::Sustain;
                }
            }

            Stage::Sustain => {
                self.level = self.sustain;
            }

Stage::Release => {
    let step = self.release_start
        / (self.release * self.sample_rate);

    self.level -= step;

    if self.level <= 0.0 {
        self.level = 0.0;
        self.stage = Stage::Idle;
    }
}
        }

        self.level
    }
}
