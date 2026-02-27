use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file_path = "server.log";

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    println!("Scanning {} for issues...\n", file_path);

    let substr_1 = "ERROR";
    let substr_2 = "WARN";
    let mut count_1 = 0;
    let mut count_2 = 0;
    for line in reader.lines() {
        let line_content = line?;

        match line_content {
            s if s.contains(substr_1) => {
                println!("{}", s);
                count_1 += 1;
            }
            s if s.contains(substr_2) => {
                println!("{}", s);
                count_2 += 1;
            }
            _ => {}
        }
    }
    println!(
        "Scan complete. Found {} errors and {} warnings.",
        count_1, count_2
    );

    Ok(())
}
