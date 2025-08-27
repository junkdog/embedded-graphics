use std::path::PathBuf;

use bdf_parser::BdfFont;
use bdf_to_mono::{Encoding, MonoFontData, NamedUnicodeBlock, UnicodeBlock};
use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    #[clap(help = "BDF input")]
    bdf_file: PathBuf,
    #[clap(help = "Name of MonoFont constant")]
    mono_font_const: String,
    #[clap(long, help = "write PNG file")]
    png: Option<PathBuf>,
    #[clap(long, help = "write RAW file")]
    raw: Option<PathBuf>,
}

fn main() {
    let args: Args = Args::parse();

    let bdf = std::fs::read(args.bdf_file).expect("couldn't open BDF file");
    let font = BdfFont::parse(&bdf).expect("couldn't parse BDF file");

    use NamedUnicodeBlock::*;
    let bitmap = MonoFontData::from_unicode_blocks(
        &font,
        &[
            Ascii,
            Latin1,
            BlockElements,
            BoxDrawing,
            Miscellaneous,
            BraillePatterns,
            CurrencySymbols,
            SymbolsAndArrows,
        ],
        &[]
    ).unwrap();

    if let Some(png_file) = &args.png {
        bitmap.save_png(png_file).unwrap();
    }

    if let Some(raw_file) = &args.raw {
        bitmap.save_raw(raw_file).unwrap();
        println!(
            "{}",
            bitmap.rust(
                &args.mono_font_const,
                &raw_file.as_os_str().to_string_lossy()
            )
        );
    } else {
        println!("{}", bitmap.rust(&args.mono_font_const, "RAW_FILE"));
    }
}
