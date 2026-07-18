use common::waveform::Waveform;
use crossbeam_channel::unbounded;
use slint::ComponentHandle;
use std::cell::Cell;
use std::rc::Rc;
use synth_core::command::Command;
use ui::MainWindow;

const DEFAULT_OCTAVE: i8 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create the command channel.
    let (tx, rx) = unbounded();

    let _audio = audio::AudioEngine::new(rx)?;

    let window = MainWindow::new()?;

    // Weak handles for callbacks that need to update the UI.
    let window_up = window.as_weak();
    let window_down = window.as_weak();

    // Current keyboard octave.
    let octave = Rc::new(Cell::new(DEFAULT_OCTAVE));

    let tx_pressed = tx.clone();
    let tx_released = tx.clone();
    let tx_waveform = tx.clone();

    let octave_pressed = octave.clone();
    let octave_released = octave.clone();
    let octave_up = octave.clone();
    let octave_down = octave.clone();

    // Register keyboard callbacks.
    window.on_keyboard_pressed(move |key| {
        if let Some(note) = key_to_note(key.as_str(), octave_pressed.get()) {
            let _ = tx_pressed.send(Command::NoteOn { note });
        }
    });

    window.on_keyboard_released(move |key| {
        if let Some(note) = key_to_note(key.as_str(), octave_released.get()) {
            let _ = tx_released.send(Command::NoteOff { note });
        }
    });

    // Register waveform callback.
    window.on_waveform_changed(move |index| {
        let waveform = match index {
            0 => Waveform::Sine,
            1 => Waveform::Square,
            2 => Waveform::Saw,
            3 => Waveform::Triangle,
            _ => return,
        };

        let _ = tx_waveform.send(Command::SetWaveform { waveform });
    });

    // Increase octave.
    window.on_octave_up(move || {
        let current = octave_up.get();

        if current < 8 {
            let next = current + 1;
            octave_up.set(next);

            if let Some(window) = window_up.upgrade() {
                window.set_octave(next.into());
            }
        }
    });

    // Decrease octave.
    window.on_octave_down(move || {
        let current = octave_down.get();

        if current > 1 {
            let next = current - 1;
            octave_down.set(next);

            if let Some(window) = window_down.upgrade() {
                window.set_octave(next.into());
            }
        }
    });

    // Initialize UI.
    window.set_octave(DEFAULT_OCTAVE.into());

    // Run the application.
    window.run()?;

    Ok(())
}

fn key_to_note(key: &str, octave: i8) -> Option<u8> {
    // MIDI note number for C of the selected octave.
    // C4 = 60.
    let base = 12 * (octave + 1);

    let offset = match key.to_ascii_lowercase().as_str() {
        "a" => 0,
        "w" => 1,
        "s" => 2,
        "e" => 3,
        "d" => 4,
        "f" => 5,
        "t" => 6,
        "g" => 7,
        "y" => 8,
        "h" => 9,
        "u" => 10,
        "j" => 11,
        "k" => 12,
        _ => return None,
    };

    Some((base + offset) as u8)
}
