use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};

use crossbeam_channel::Receiver;
use synth_core::command::Command;

pub struct AudioEngine {
    _stream: Stream,
}

impl AudioEngine {
    pub fn new(receiver: Receiver<Command>) -> Result<Self> {
        let host = cpal::default_host();

        let device = host
            .default_output_device()
            .ok_or_else(|| anyhow!("No output device found"))?;

        let config = device.default_output_config()?;

let stream = match config.sample_format() {
    SampleFormat::F32 => {
        build_stream::<f32>(&device, config.into(), receiver.clone())?
    }

    SampleFormat::I16 => {
        build_stream::<i16>(&device, config.into(), receiver.clone())?
    }

    SampleFormat::U16 => {
        build_stream::<u16>(&device, config.into(), receiver.clone())?
    }

    sample => {
        return Err(anyhow!("Unsupported sample format: {sample:?}"));
    }
};

        stream.play()?;

        Ok(Self { _stream: stream })
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    receiver: Receiver<Command>,
) -> Result<Stream>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

use dsp::synth::Synth;

let mut synth = Synth::new(sample_rate);

    let stream = device.build_output_stream(
        config,
        move |output: &mut [T], _| {

    while let Ok(command) = receiver.try_recv() {
        match command {
            Command::NoteOn { note } => synth.note_on(note),
            Command::NoteOff { note } => synth.note_off(note),
            Command::SetWaveform { waveform } => {
                synth.set_waveform(waveform);
            }
        }
    }
            for frame in output.chunks_mut(channels) {
                let sample = synth.sample();
                let value = T::from_sample(sample);

                for out in frame {
                    *out = value;
                }
            }
        },
        move |err| {
            eprintln!("Audio error: {err}");
        },
        None,
    )?;

    Ok(stream)
}
