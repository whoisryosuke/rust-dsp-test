use std::f32::consts::PI;
use std::sync::{Arc, Mutex};

use dasp::Sample;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub struct BitcrusherModule {
    bits: usize,
    phaser: f32,
    last: f32,
    step: f32,
}

impl BitcrusherModule {
    pub fn new(bits: usize) -> BitcrusherModule {
        BitcrusherModule { bits, phaser: 0.0, last: 0.0, step: 0.5_f32.powf(bits as f32) }
    }

    pub fn process_sample(&mut self, sample: f32, normfreq: f32) -> f32 {
        println!("processing... {}", sample);
        self.phaser += normfreq;
        if self.phaser >= 1.0 {
            self.phaser -= 1.0;
            self.last = self.step * (sample / self.step + 0.5).floor(); 
            // println!("changing phase");
        }
        println!("processed... {}", self.last);
        // println!("phaser... {}", self.phaser);
        return self.last.clone()
    }

    pub fn process_vec(&mut self, samples: Vec<f32>, normfreq: f32) -> Vec<f32> {
        let mut output = samples; 

        // Loop over samples and apply bitcrusher effect
        for sample in output.iter_mut() {
            *sample = self.process_sample(*sample, normfreq);
        }

        output
    }
}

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
    // We create Bitcrusher effect here since it needs to save state
    // and the audio function below will recreate it every frame
    let bitcrusher = BitcrusherModule::new(4);

    let signal = move || {
        let value = (2.0 * PI * phase).sin();
        phase = (phase + freq / sample_rate) % 1.0;
        value
    };

    let shared = Arc::new(Mutex::new(signal));

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => build_stream(&device, &config.into(), shared, bitcrusher),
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
    mut bitcrusher: BitcrusherModule,
) -> Result<cpal::Stream, cpal::BuildStreamError>
{
    let channels = config.channels as usize;

    device.build_output_stream(
        config,
        move |data: &mut [f32], _| {
            let mut osc = signal.lock().unwrap();

            for frame in data.chunks_mut(channels) {
                // We get latest oscillator value (which increments each call)
                let raw_sample = osc();
                // println!("raw_sample: {}", raw_sample);
                
                // Process signal
                // We run a Bitcrusher effect on the signal
                let normfreq = 0.1;
                let processed_sample = bitcrusher.process_sample(raw_sample, normfreq);
                // println!("processed sample: {}", processed_sample);

                // Convert to CPAL output sample type.
                let sample: f32 = f32::from_sample(processed_sample);

                // Overwrite the output signal with our sample
                for out in frame {
                    *out = sample;
                }
            }
        },
        move |err| eprintln!("stream error: {err}"),
        None,
    )
}
