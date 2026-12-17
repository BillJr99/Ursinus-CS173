mod wav;
use wav::{write_wav, SAMPLE_RATE};

/// Return the samples of a sine wave at `frequency` hertz that lasts `seconds` seconds.
/// (Provided. You do not need to change this function.)
fn tone(frequency: f64, seconds: f64) -> Vec<i16> {
    let count = (seconds * SAMPLE_RATE as f64) as usize;
    let mut samples = Vec::new();
    for i in 0..count {
        let t = i as f64 / SAMPLE_RATE as f64;
        let value = (2.0 * std::f64::consts::PI * frequency * t).sin();
        samples.push((value * 12000.0) as i16);
    }
    samples
}

fn main() {
    // Your code goes here. `song` holds every sample of your melody, in order.
    let mut song: Vec<i16> = Vec::new();

    song.extend(tone(440.0, 0.5)); // an A, for half a second

    write_wav("melody.wav", &song).expect("could not write melody.wav");
}
