use clap::Parser;
use std::fs;
use std::path::Path;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "aoc_downloader")]
#[command(about = "Downloads Advent of Code input files", long_about = None)]
struct Args {
    /// Year to download (e.g., 2022)
    #[arg(short, long, default_value_t = 2022)]
    year: u32,

    /// Days to download (e.g., "1,2,3,4,7,11" or "1-15" or "9,3,11-17")
    #[arg(short, long, default_value = "1-12")]
    days: String,

    /// Output directory for downloaded files
    #[arg(short, long, default_value = "inputs")]
    output: String,
}

fn parse_days(days_str: &str) -> Result<Vec<u32>, Box<dyn std::error::Error>> {
    let mut days = Vec::new();

    for part in days_str.split(',') {
        let part = part.trim();
        if part.contains('-') {
            // Parse range (e.g., "1-15")
            let range_parts: Vec<&str> = part.split('-').collect();
            if range_parts.len() != 2 {
                return Err(format!("Invalid range format: {}", part).into());
            }
            let start: u32 = range_parts[0].trim().parse()?;
            let end: u32 = range_parts[1].trim().parse()?;
            if start > end {
                return Err(format!("Invalid range: start ({}) > end ({})", start, end).into());
            }
            if start < 1 || end > 25 {
                return Err("Days must be between 1 and 25".into());
            }
            days.extend(start..=end);
        } else {
            // Parse single day
            let day: u32 = part.parse()?;
            if day < 1 || day > 25 {
                return Err("Days must be between 1 and 25".into());
            }
            days.push(day);
        }
    }

    // Sort and deduplicate
    days.sort_unstable();
    days.dedup();

    Ok(days)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let session = fs::read_to_string("my_session_cookie")
        .expect("Could not read my_session_cookie file")
        .trim()
        .to_string();

    let year = args.year;
    let days = parse_days(&args.days)?;
    let output_dir = &args.output;

    fs::create_dir_all(output_dir)?;

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;

    println!("Downloading {} day(s) for year {}", days.len(), year);

    for day in &days {
        let url = format!("https://adventofcode.com/{}/day/{}/input", year, day);
        let output_path = format!("{}/day{:02}.txt", output_dir, day);

        if Path::new(&output_path).exists() {
            println!("Day {:02}: already exists, skipping", day);
            continue;
        }

        print!("Day {:02}: downloading... ", day);

        let response = client
            .get(&url)
            .header("Cookie", format!("session={}", session))
            .header("User-Agent", "github.com/your-username/aoc-downloader")
            .send()?;

        if response.status().is_success() {
            let content = response.text()?;
            fs::write(&output_path, &content)?;
            println!("saved to {}", output_path);
        } else {
            println!("failed with status {}", response.status());
        }

        // Be nice to the server
        std::thread::sleep(Duration::from_millis(500));
    }

    println!("\nDone!");
    Ok(())
}
