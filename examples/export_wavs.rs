use std::path::Path;

use donkey_kong_1981::assets::fallback::export_fallback_wavs_to;
use donkey_kong_1981::assets::sounds::SND_PATH;

fn main() {
    let out_dir = Path::new(SND_PATH);
    match export_fallback_wavs_to(out_dir) {
        Ok(count) => println!("Generated {count} procedural WAV files in '{SND_PATH}'"),
        Err(err) => {
            eprintln!("Failed to export WAV files to '{SND_PATH}': {err}");
            std::process::exit(1);
        }
    }
}
