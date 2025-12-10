use std::f32::consts::PI;
use std::sync::{Arc, Mutex};

use dasp::Sample;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

fn main() -> anyhow::Result<()> {
    // Set up CPAL.
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no output device available");

    let config = device.default_output_config()?;
    let sample_rate = config.sample_rate().0 as f32;

    // Simple sine wave oscillator.
    let freq = 440.0;
    let mut phase = 0.0f32;

    let signal = move || {
        let value = (2.0 * PI * phase).sin();
        phase = (phase + freq / sample_rate) % 1.0;
        value
    };

    let shared = Arc::new(Mutex::new(signal));

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build_stream(&device, &config.into(), shared),
        cpal::SampleFormat::I16 =>  todo!(),
        cpal::SampleFormat::U16 => todo!(),
        cpal::SampleFormat::I8 => todo!(),
        cpal::SampleFormat::I24 => todo!(),
        cpal::SampleFormat::I32 => todo!(),
        cpal::SampleFormat::I64 => todo!(),
        cpal::SampleFormat::U8 => todo!(),
        cpal::SampleFormat::U32 => todo!(),
        cpal::SampleFormat::U64 => todo!(),
        cpal::SampleFormat::F64 => todo!(),
        _ => todo!(),
    }?;

    stream.play()?;

    // Keep the thread alive while streaming audio.
    std::thread::park();

    Ok(())
}

fn build_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    signal: Arc<Mutex<impl FnMut() -> f32 + Send + 'static>>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
{
    let channels = config.channels as usize;

    device.build_output_stream(
        config,
        move |data: &mut [f32], _| {
            let mut osc = signal.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                // let mut s = osc();
                let frames = osc();

                // Example dasp processing: amplitude scaling
                // let signal = dasp::Signal::from_iter(frames.iter().cloned());
                // let scaled: Vec<_> = signal.scale_amp(2.0).take(4).collect();

                // Convert to CPAL output sample type.
                let sample: f32 = f32::from_sample(frames);

                for out in frame {
                    *out = sample;
                }
            }
        },
        move |err| eprintln!("stream error: {err}"),
        None,
    )
}
