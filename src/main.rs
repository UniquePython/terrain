use std::fs::create_dir_all;
use std::path::Path;

use terrain::{ValueNoise, fill_from_noise, normalize_to_u8, write_p3};

const WIDTH: usize = 256;
const HEIGHT: usize = 256;
const SEED: u64 = 69420;
const DIR: &str = "output";

fn main() -> std::io::Result<()> {
    create_dir_all(Path::new(DIR))?;
    let path = format!("{DIR}/value.ppm");
    write_p3(
        &normalize_to_u8(&fill_from_noise(WIDTH, HEIGHT, &ValueNoise::new(SEED))),
        Path::new(&path),
    )?;
    Ok(())
}
