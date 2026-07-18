use crate::voice::Voice;
use common::waveform::Waveform;

const MAX_VOICES: usize = 32;

pub struct Synth {
    voices: Vec<Voice>,
}

impl Synth {
    pub fn new(sample_rate: f32) -> Self {
        let mut voices = Vec::with_capacity(MAX_VOICES);

        for _ in 0..MAX_VOICES {
            voices.push(Voice::new(sample_rate));
        }

        Self { voices }
    }

pub fn note_on(&mut self, note: u8) {

    // Ignore duplicate note presses.
    for voice in &self.voices {
        if voice.note() == Some(note) {
            return;
        }
    }

    // Find a free voice.
    for voice in &mut self.voices {
        if !voice.is_active() {
            voice.note_on(note);
            return;
        }
    }

    // Voice stealing will be implemented later.
}

    pub fn note_off(&mut self, note: u8) {
        for voice in &mut self.voices {
            if voice.note() == Some(note) {
                voice.note_off();
                return;
            }
        }
    }

    pub fn sample(&mut self) -> f32 {
        let mut sum = 0.0;

        for voice in &mut self.voices {
            sum += voice.sample();
        }

        sum
    }

    pub fn set_waveform(&mut self, waveform: Waveform) {
        for voice in &mut self.voices {
            voice.set_waveform(waveform);
        }
    }
}
