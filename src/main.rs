use std::env;
use std::path::Path;
use std::collections::HashMap;
use walkdir::WalkDir;

fn human(n: u64) -> String {
    let kb = 1024f64;
    let mut v = n as f64;
    for u in &["B","KB","MB","GB","TB"] {
        if v < kb { return format!("{:.2} {}", v, u) }
        v /= kb;
    }
    format!("{:.2} PB", v)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).map(|s| s.as_str()).unwrap_or(".");
    let top_n: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);

    let root = Path::new(path);
    if !root.exists() {
        eprintln!("Path doesn't exist: {}", path);
        std::process::exit(1);
    }

    // map: first-level-name -> total bytes
    let mut map: HashMap<String, u64> = HashMap::new();
    let mut total: u64 = 0;

    for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                let len = meta.len();
                total = total.saturating_add(len);

                // compute first-level child name
                if let Ok(rel) = entry.path().strip_prefix(root) {
                    let mut comps = rel.components();
                    if let Some(first) = comps.next() {
                        let first_str = first.as_os_str().to_string_lossy().to_string();
                        *map.entry(first_str).or_insert(0) += len;
                    } else {
                        *map.entry(".".to_string()).or_insert(0) += len;
                    }
                } else {
                    *map.entry(".".to_string()).or_insert(0) += len;
                }
            }
        }
    }

    println!("Scanned: {}\nTotal: {} ({:.2} GB)\nTop {}:", path, human(total), total as f64 / 1_000_000_000f64, top_n);
    let mut v: Vec<(String,u64)> = map.into_iter().collect();
    v.sort_by(|a,b| b.1.cmp(&a.1));
    for (i,(name, size)) in v.into_iter().enumerate().take(top_n) {
        println!("{:2}. {:>10}  {}", i+1, human(size), name);
    }
}