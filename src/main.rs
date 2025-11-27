use std::env;
use std::process;
use csv::ReaderBuilder;
use std::collections::{HashSet, HashMap};

#[derive(Debug, Clone)]
enum ColType {
    Number,
    Boolean,
    Date,
    Text,
    Empty,
    Mixed,
}

// Detect the type of a single cell value
fn detect_value_type(value: &str) -> ColType {
    let v = value.trim();

    if v.is_empty() {
        return ColType::Empty;
    }

    if v.parse::<f64>().is_ok() {
        return ColType::Number;
    }

    let lower = v.to_lowercase();
    if ["true", "false", "yes", "no"].contains(&lower.as_str()) {
        return ColType::Boolean;
    }

    if v.contains('-') && v.len() >= 8 {
        return ColType::Date;
    }

    ColType::Text
}

fn main() {
    // ---- 1. Read CLI argument ----
    let file_path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("❌ No CSV file provided.\nUsage: cargo run -- <path-to-csv>");
        process::exit(1);
    });

    // ---- 2. Open CSV file ----
    let mut reader = ReaderBuilder::new()
        .has_headers(true)
        .from_path(&file_path)
        .unwrap_or_else(|err| {
            eprintln!("❌ Failed to read CSV file: {}", err);
            process::exit(1);
        });

    let headers = reader.headers().unwrap().clone();
    let num_columns = headers.len();

    println!("🧾 Columns ({num_columns}): {:?}", headers);

    // Create vector to store detected type of each value in each column
    let mut col_types: Vec<Vec<ColType>> = vec![Vec::new(); num_columns];

    // ---- 3. Row statistics ----
    let mut total_rows = 0;
    let mut empty_rows = 0;

    let mut seen = HashSet::new();
    let mut duplicates: HashMap<String, u32> = HashMap::new();

    // ---- 4. Iterate through CSV rows ----
    for result in reader.records() {
        let record = result.unwrap();
        total_rows += 1;

        // Track column types
        for (i, field) in record.iter().enumerate() {
            col_types[i].push(detect_value_type(field));
        }

        // Count empty rows
        if record.iter().all(|f| f.trim().is_empty()) {
            empty_rows += 1;
        }

        // Detect duplicates
        let row_string = record
            .iter()
            .map(|f| f.trim())
            .collect::<Vec<_>>()
            .join(",");

        if !seen.insert(row_string.clone()) {
            *duplicates.entry(row_string).or_insert(0) += 1;
        }
    }

    // ---- 5. Print statistics ----
    println!("\n📊 Total rows: {}", total_rows);
    println!("⚠️ Empty rows: {}", empty_rows);
    println!("🔁 Duplicate rows: {}", duplicates.len());

    if !duplicates.is_empty() {
        println!("\nSample duplicates:");
        for (row, count) in duplicates.iter().take(5) {
            println!("  → '{}' repeated {} times", row, count);
        }
    }

    // ---- 6. Detect column types ----
   println!("\n🧠 Column Type Detection:");
for (i, col) in col_types.iter().enumerate() {
    let has_number = col.iter().any(|t| matches!(t, ColType::Number));
    let has_text = col.iter().any(|t| matches!(t, ColType::Text));
    let has_boolean = col.iter().any(|t| matches!(t, ColType::Boolean));
    let has_date = col.iter().any(|t| matches!(t, ColType::Date));
    let non_empty = col.iter().any(|t| !matches!(t, ColType::Empty));

    let final_type = match (has_number, has_text, has_boolean, has_date, non_empty) {
        (false, false, false, false, _) => ColType::Empty,
        (true, false, false, false, _) => ColType::Number,
        (false, true, false, false, _) => ColType::Text,
        (false, false, true, false, _) => ColType::Boolean,
        (false, false, false, true, _) => ColType::Date,
        _ => ColType::Mixed,
    };

    let col_name = headers.get(i).unwrap().to_string();
    println!(" - {} → {:?}", col_name, final_type);
}
}