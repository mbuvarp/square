use anyhow::{Context, Result, bail};
use clap::Parser;
use dialoguer::{Select, theme::ColorfulTheme};
use image::GenericImageView;
use std::path::{Path, PathBuf};
use square::gui::run_interactive_crop;

#[derive(Parser, Debug)]
#[command(
    name = "square",
    version,
    about = "Interactively crop an image to a square"
)]
struct Args {
    /// Input image file
    input: PathBuf,

    /// Output filename/path (cannot be used with --replace)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Replace the original file (cannot be used with --output)
    #[arg(short = 'r', long)]
    replace: bool,

    /// Center crop (no prompts)
    #[arg(short, long)]
    center: bool,

    /// Interactive crop using the GUI
    #[arg(long)]
    interactive: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Args::parse();

    if args.replace && args.output.is_some() {
        bail!("You cannot use --replace and --output at the same time.");
    }

    if !args.input.exists() {
        bail!("Input file does not exist: {}", args.input.display());
    }

    // Load image
    let img = image::open(&args.input)
        .with_context(|| format!("Failed to open image: {}", args.input.display()))?;

    let (w, h) = img.dimensions();

    // Already square?
    if w == h {
        println!(
            "This image is already a square ({}x{}). Nothing to do.",
            w, h
        );
        return Ok(());
    }

    // Decide output path
    let output_path = decide_output_path(&args)?;

    // Compute crop parameters and ask user
    let (x, y, size) = if args.interactive {
        match run_interactive_crop(&args.input)? {
            Some(selection) => (selection.x, selection.y, selection.size),
            None => return Ok(()),
        }
    } else if args.center {
        square::center_crop(w, h)
    } else {
        prompt_crop(w, h)?
    };

    // Crop and save
    let cropped = img.crop_imm(x, y, size, size);

    cropped
        .save(&output_path)
        .with_context(|| format!("Failed to save output: {}", output_path.display()))?;

    println!(
        "Saved square image ({}x{}) to {}",
        size,
        size,
        output_path.display()
    );

    Ok(())
}

fn decide_output_path(args: &Args) -> Result<PathBuf> {
    if args.replace {
        return Ok(args.input.clone());
    }

    if let Some(out) = &args.output {
        return Ok(out.clone());
    }

    // Default: square-<original-filename> in same directory
    let parent = args.input.parent().unwrap_or_else(|| Path::new("."));
    let filename = args
        .input
        .file_name()
        .context("Input path has no filename")?
        .to_string_lossy();

    Ok(parent.join(format!("square-{}", filename)))
}

fn prompt_crop(w: u32, h: u32) -> Result<(u32, u32, u32)> {
    let theme = ColorfulTheme::default();

    if w > h {
        // Landscape: crop width down to height
        let diff = w - h;
        let half = diff / 2;

        println!("This image is wider than it is tall ({}x{}).", w, h);
        println!("Would you like to:");

        let options = vec![
            format!("[1] Remove {diff} pixels on the left"),
            format!("[2] Remove {diff} pixels on the right"),
            format!("[3] Remove {half} pixels on both sides (left/right)"),
        ];

        let choice = Select::with_theme(&theme)
            .items(&options)
            .default(2)
            .interact()?;

        let (x, y, size) = match choice {
            0 => (diff, 0, h), // remove left
            1 => (0, 0, h),    // remove right
            2 => (half, 0, h), // split both
            _ => unreachable!(),
        };

        Ok((x, y, size))
    } else {
        // Portrait: crop height down to width
        let diff = h - w;
        let half = diff / 2;

        println!("This image is taller than it is wide ({}x{}).", w, h);
        println!("Would you like to:");

        let options = vec![
            format!("[1] Remove {diff} pixels on the top"),
            format!("[2] Remove {diff} pixels on the bottom"),
            format!("[3] Remove {half} pixels on both sides (top/bottom)"),
        ];

        let choice = Select::with_theme(&theme)
            .items(&options)
            .default(2)
            .interact()?;

        let (x, y, size) = match choice {
            0 => (0, diff, w), // remove top
            1 => (0, 0, w),    // remove bottom
            2 => (0, half, w), // split both
            _ => unreachable!(),
        };

        Ok((x, y, size))
    }
}
