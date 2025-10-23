use polars::prelude::*;
use std::fs::File;
use std::time::Instant;

// Binary Search function
fn binary_search(arr: &Vec<i64>, target: i64) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len() as isize - 1;

    while left <= right as usize {
        let mid = left + ((right as usize - left) / 2);
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid as isize - 1;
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
    arr.sort(); // Binary search requires sorted array

    // Pick a target (middle element)
    let target = arr[arr.len() / 2];

    // Step 3: Run Binary Search
    let start = Instant::now();
    let index = binary_search(&arr, target);
    let duration = start.elapsed();

    match index {
        Some(idx) => println!("Binary Search index: {}", idx),
        None => println!("Target not found"),
    }

    println!("Execution Time: {:.4?}", duration);

    Ok(())
}
