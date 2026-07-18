use crate::envelope::Envelope;
use crate::note::midi_to_frequency;
use crate::oscillator::Oscillator;
use common::waveform::Waveform;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VoiceState {
    Idle,
    Playing {
        note: u8,
    },
}

pub struct Voice {
    oscillator: Oscillator,
    envelope: Envelope,
    state: VoiceState,
}

impl Voice {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            oscillator: Oscillator::new(sample_rate),
            envelope: Envelope::new(sample_rate),
            state: VoiceState::Idle,
        }
    }

    pub fn note_on(&mut self, note: u8) {
        self.state = VoiceState::Playing { note };

        self.oscillator
            .set_frequency(midi_to_frequency(note));

        self.envelope.note_on();
    }

    pub fn note_off(&mut self) {
        self.envelope.note_off();
    }

    pub fn sample(&mut self) -> f32 {
        if matches!(self.state, VoiceState::Idle) {
            return 0.0;
        }

        let sample = self.oscillator.next_sample();
        let gain = self.envelope.next_sample();

        if self.envelope.is_idle() {
            self.state = VoiceState::Idle;
            self.oscillator.reset();
        }

        sample * gain
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state, VoiceState::Playing { .. })
    }

    pub fn note(&self) -> Option<u8> {
        match self.state {
            VoiceState::Idle => None,
            VoiceState::Playing { note } => Some(note),
        }
    }

    pub fn set_waveform(&mut self, waveform: Waveform) {
        self.oscillator.set_waveform(waveform);
    }
}
