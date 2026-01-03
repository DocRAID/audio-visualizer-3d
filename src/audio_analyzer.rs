use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustfft::{FftPlanner, num_complex::Complex};
use crossbeam_channel::Sender;
use std::sync::{Arc, Mutex};
use crate::render::{point_normalize, FeaturePoint};

const FRAME_SIZE: usize = 1024;
pub fn start_audio_thread(tx: Sender<FeaturePoint>) {
    std::thread::spawn(move || {
        let host = cpal::default_host();
        let device = host.default_output_device().expect("No input device");
        let config = device.default_output_config().unwrap();
        let sample_rate = config.sample_rate() as f32;

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FRAME_SIZE);

        let buffer = Arc::new(Mutex::new(Vec::<f32>::with_capacity(FRAME_SIZE)));
        let prev_spec = Arc::new(Mutex::new(vec![0.0f32; FRAME_SIZE / 2]));

        let stream = device.build_input_stream(
            &config.into(),
            move |data: &[f32], _| {
                let mut buf = buffer.lock().unwrap();
                buf.extend_from_slice(data);

                if buf.len() >= FRAME_SIZE {
                    let mut input: Vec<Complex<f32>> = buf
                        .drain(..FRAME_SIZE)
                        .map(|v| Complex { re: v, im: 0.0 })
                        .collect();

                    fft.process(&mut input);

                    let spectrum: Vec<f32> = input[..FRAME_SIZE / 2]
                        .iter()
                        .map(|c| c.norm())
                        .collect();

                    let centroid_hz =
                        spectral_centroid(&spectrum, sample_rate, FRAME_SIZE);

                    let roughness = spectral_roughness(&spectrum);

                    let mut prev = prev_spec.lock().unwrap();
                    let flux = spectral_flux(&spectrum, &prev);
                    *prev = spectrum;


                    // === 시각화용 정규화 ===
                    let p = point_normalize(centroid_hz,roughness,flux,sample_rate);

                    let _ = tx.send(p);
                }
            },
            |_| {},
            None,
        ).unwrap();

        stream.play().unwrap();
        loop {
            // std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
}





pub fn spectral_flux(cur: &[f32], prev: &[f32]) -> f32 {
    cur.iter()
        .zip(prev.iter())
        .map(|(c, p)| (c - p).max(0.0))
        .sum()
}
pub fn spectral_roughness(mag: &[f32]) -> f32 {
    let mut r = 0.0;
    for i in 1..mag.len() {
        r += (mag[i] - mag[i - 1]).abs();
    }
    r / mag.len() as f32
}

pub fn spectral_centroid(
    mag: &[f32],
    sample_rate: f32,
    fft_size: usize,
) -> f32 {
    let bin_hz = sample_rate / fft_size as f32;

    let mut num = 0.0;
    let mut den = 0.0;

    for (k, &m) in mag.iter().enumerate() {
        let freq = k as f32 * bin_hz;
        num += freq * m;
        den += m;
    }

    if den > 0.0 { num / den } else { 0.0 }
}
////////////////////////////////////////////////////////
fn spectral_centroid_bk(
    mag: &[f32],
    sample_rate: f32,
    fft_size: usize,
) -> f32 {
    let bin_hz = sample_rate / fft_size as f32;
    let mut num = 0.0;
    let mut den = 0.0;

    for (k, &m) in mag.iter().enumerate() {
        let freq = k as f32 * bin_hz;
        num += freq * m;
        den += m;
    }

    if den > 0.0 { num / den } else { 0.0 }
}

fn spectral_roughness_bk(mag: &[f32]) -> f32 {
    mag.windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .sum::<f32>() / mag.len() as f32
}

fn spectral_flux_bk(cur: &[f32], prev: &[f32]) -> f32 {
    cur.iter()
        .zip(prev.iter())
        .map(|(c, p)| (c - p).max(0.0))
        .sum()
}