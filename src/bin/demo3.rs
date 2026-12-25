use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use byteorder::{ReadBytesExt, LE};
use num_complex::Complex64;
use radio_and_ham_tools::WriteIq;

fn main() -> anyhow::Result<()> {
    let mut audio1 = BufReader::new(File::open("/home/bczhc/Music/1.bin")?);
    let audio2 = BufReader::new(File::open("/home/bczhc/Music/2.bin")?);
    let audio_sample_rate = 48000;

    let path = "/home/bczhc/pipe";
    let writer = File::options().write(true).open(path)?;
    let mut writer = BufWriter::with_capacity(4096, writer);

    let sample_rate = 768000;

    let dt = 1.0 / sample_rate as f64;
    let mut phase = 0.0;
    let mut n = 0_u64;

    let deviation = 10000.;
    let carrier = 0.;

    let iq_per_audio_samp = sample_rate / audio_sample_rate;
    let mut audio_sample = 0.0;

    loop {
        // let t = n as f64 / sample_rate as f64;
        if n.is_multiple_of(iq_per_audio_samp) {
            audio_sample = audio1.read_f32::<LE>()?.clamp(-1.0, 1.0);
        }

        let f_i = carrier + deviation * audio_sample as f64;
        phase += dt * f_i * 2.0 * PI;
        phase %= 2. * PI;

        let iq = Complex64::from_polar(1., phase);
        writer.write_iq(iq)?;

        n += 1;
    }

    Ok(())
}
