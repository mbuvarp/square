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

    // Compute crop parameters and ask user
    let (x, y, size, replace_original) = if args.interactive {
        let replace_enabled = !args.replace && args.output.is_none();
        match run_interactive_crop(&args.input, args.replace, replace_enabled)? {
            Some(selection) => (
                selection.x,
                selection.y,
                selection.size,
                selection.replace_original,
            ),
            None => return Ok(()),
        }
    } else if args.center {
        let (x, y, size) = square::center_crop(w, h);
        (x, y, size, args.replace)
    } else {
        let (x, y, size) = prompt_crop(w, h)?;
        (x, y, size, args.replace)
    };

    // Decide output path
    let output_path = decide_output_path(&args, replace_original)?;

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

fn decide_output_path(args: &Args, replace: bool) -> Result<PathBuf> {
    if replace {
        return Ok(args.input.clone());
    }

    if let Some(out) = &args.output {
        return Ok(out.clone());
    }

    default_output_path(&args.input)
}

fn default_output_path(input: &Path) -> Result<PathBuf> {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let filename = input
        .file_name()
        .context("Input path has no filename")?
        .to_string_lossy()
        .into_owned();

    let base = parent.join(format!("square-{}", filename));
    if !base.exists() {
        return Ok(base);
    }

    let mut index = 1u32;
    loop {
        let candidate = parent.join(format!("square{}-{}", index, filename));
        if !candidate.exists() {
            return Ok(candidate);
        }
        index = index.saturating_add(1);
    }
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
