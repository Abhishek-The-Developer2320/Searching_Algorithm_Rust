use polars::prelude::*;
use std::fs::File;
use std::time::Instant;

// Linear Search function
fn linear_search(arr: &Vec<i64>, target: i64) -> Option<usize> {
    for (i, &val) in arr.iter().enumerate() {
        if val == target {
            return Some(i);
        }
    }
    None
}

fn main() -> PolarsResult<()> {
    // Step 1: Open CSV file in current directory
      let file = File::open("data.csv")?; // File object instead of passing path string

    // Read CSV using CsvReader
    let df = CsvReader::new(file)
        .finish()?;

    // Extract column
    let arr_series = df.column("value")?;
    let mut arr: Vec<i64> = arr_series.i64()?.into_no_null_iter().collect();
    // Pick a target (middle element for deterministic testing)
    let target = arr[arr.len() / 2];

    // Step 3: Run Linear Search
    let start = Instant::now();
    let index = linear_search(&arr, target);
    let duration = start.elapsed();

    match index {
        Some(idx) => println!("Linear Search index: {}", idx),
        None => println!("Target not found"),
    }

    println!("Execution Time: {:.4?}", duration);

    Ok(())
}
