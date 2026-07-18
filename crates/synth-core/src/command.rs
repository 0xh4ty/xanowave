use common::waveform::Waveform;

pub enum Command {
    NoteOn {
        note: u8,
    },
    NoteOff {
        note: u8,
    },
    SetWaveform {
        waveform: Waveform,
    },
}
