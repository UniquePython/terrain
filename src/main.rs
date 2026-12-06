use std::fs::create_dir_all;
use std::path::Path;

use terrain::{Scaled, ValueNoise, fill_from_noise, normalize_to_u8, write_p3};

const WIDTH: usize = 256;
const HEIGHT: usize = 256;
const SEED: u64 = 69420;
const SCALE: i32 = 20;
const DIR: &str = "output/value";

fn main() -> std::io::Result<()> {
    create_dir_all(Path::new(DIR))?;
    for scale in 1..SCALE {
        let path = format!("{DIR}/value-{scale}.ppm");
        write_p3(
            &normalize_to_u8(&fill_from_noise(
                WIDTH,
                HEIGHT,
                &Scaled::uniform(ValueNoise::new(SEED), scale as f64),
            )),
            Path::new(&path),
        )?;
    }
    Ok(())
}
