use polars::prelude::*;
use std::fs::File;
use std::time::Instant;

// Jump Search function
fn jump_search(arr: &Vec<i64>, target: i64) -> Option<usize> {
    let n = arr.len();
    let step = (n as f64).sqrt() as usize;
    let mut prev = 0;
    let mut curr = step;

    while curr < n && arr[curr - 1] < target {
        prev = curr;
        curr += step;
    }

    for i in prev..std::cmp::min(curr, n) {
        if arr[i] == target {
            return Some(i);
        }
    }

    None
}

fn main() -> PolarsResult<()> {
    // Step 1: Open CSV in current directory
    let file = File::open("data.csv")?; // File object instead of passing path string

    // Read CSV using CsvReader
    let df = CsvReader::new(file)
        .finish()?;
    let arr_series = df.column("value")?;
    let mut arr: Vec<i64> = arr_series.i64()?.into_no_null_iter().collect();
    arr.sort();

    // Pick a target (middle element)
    let target = arr[arr.len() / 2];

    // Step 3: Run Jump Search
    let start = Instant::now();
    let index = jump_search(&arr, target);
    let duration = start.elapsed();

    match index {
        Some(idx) => println!("Jump Search index: {}", idx),
        None => println!("Target not found"),
    }

    println!("Execution Time: {:.4?}", duration);

    Ok(())
}
