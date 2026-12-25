use clap::Parser;
use hilbert_transform::hilbert;
use radio_and_ham_tools::{create_sdrpp_wav_iq, ffmpeg_read_audio_pcm, sample_formats, IqWriter};
use std::path::PathBuf;

#[derive(Parser)]
struct Args {
    /// WAV audio input
    input: PathBuf,
    /// IQ WAV output
    output: PathBuf,
    /// Sample rate
    #[arg(short = 'r', long, default_value = "48000")]
    sample_rate: u32,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut samples = ffmpeg_read_audio_pcm::<sample_formats::F64LE>(&args.input, args.sample_rate, 1)?
        .iter()
        .collect::<Vec<_>>();

    regulate_volume(&mut samples);

    // Analytic signal: only the positive-frequency (right) half of the baseband, with
    // the audio's 0 Hz aligned to baseband 0 Hz.
    let analytic = hilbert(&samples);

    let mut writer = create_sdrpp_wav_iq(&args.output, args.sample_rate)?;
    for iq in analytic {
        writer.write_iq_s16(iq)?;
    }

    Ok(())
}

/// Normalize peak amplitude to 0.5, matching `two-audio-to-iq-mod.rs`.
fn regulate_volume(samples: &mut [f64]) {
    let max = samples.iter().fold(0.0_f64, |m, &x| m.max(x.abs()));
    if max == 0.0 {
        return;
    }
    let factor = 0.5 / max;
    samples.iter_mut().for_each(|x| *x *= factor);
}
