use byteorder::{WriteBytesExt, LE};
use radio_and_ham_tools::ReadIq;
use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufReader, BufWriter};

fn main() -> anyhow::Result<()> {
    let iq_file = File::open("/home/bczhc/iq")?;
    let mut iq_reader = BufReader::new(iq_file);

    let mut pcm_writer = BufWriter::new(File::create("/home/bczhc/pcm")?);

    let sample_rate = 768000;
    let dt = 1. / sample_rate as f64;

    let mut n = 0_u64;
    let mut last_phase = 0.;

    let decimation_factor = sample_rate / 48000 /* = 16 */;

    while let Ok(iq) = iq_reader.read_iq() {
        let mut phase = iq.arg();

        // This is a verbose way to do unwrapping phase.
        /*let d1 = phase - last_phase;
        let d2 = phase - (last_phase - 2. * PI);
        let d3 = phase - (last_phase + 2. * PI);
        let diff_array = [d1, d2, d3];
        let &min_d = diff_array
            .iter()
            .min_by(|a, b| (**a).abs().partial_cmp(&(**b).abs()).unwrap())
            .unwrap();
        let diff = min_d;*/

        // a more concise way:
        let mut diff = phase-last_phase;
        if diff > PI {
            diff -= 2. * PI;
        } else if diff < -PI {
            diff += 2. * PI;
        }


        let f_instant = diff / dt / (2. * PI);

        let deviation = 10000.;
        let signal = (f_instant - 0./* carrier */) / deviation;

        // decimation
        if n.is_multiple_of(decimation_factor) {
            pcm_writer.write_f32::<LE>(signal.clamp(-1., 1.) as _)?;
        }

        last_phase = phase;

        n += 1;
    }

    Ok(())
}
