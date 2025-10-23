use polars::prelude::*;
use std::fs::File;
use std::time::Instant;


// Binary search used by exponential search
fn binary_search(arr: &Vec<i64>, left: usize, right: usize, target: i64) -> Option<usize> {
    let mut l = left;
    let mut r = right;

    while l <= r {
        let mid = l + (r - l) / 2;
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            l = mid + 1;
        } else {
            if mid == 0 { break; } // prevent underflow
            r = mid - 1;
        }
    }
    None
}

// Exponential Search function
fn exponential_search(arr: &Vec<i64>, target: i64) -> Option<usize> {
    let n = arr.len();
    if arr[0] == target {
        return Some(0);
    }

    let mut i = 1;
    while i < n && arr[i] <= target {
        i *= 2;
    }

    let right = std::cmp::min(i, n - 1);
    binary_search(arr, i / 2, right, target)
}

fn main() -> PolarsResult<()> {
    // Step 1: Open CSV in current directory
    let file = File::open("data.csv")?; // File object instead of passing path string

    // Read CSV using CsvReader
    let df = CsvReader::new(file)
        .finish()?;
   
    // Step 2: Extract column as Vec<i32> and sort
    let arr_series = df.column("value")?;
    let mut arr: Vec<i64> = arr_series.i64()?.into_no_null_iter().collect();
    arr.sort();

    // Pick a target (middle element)
    let target = arr[arr.len() / 2];

    // Step 3: Run Exponential Search
    let start = Instant::now();
    let index = exponential_search(&arr, target);
    let duration = start.elapsed();

    match index {
        Some(idx) => println!("Exponential Search index: {}", idx),
        None => println!("Target not found"),
    }

    println!("Execution Time: {:.4?}", duration);

    Ok(())
}
