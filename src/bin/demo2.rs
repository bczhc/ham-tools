use byteorder::{WriteBytesExt, LE};
use num_complex::Complex64;
use std::f64::consts::PI;
use std::fs::File;
use std::io;
use std::io::{BufWriter, Write};
use radio_and_ham_tools::WriteIq;

fn main() -> anyhow::Result<()> {
    let path = "/home/bczhc/pipe";
    let writer = File::options().write(true).open(path)?;
    let mut writer = BufWriter::with_capacity(512, writer);

    let sample_rate = 8000;

    let dt = 1.0 / sample_rate as f64;
    let mut phase = 0.0;
    let mut n = 0_u64;

    let s_freq = 1.;

    let fsk_f1 = 0.;
    let fsk_f2 = 0.5;

    loop {
        let t = n as f64 / sample_rate as f64;

        // modulated signal (range -1.0 - 1.0)
        // let s_amplitude = f64::cos(2.0 * PI * s_freq * t);
        // let f = |mut t: f64| {
        //     t %= 1.;
        //     if 0. <= t && t < 0.5 {
        //         2. * t
        //     } else if 0.5 <= t && t < 1. {
        //         -2. * t + 2.
        //     } else {
        //         0.
        //     }
        // };
        let f = |mut t: f64| {
            t %= 1.;
            if 0. <= t && t < 0.5 {
                fsk_f1
            } else if 0.5 <= t && t < 1. {
                fsk_f2
            } else {
                0.
            }
        };
        let s_amplitude = f(s_freq * t);

        // ===== AM =====
        // let fi = 2000.0 /* carrier */;
        // let phase_inc = dt * fi;
        // phase = (phase + 2.0 * PI * phase_inc) % (2.0 * PI);
        // let carrier = Complex64::from_polar(1.0, phase);
        // let iq = carrier.scale(s_amplitude);

        // ===== FM =====
        let deviation = 2000.;
        let carrier = 1000.;
        let f_instant = carrier + deviation * s_amplitude;
        let phase_inc = dt * f_instant;
        phase += 2.0 * PI * phase_inc;
        phase %= 2.0 * PI;
        let iq = Complex64::from_polar(1.0, phase);

        writer.write_iq(iq)?;

        n += 1;
    }

    Ok(())
}


