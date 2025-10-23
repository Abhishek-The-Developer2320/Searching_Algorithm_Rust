use polars::prelude::*;
use std::fs::File;
use std::time::Instant;

// Interpolation Search function
fn interpolation_search(arr: &Vec<i64>, target: i64) -> Option<usize> {
    let mut low = 0;
    let mut high = arr.len() - 1;

    while low <= high && target >= arr[low] && target <= arr[high] {
        if arr[high] == arr[low] {
            if arr[low] == target {
                return Some(low);
            } else {
                break;
            }
        }

        let pos = low + (((target - arr[low]) as usize * (high - low))
            / (arr[high] - arr[low]) as usize);

        if arr[pos] == target {
            return Some(pos);
        } else if arr[pos] < target {
            low = pos + 1;
        } else {
            if pos == 0 { break; } // prevent underflow
            high = pos - 1;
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
    // Extract column
    let arr_series = df.column("value")?;
    let mut arr: Vec<i64> = arr_series.i64()?.into_no_null_iter().collect();
    arr.sort(); // required for binary search

    // Pick a target (middle element)
    let target = arr[arr.len() / 2];

    // Step 3: Run Interpolation Search
    let start = Instant::now();
    let index = interpolation_search(&arr, target);
    let duration = start.elapsed();

    match index {
        Some(idx) => println!("Interpolation Search index: {}", idx),
        None => println!("Target not found"),
    }

    println!("Execution Time: {:.4?}", duration);

    Ok(())
}
